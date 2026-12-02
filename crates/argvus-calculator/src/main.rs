//! Native ARGVUS calculator: profile engines are independent of the GTK UI.
mod calculation;
mod conversion;
mod engine;
mod financial;
mod history;
mod preferences;
mod programming;
mod tui;
mod ui;

use gtk::prelude::*;
use relm4::gtk;
use std::{cell::RefCell, rc::Rc};

fn text(key: &str) -> &'static str {
  argvus_i18n::tr(
    argvus_i18n::Lang::for_domain(&argvus_i18n::user_locale(), "calculator"),
    key,
  )
}
fn main() -> gtk::glib::ExitCode {
  if std::env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new("--tui")) {
    const TUI_CLASS: &str = "argvus-calculator-tui";
    if !argvus_tui_terminal::in_application_window(TUI_CLASS) {
      let code = argvus_tui_terminal::open_application_window(TUI_CLASS, text("app.name"));
      return if code == std::process::ExitCode::SUCCESS {
        gtk::glib::ExitCode::SUCCESS
      } else {
        gtk::glib::ExitCode::FAILURE
      };
    }
    return match tui::run() {
      Ok(()) => gtk::glib::ExitCode::SUCCESS,
      Err(error) => {
        eprintln!("argvus calculator: {error}");
        gtk::glib::ExitCode::FAILURE
      }
    };
  }
  let application = gtk::Application::builder()
    .application_id("org.argvus.Calculator")
    .build();
  let retained = Rc::new(RefCell::new(None::<Rc<ui::Calculator>>));
  application.connect_activate(move |application| {
    if let Some(calculator) = retained
      .borrow()
      .as_ref()
      .filter(|calculator| calculator.window.is_visible())
    {
      calculator.window.present();
      return;
    }
    let calculator =
      ui::Calculator::new(application, history::path().ok(), preferences::path().ok());
    calculator.window.present();
    *retained.borrow_mut() = Some(calculator);
  });
  application.run()
}
