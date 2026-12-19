use crate::app::{App, Tab};
use crate::i18n::tr;

pub fn hints(app: &App, width: u16) -> &str {
  // System & Hardware has no links; its hints trade "Enter Open" for "c Copy".
  let narrow = width < 110;
  if app.active_tab == Tab::System {
    tr(
      app.lang,
      if narrow {
        "control_center.about_footer_system_narrow"
      } else {
        "control_center.about_footer_system_wide"
      },
    )
  } else if narrow {
    tr(
      app.lang,
      "control_center.q_quit_esc_back_tabs_scroll_enter_open_help",
    )
  } else {
    tr(
      app.lang,
      "control_center.q_quit_esc_back_tabs_navigate_enter_open_pgup_pgdn_scroll_help",
    )
  }
}
