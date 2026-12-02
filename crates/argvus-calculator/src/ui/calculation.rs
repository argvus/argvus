//! Profile dispatch and inline-result presentation.
use super::*;

impl Calculator {
  pub(super) fn calculate(self: &Rc<Self>) {
    let preferences = self.preferences.borrow().clone();
    if preferences.profile == Profile::Conversion && self.conversion_result.get() {
      return;
    }
    let expression = self.entry.text().to_string();
    let fields = std::array::from_fn(|index| self.parameters[index].text().to_string());
    let result = crate::calculation::evaluate(&expression, &fields, &preferences);
    match result {
      Ok(result) => {
        self.show_result(&result);
        self
          .conversion_result
          .set(preferences.profile == Profile::Conversion);
        let record = history::Record {
          expression,
          result,
          context: Some(history::Context {
            preferences,
            fields,
          }),
        };
        if let Some(path) = &self.history_path {
          match history::append(path, record) {
            Ok(records) => self.replace_history(records),
            Err(error) => self.storage_error("error.history", error),
          }
        } else {
          self.add_history(&record);
        }
      }
      Err(error) => self.error(crate::calculation::error_key(error)),
    }
  }
  pub(super) fn show_result(&self, result: &str) {
    self.entry.set_text(result);
    self.entry.grab_focus_without_selecting();
    self.entry.select_region(-1, -1);
    self.entry.set_position(-1);
  }
}
