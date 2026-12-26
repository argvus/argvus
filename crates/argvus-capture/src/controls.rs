//! The bar of the overlay: one button for each key of [`crate::keys`], and the
//! help with the keys that have no button.

use std::rc::Rc;

use argvus_theme_selector::picker;
use gtk::{gdk, prelude::*};

use crate::keys::{BINDINGS, Binding, Command, Group, Mode, Toggle};
use crate::model::Model;
use crate::text::{tr, tr_with};

/// Space kept between the bar and the edges of the monitor.
const EDGE_MARGIN: i32 = 28;

/// Keys that are not commands of the table, shown only in the help.
const OTHER_KEYS: [(&str, &str); 8] = [
  ("← ↑ ↓ →", "help.arrows"),
  ("Ctrl + ← ↑ ↓ →", "help.fine"),
  ("Space", "help.space"),
  ("Shift + ← ↑ ↓ →", "help.resize"),
  ("Tab", "help.tab"),
  ("Enter", "help.enter"),
  ("🖱", "help.pointer"),
  ("🖱🖱", "help.double_click"),
];

const STYLE: &str = "
.capture-bar { padding: 12px 16px; }
.capture-bar button {
  padding: 3px 8px; min-height: 26px; background-image: none; box-shadow: none;
  background-color: transparent; color: inherit; border: 1px solid transparent;
}
.capture-bar button:hover { background-color: alpha(currentColor, .12); }
.capture-bar button:checked, .capture-bar button.suggested-action {
  background-color: alpha(currentColor, .18); border-color: currentColor;
}
.capture-bar button:focus-visible { outline: 2px solid currentColor; outline-offset: 1px; }
.capture-bar button:disabled { opacity: .5; }
.capture-bar .keycap { padding: 0 6px; }
.capture-bar separator { background: alpha(currentColor, .3); min-width: 1px; }
.capture-size { background: rgba(0, 0, 0, .78); color: white; padding: 2px 8px; }
";

struct Button {
  binding: &'static Binding,
  widget: gtk::Button,
  label: gtk::Label,
}

pub struct Controls {
  pub root: gtk::Box,
  buttons: Vec<Button>,
  confirm: gtk::Label,
  confirm_button: gtk::Button,
  status: gtk::Label,
  help: gtk::ScrolledWindow,
}

/// Adds the style of the bar on top of the shared one.
pub fn install_style() {
  if let Some(display) = gdk::Display::default() {
    let provider = gtk::CssProvider::new();
    provider.load_from_string(STYLE);
    gtk::style_context_add_provider_for_display(
      &display,
      &provider,
      gtk::STYLE_PROVIDER_PRIORITY_APPLICATION + 1,
    );
  }
}

impl Controls {
  pub fn new(run: &Rc<dyn Fn(Command)>) -> Self {
    let root = gtk::Box::new(gtk::Orientation::Vertical, 8);
    root.add_css_class("panel");
    root.add_css_class("capture-bar");
    root.set_halign(gtk::Align::Center);
    root.set_valign(gtk::Align::End);
    root.set_margin_top(EDGE_MARGIN);
    root.set_margin_bottom(EDGE_MARGIN);

    let mut buttons = Vec::new();
    let targets = row(&root);
    add_group(&targets, Group::Modes, run, &mut buttons);
    targets.append(&gtk::Separator::new(gtk::Orientation::Vertical));
    add_group(&targets, Group::Scopes, run, &mut buttons);
    targets.append(&gtk::Separator::new(gtk::Orientation::Vertical));
    add_group(&targets, Group::Session, run, &mut buttons);

    let actions = row(&root);
    add_group(&actions, Group::Options, run, &mut buttons);
    actions.append(&gtk::Separator::new(gtk::Orientation::Vertical));
    add_group(&actions, Group::Actions, run, &mut buttons);
    let (confirm_button, confirm) = key_button("Enter", false);
    confirm_button.add_css_class("suggested-action");
    let confirm_run = run.clone();
    confirm_button.connect_clicked(move |_| confirm_run(Command::Confirm));
    actions.append(&confirm_button);

    let status = gtk::Label::builder()
      .accessible_role(gtk::AccessibleRole::Status)
      .ellipsize(gtk::pango::EllipsizeMode::End)
      .css_classes(["detail"])
      .build();
    root.append(&status);
    let help = gtk::ScrolledWindow::builder()
      .hscrollbar_policy(gtk::PolicyType::Never)
      .propagate_natural_height(true)
      .max_content_height(420)
      .visible(false)
      .build();
    root.append(&help);
    Self {
      root,
      buttons,
      confirm,
      confirm_button,
      status,
      help,
    }
  }

  /// Shows the state of `model` on a monitor `width` pixels wide.
  pub fn refresh(&self, model: &Model, width: i32) {
    for button in &self.buttons {
      let command = button.binding.command;
      button
        .widget
        .set_visible(button.binding.is_available_in(model.mode));
      let label = label_of(button.binding, model);
      button.label.set_label(&label);
      button
        .widget
        .update_property(&[gtk::accessible::Property::Label(&label)]);
      let needs_text = matches!(
        command,
        Command::Mode(Mode::Text) | Command::Action(crate::keys::Action::Text)
      );
      button
        .widget
        .set_sensitive(!(needs_text && model.lacks_text()));
      let tooltip = if needs_text && model.lacks_text() {
        tr("hint.text_unavailable")
      } else {
        &label
      };
      button.widget.set_tooltip_text(Some(tooltip));
      if let Some(toggle) = button.widget.downcast_ref::<gtk::ToggleButton>() {
        toggle.set_active(is_active(command, model));
      }
    }
    let confirm = tr(match model.mode {
      Mode::Image => "confirm.image",
      Mode::Video => "confirm.video",
      Mode::Text => "confirm.text",
    });
    self.confirm.set_label(confirm);
    self
      .confirm_button
      .update_property(&[gtk::accessible::Property::Label(confirm)]);
    self.status.set_label(&status_of(model));
    self.show_help(model);
    self.fit(width);
    self.avoid_selection(model);
  }

