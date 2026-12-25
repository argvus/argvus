//! Data of the settings pages, read when a page (or the global search) first
//! needs it. Reading everything at startup delayed the first screen.

use super::jobs::Completion;
use super::*;

/// How long an opened page waits for its data before it is drawn without it.
/// Most reads end sooner, so the page appears complete at once.
const OPEN_WAIT: Duration = if cfg!(test) {
  Duration::from_secs(20)
} else {
  Duration::from_millis(250)
};

/// One set of data read together.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum PageData {
  Time,
  Locales,
  Keyboard,
  Hostname,
  Fonts,
  Apps,
  Input,
  WindowRules,
  Projects,
  Snippets,
  SshKeys,
  GpgKeys,
}

impl PageData {
  const ALL: [Self; 12] = [
    Self::Time,
    Self::Locales,
    Self::Keyboard,
    Self::Hostname,
    Self::Fonts,
    Self::Apps,
    Self::Input,
    Self::WindowRules,
    Self::Projects,
    Self::Snippets,
    Self::SshKeys,
    Self::GpgKeys,
  ];

  /// The data `page` shows. A page that is not listed reads its own.
  fn of(page: Page) -> &'static [Self] {
    match page {
      Page::LocaleRegion => &[Self::Time, Self::Locales, Self::Keyboard],
      Page::TimeZone | Page::DateTime => &[Self::Time],
      Page::RegionalLocale | Page::SystemLocales => &[Self::Locales],
      Page::Keyboard | Page::KeyboardLayout | Page::KeyboardVariant | Page::ConsoleKeymap => {
        &[Self::Keyboard]
      }
      Page::Hostname => &[Self::Hostname],
      Page::Fonts | Page::FontSelector(_) | Page::SettingSelector(_) => &[Self::Fonts],
      Page::DefaultApps | Page::AppSelector(_) => &[Self::Apps],
      Page::MouseTouchpad => &[Self::Input],
      Page::WindowRules => &[Self::WindowRules],
      Page::Projects => &[Self::Projects],
      Page::Snippets => &[Self::Snippets],
      Page::SshKeys => &[Self::SshKeys],
      Page::GpgKeys
      | Page::GpgFormExpiration
      | Page::GpgFormPassphrase
      | Page::GpgKeyList
      | Page::GpgKeyEdit
      | Page::GpgEditExpiration
      | Page::GpgEditSign
      | Page::GpgEditRevoke => &[Self::GpgKeys],
      _ => &[],
    }
  }
}

impl App {
  /// Reads the data of the open page if nothing has read it yet, waiting a
  /// moment for it. Returns whether something changed.
  pub(super) fn load_open_page(&mut self) -> bool {
    let needed = PageData::of(self.page());
    if needed.iter().all(|data| self.requested_data.contains(data)) {
      return false;
    }
    for &data in needed {
      self.request_data(data);
    }
    let started = Instant::now();
    while needed.iter().any(|&data| self.is_loading(data)) && started.elapsed() < OPEN_WAIT {
      self.poll_page_data();
      std::thread::sleep(Duration::from_millis(1));
    }
    true
  }

  /// Starts reading what no page has asked for, for the global search.
  pub fn load_all_pages(&mut self) {
    for data in PageData::ALL {
      self.request_data(data);
    }
  }

  pub(super) fn open_page_is_loading(&self) -> bool {
    PageData::of(self.page())
      .iter()
      .any(|&data| self.is_loading(data))
  }

  pub(super) fn is_loading(&self, data: PageData) -> bool {
    self
      .page_data_jobs
      .iter()
      .any(|(loading, _)| *loading == data)
  }

  pub(super) fn poll_page_data(&mut self) -> bool {
    let mut changed = false;
    let mut select = false;
    for (data, job) in std::mem::take(&mut self.page_data_jobs) {
      match job.try_state() {
        JobState::Running => self.page_data_jobs.push((data, job)),
        JobState::Finished(result) => {
          match result {
            Ok(apply) => apply(self),
            Err(error) => self.fail(error),
          }
          select |= PageData::of(self.page()).contains(&data);
          changed = true;
        }
      }
    }
    if select {
      self.select_current();
    }
    changed
  }

  fn load<T: Send + 'static>(
    &mut self,
    data: PageData,
    read: impl FnOnce() -> T + Send + 'static,
    apply: impl FnOnce(&mut App, T) + Send + 'static,
  ) {
    let job = self.jobs.spawn(move |_| {
      let value = read();
      Ok(Box::new(move |app: &mut App| apply(app, value)) as Completion)
    });
    self.page_data_jobs.push((data, job));
  }

  fn request_data(&mut self, data: PageData) {
    if self.requested_data.contains(&data) {
      return;
    }
    self.requested_data.push(data);
    match data {
      PageData::Time => self.load(
        data,
        || rayon::join(time::datetime_info, time::list_timezones),
        |app, (datetime, timezones)| {
          let picked = app.timezone_changed();
          app.set_datetime(datetime);
          app.timezones = timezones;
          if !picked {
            app.load_timezone_draft();
          }
        },
      ),
      PageData::Locales => self.load(data, locale::generated_locales, |app, locales| {
        app.generated_locales = locales;
      }),
      PageData::Keyboard => {
        self.keyboard_last_refresh = Instant::now();
        self.load(
          data,
          || {
            let (info, keymaps) = rayon::join(keyboard::info, keyboard::console_keymaps);
            let variants = keyboard::variants(&info.default_layout);
            (info, keymaps, variants, keyboard::layouts())
          },
          |app, (info, keymaps, variants, layouts)| {
            app.keyboard_draft = keyboard_draft::LayoutDraft::loaded(&info);
            app.keyboard_info = info;
            app.console_keymaps = keymaps;
            app.keyboard_variants = variants;
            app.keyboard_layouts = layouts;
          },
        );
      }
      PageData::Hostname => self.load(data, host::current, |app, hostname| {
        app.hostname = hostname;
      }),
      PageData::Fonts => {
        self.fonts_job = Some(
          self
            .jobs
            .spawn(|_| fonts::list().map_err(|error| error.to_string())),
        );
        self.load(data, FontSettings::load, |app, fonts| {
          app.fonts = fonts;
          if let Page::FontSelector(target) = app.page() {
            app.pending_size = app.fonts.get(target).size;
          }
        });
      }
      PageData::Apps => {
        self.apps_job = Some(self.jobs.spawn(|_| Ok(AppsBackend::load())));
      }
      PageData::Input => {
        self.input_load_job = Some(self.jobs.spawn(|_| Ok(input::load())));
      }
      PageData::WindowRules => {
        self.load(data, window_rules::load, |app, rules| {
          app.window_rules = rules
        });
      }
      PageData::Projects => {
        self.load(data, projects::load, |app, projects| {
          app.projects = projects
        });
      }
      PageData::Snippets => {
        self.load(data, snippets::load, |app, snippets| {
          app.snippets = snippets
        });
      }
      PageData::SshKeys => {
        self.ssh_keys_last_refresh = Instant::now();
        self.load(data, ssh_keys::load, |app, keys| app.ssh_keys = keys);
      }
      PageData::GpgKeys => {
        self.load(data, gpg_keys::load, |app, keys| app.gpg_keys = keys);
      }
    }
  }
}
