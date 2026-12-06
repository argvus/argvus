//! Slash commands that use the model outside a turn: `/compact`
//! summarizes older turns and `/bench` measures inference speed.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::time::{SystemTime, UNIX_EPOCH};

use argvus_ferret::agent::strip_thinking;
use argvus_ferret::checkpoint::{Checkpoints, Restored};
use argvus_ferret::inference::{Model, Options, Runtime, StreamEvent};
use argvus_ferret::{Benchmark, Message, Mode, Role, Summary, benchmark, compact, context};

use super::{
  Chat, Generation, Update, WorkerError, ensure_runtime, inference_lock, model_from, tr,
};
use crate::exec::Failure;

/// Work run on the inference worker once the model is loaded. It returns
/// the update that ends it.
type ModelJob = Box<dyn FnOnce(&Runtime, &AtomicBool) -> Result<Update, WorkerError> + Send>;

impl Chat {
  /// The conversation as requests send it: the `/compact` summary stands
  /// in for the messages it covers.
  pub(super) fn request_messages(&self) -> Vec<Message> {
    compact::apply(
      &self.conversation.messages,
      self.conversation.summary.as_ref(),
    )
  }

  /// The settings the conversation's turns run with: Plan and Build raise
  /// a context the user did not set. Using them here keeps the runtime
  /// loaded between a turn and `/compact` or `/bench`.
  fn conversation_options(&self, model_name: &str) -> Options {
    let options = self.settings.layers(model_name).effective();
    if self.conversation.mode == Mode::Chat {
      options
    } else {
      options.for_agent()
    }
  }

  /// Summarize the conversation up to the latest turns with the model. The
  /// messages stay stored; later requests send the summary instead.
  pub(super) fn compact(&mut self, model_name: &str) -> Result<(), Failure> {
    let model_name = model_name.trim();
    let model = model_from(model_name).ok_or_else(|| Failure::new(tr("choose_model")))?;
    let covered = self
      .conversation
      .summary
      .as_ref()
      .map_or(0, |summary| summary.first);
    let Some(first) = compact::split(&self.conversation.messages, covered, compact::KEPT_TURNS)
    else {
      self.status = tr("nothing_to_compact").into();
      return Ok(());
    };
    let options = self.conversation_options(model_name);
    // The estimate counts two bytes per token; a quarter of the budget is
    // left for the instructions and the summary.
    let limit = context::reply_budget(&options, model.backend()) * 3 / 4 * 2;
    let previous = self
      .conversation
      .summary
      .as_ref()
      .map(|summary| summary.text.as_str());
    let request = compact::request(previous, &self.conversation.messages[covered..first], limit);
    let job_model = model.clone();
    let job_options = options.clone();
    self.start_model_job(
      model,
      options,
      Box::new(move |runtime, canceled| {
        let mut text = String::new();
        runtime.chat(&job_model, &job_options, &request, canceled, |chunk| {
          text.push_str(chunk);
        })?;
        let text = strip_thinking(text).trim().to_owned();
        if text.is_empty() {
          return Err(tr("compact_empty").into());
        }
        Ok(Update::Compacted(Summary { first, text }))
      }),
    )
  }

  /// Measure prompt and generation speed with the current settings.
  pub(super) fn bench(&mut self, model_name: &str) -> Result<(), Failure> {
    let model_name = model_name.trim().to_owned();
    let model = model_from(&model_name).ok_or_else(|| Failure::new(tr("choose_model")))?;
    let options = self.conversation_options(&model_name);
    let measured = benchmark::options(&options);
    let settings = benchmark::settings(&options, matches!(model, Model::Gguf(_)));
    let job_model = model.clone();
    self.start_model_job(
      model,
      options,
      Box::new(move |runtime, canceled| {
        let now = SystemTime::now()
          .duration_since(UNIX_EPOCH)
          .unwrap_or_default();
        let mut metrics = None;
        runtime.chat_events(
          &job_model,
          &measured,
          &benchmark::messages(now.as_nanos() as u64),
          canceled,
          |event| {
            if let StreamEvent::Metrics(reported) = event {
              metrics = Some(reported);
            }
          },
        )?;
        let metrics = metrics.ok_or_else(|| tr("bench_no_metrics").to_owned())?;
        let created = i64::try_from(now.as_secs()).unwrap_or(i64::MAX);
        Ok(Update::Benchmark(
          model_name,
          benchmark::result(settings, &metrics, created),
        ))
      }),
    )
  }

  /// Undo the latest Build turn that has a checkpoint: bring back the
  /// files it changed and remove it, and the turns after it, from the
  /// conversation.
  pub(super) fn undo(&mut self) -> Result<(), Failure> {
    if self.generation.is_some() {
      return Ok(());
    }
    let messages = &self.conversation.messages;
    let found = self
      .id
      .zip(Checkpoints::from_environment())
      .and_then(|(session, checkpoints)| {
        let turn = checkpoints.turns(session).into_iter().find(|turn| {
          messages
            .get(*turn)
            .is_some_and(|message| message.role == Role::User)
        })?;
        Some((checkpoints, session, turn))
      });
    let Some((checkpoints, session, turn)) = found else {
      self.status = tr("no_checkpoint").into();
      return Ok(());
    };
    let restored = checkpoints.undo(session, turn).map_err(Failure::new)?;
    self.conversation.truncate(turn);
    self.save()?;
    self.model_output = undo_report(&restored);
    self.status = tr("undone").replace("{count}", &restored.restored.len().to_string());
    Ok(())
  }