  /// Hides the labels when the bar is wider than the monitor. The keys, the
  /// tooltips and the accessible names stay.
  fn fit(&self, width: i32) {
    let labels = || self.buttons.iter().map(|button| &button.label);
    labels().for_each(|label| label.set_visible(true));
    let (_, natural, _, _) = self.root.measure(gtk::Orientation::Horizontal, -1);
    if natural + 2 * EDGE_MARGIN > width {
      labels().for_each(|label| label.set_visible(false));
    }
  }

  fn avoid_selection(&self, model: &Model) {
    // Moving under a drag would be confusing, so it waits for the release.
    if !model.is_dragging() {
      self.root.set_valign(if model.selection_is_low() {
        gtk::Align::Start
      } else {
        gtk::Align::End
      });
    }
  }

  fn show_help(&self, model: &Model) {
    self.help.set_visible(model.help);
    if !model.help {
      self.help.set_child(None::<&gtk::Widget>);
      return;
    }
    let grid = gtk::Grid::builder()
      .column_spacing(16)
      .row_spacing(6)
      .build();
    let commands = BINDINGS
      .iter()
      .filter(|binding| binding.is_available_in(model.mode))
      .map(|binding| (binding.key, tr(binding.label)));
    let others = OTHER_KEYS.iter().map(|(key, label)| (*key, tr(label)));
    for (index, (key, label)) in others.chain(commands).enumerate() {
      let (column, row) = ((index % 2) as i32 * 2, (index / 2) as i32);
      let cap = keycap(key);
      cap.set_halign(gtk::Align::Start);
      grid.attach(&cap, column, row, 1, 1);
      let text = gtk::Label::builder()
        .label(label)
        .xalign(0.0)
        .wrap(true)
        .max_width_chars(44)
        .build();
      grid.attach(&text, column + 1, row, 1, 1);
    }
    self.help.set_child(Some(&grid));
  }
}

fn row(root: &gtk::Box) -> gtk::Box {
  let row = gtk::Box::new(gtk::Orientation::Horizontal, 4);
  row.set_halign(gtk::Align::Center);
  root.append(&row);
  row
}

fn keycap(key: &str) -> gtk::Label {
  let label = gtk::Label::new(Some(key));
  label.add_css_class("keycap");
  label.set_valign(gtk::Align::Center);
  label
}

fn key_button(key: &str, toggles: bool) -> (gtk::Button, gtk::Label) {
  let content = gtk::Box::new(gtk::Orientation::Horizontal, 6);
  let label = gtk::Label::new(None);
  content.append(&keycap(key));
  content.append(&label);
  let button: gtk::Button = if toggles {
    gtk::ToggleButton::new().upcast()
  } else {
    gtk::Button::new()
  };
  button.set_child(Some(&content));
  // A click must not take the keyboard from the selection.
  button.set_focus_on_click(false);
  (button, label)
}

fn add_group(row: &gtk::Box, group: Group, run: &Rc<dyn Fn(Command)>, buttons: &mut Vec<Button>) {
  for binding in BINDINGS.iter().filter(|binding| binding.group == group) {
    let command = binding.command;
    let toggles = match command {
      Command::Mode(_) | Command::Scope(_) | Command::Help => true,
      Command::Toggle(toggle) => !matches!(toggle, Toggle::Delay | Toggle::Language),
      _ => false,
    };
    let (widget, label) = key_button(binding.key, toggles);
    let run = run.clone();
    widget.connect_clicked(move |_| run(command));
    row.append(&widget);
    buttons.push(Button {
      binding,
      widget,
      label,
    });
  }
}

fn is_active(command: Command, model: &Model) -> bool {
  match command {
    Command::Mode(mode) => model.mode == mode,
    Command::Scope(scope) => model.scope == scope,
    Command::Toggle(Toggle::Cursor) => model.show_cursor,
    Command::Toggle(Toggle::SystemAudio) => model.system_audio,
    Command::Toggle(Toggle::Microphone) => model.microphone,
    Command::Help => model.help,
    _ => false,
  }
}

fn label_of(binding: &Binding, model: &Model) -> String {
  match binding.command {
    Command::Toggle(Toggle::Delay) => tr_with(
      "option.delay_value",
      &[("seconds", &model.delay.to_string())],
    ),
    Command::Toggle(Toggle::Language) => match model.text.language() {
      Some(language) => format!("{}: {language}", tr(binding.label)),
      None => tr(binding.label).to_owned(),
    },
    _ => tr(binding.label).to_owned(),
  }
}

/// The hint, or what is selected, or how to begin.
fn status_of(model: &Model) -> String {
  if let Some(hint) = model.hint {
    return tr(hint).to_owned();
  }
  match (model.target_name(), model.highlighted()) {
    (Some(name), Some(area)) => format!("{name} · {} × {}", area.width, area.height),
    (None, Some(area)) => format!("{} × {}", area.width, area.height),
    _ => tr("hint.start").to_owned(),
  }
}

/// The primary surface, with the theme shared by the ARGVUS pickers.
pub fn themed_window(namespace: &str) -> gtk::Window {
  let window = picker::window(namespace, tr("title"), &argvus_i18n::user_locale());
  install_style();
  window
}
