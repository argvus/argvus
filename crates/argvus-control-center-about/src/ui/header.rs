use crate::app::App;
use crate::i18n::tr;

/// Builds `Tools & Diagnostics > About ARGVUS > <tab>`.
///
/// The card and item keys are the ones `home/catalog.rs` uses for the About entry, so the
/// path matches the Home from every entry point (Home, search and CLI route).
pub fn breadcrumb(app: &App) -> String {
  let lang = app.lang;
  format!(
    "{} > {} > {}",
    tr(lang, "control_center.card_tools"),
    tr(lang, "control_center.about_argvus"),
    app.active_tab.label(lang),
  )
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::app::Tab;
  use crate::i18n::Lang;

  #[test]
  fn breadcrumb_shows_home_card_item_and_tab() {
    let mut app = App::test();
    app.lang = Lang::for_locale("en-US");
    assert_eq!(
      breadcrumb(&app),
      "Tools & Diagnostics > About ARGVUS > System & Hardware"
    );
    app.goto_tab(Tab::Credits);
    assert!(breadcrumb(&app).ends_with("> About ARGVUS > Credits"));
  }

  #[test]
  fn breadcrumb_is_translated() {
    let app = App::test();
    assert_eq!(
      breadcrumb(&app),
      "Ferramentas e diagnóstico > Sobre o ARGVUS > Sistema e hardware"
    );
  }
}