  /// Store a `/bench` run and show it next to the earlier ones.
  pub(super) fn show_benchmark(&mut self, model: &str, run: &Benchmark) {
    let previous = match self.history.benchmarks(model, benchmark::PREVIOUS_RUNS) {
      Ok(previous) => previous,
      Err(error) => {
        self.warn(error.to_string());
        Vec::new()
      }
    };
    if let Err(error) = self.history.record_benchmark(model, run) {
      self.warn(error.to_string());
    }
    self.model_output = benchmark_report(model, run, &previous);
  }

  /// Run `job` on the inference worker after loading `model` with
  /// `options`, as a cancelable generation.
  fn start_model_job(
    &mut self,
    model: Model,
    options: Options,
    job: ModelJob,
  ) -> Result<(), Failure> {
    let model_lock = self.directory.join("inference.lock");
    let (sender, events) = mpsc::channel();
    let canceled = Arc::new(AtomicBool::new(false));
    let worker_cancel = Arc::clone(&canceled);
    self
      .inference_worker
      .send(Box::new(move |state| {
        let result = inference_lock(&model_lock).and_then(|_lease| {
          ensure_runtime(&mut state.runtime, &model, &options, &worker_cancel)?;
          let (_, _, runtime) = state.runtime.as_ref().ok_or("Runtime unavailable")?;
          job(runtime, &worker_cancel)
        });
        let update = match result {
          Ok(update) if !worker_cancel.load(Ordering::Relaxed) => update,
          Ok(_) => Update::Finished(Ok(())),
          Err(error) => Update::Finished(Err(error.to_string())),
        };
        let _ = sender.send(update);
      }))
      .map_err(|_| Failure::new(tr("disconnected")))?;
    self.generation = Some(Generation {
      shell_worker: None,
      started: std::time::Instant::now(),
      events,
      canceled,
    });
    self.status = tr("working").into();
    Ok(())
  }
}

/// The files `/undo` restored, then those it kept because they changed
/// after the turn.
fn undo_report(restored: &Restored) -> String {
  let mut lines: Vec<String> = restored.restored.clone();
  if !restored.kept.is_empty() {
    if !lines.is_empty() {
      lines.push(String::new());
    }
    lines.push(tr("undo_kept").to_owned());
    lines.extend(restored.kept.iter().cloned());
  }
  lines.join("\n")
}

/// The `/bench` result: the new run, then the earlier runs with the change
/// of each rate relative to them.
fn benchmark_report(model: &str, run: &Benchmark, previous: &[Benchmark]) -> String {
  let speed = |run: &Benchmark| {
    tr("turn_metrics")
      .replace("{prompt}", &benchmark::rate(run.prompt_rate))
      .replace("{generation}", &benchmark::rate(run.output_rate))
  };
  let tokens = |value: Option<i64>| value.map_or_else(|| "—".to_owned(), |count| count.to_string());
  let mut lines = vec![
    format!("{}: {model}", tr("bench_title")),
    run.settings.clone(),
    speed(run),
    tr("bench_tokens")
      .replace("{prompt}", &tokens(run.prompt_tokens))
      .replace("{generation}", &tokens(run.output_tokens)),
  ];
  if !previous.is_empty() {
    lines.push(String::new());
    lines.push(tr("bench_previous").to_owned());
  }
  for old in previous {
    let when = chrono::DateTime::from_timestamp(old.created, 0)
      .map(|time| {
        time
          .with_timezone(&chrono::Local)
          .format("%Y-%m-%d %H:%M")
          .to_string()
      })
      .unwrap_or_default();
    let changes: Vec<String> = [
      benchmark::change(run.prompt_rate, old.prompt_rate),
      benchmark::change(run.output_rate, old.output_rate),
    ]
    .into_iter()
    .map(|change| change.unwrap_or_else(|| "—".to_owned()))
    .collect();
    lines.push(format!(
      "{when}  {}  ({} / {})  {}",
      speed(old),
      changes[0],
      changes[1],
      old.settings
    ));
  }
  lines.join("\n")
}

#[cfg(test)]
mod tests {
  use super::*;

  fn run(prompt: f64, generation: f64, settings: &str) -> Benchmark {
    Benchmark {
      settings: settings.into(),
      prompt_tokens: Some(900),
      prompt_rate: Some(prompt),
      output_tokens: Some(128),
      output_rate: Some(generation),
      created: 0,
    }
  }

  #[test]
  fn bench_reports_compare_the_new_run_with_earlier_ones() {
    let report = benchmark_report(
      "/m.gguf",
      &run(110.0, 20.0, "-ngl 99"),
      &[run(100.0, 40.0, "-ngl 0")],
    );
    let lines: Vec<&str> = report.lines().collect();
    assert!(lines[0].ends_with(": /m.gguf"), "{report}");
    assert_eq!(lines[1], "-ngl 99");
    assert!(
      lines[2].contains("110.0") && lines[2].contains("20.0"),
      "{report}"
    );
    let last = lines.last().unwrap();
    assert!(last.contains("(+10% / -50%)"), "{report}");
    assert!(last.ends_with("-ngl 0"), "{report}");
  }
}
