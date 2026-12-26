//! The one table of the keys of the overlay. The handler, the buttons and the
//! help are all made from it, so they cannot disagree.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
  Image,
  Video,
  Text,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scope {
  Region,
  Window,
  Monitor,
  All,
}

/// What is done with a captured image.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
  Copy,
  Save,
  Annotate,
  Text,
  Qr,
  Pin,
}

/// An option of the overlay that a key or a click changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Toggle {
  Delay,
  Cursor,
  SystemAudio,
  Microphone,
  Language,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
  Mode(Mode),
  Scope(Scope),
  Toggle(Toggle),
  Action(Action),
  /// The default action of the mode.
  Confirm,
  History,
  Help,
  Back,
}

/// The rows of controls of the bar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
  Modes,
  Scopes,
  Options,
  Actions,
  Session,
}

pub struct Binding {
  /// The name drawn on the key.
  pub key: &'static str,
  pub command: Command,
  /// The translation key of the label.
  pub label: &'static str,
  pub group: Group,
  /// The modes that have this command.
  modes: &'static [Mode],
}

impl Binding {
  pub fn is_available_in(&self, mode: Mode) -> bool {
    self.modes.contains(&mode)
  }
}

const EVERY_MODE: &[Mode] = &[Mode::Image, Mode::Video, Mode::Text];
const IMAGE: &[Mode] = &[Mode::Image];
const VIDEO: &[Mode] = &[Mode::Video];
const TEXT: &[Mode] = &[Mode::Text];
const PICTURE: &[Mode] = &[Mode::Image, Mode::Text];

const fn binding(
  key: &'static str,
  command: Command,
  label: &'static str,
  group: Group,
  modes: &'static [Mode],
) -> Binding {
  Binding {
    key,
    command,
    label,
    group,
    modes,
  }
}

pub const BINDINGS: [Binding; 21] = [
  binding(
    "1",
    Command::Mode(Mode::Image),
    "mode.image",
    Group::Modes,
    EVERY_MODE,
  ),
  binding(
    "2",
    Command::Mode(Mode::Video),
    "mode.video",
    Group::Modes,
    EVERY_MODE,
  ),
  binding(
    "3",
    Command::Mode(Mode::Text),
    "mode.text",
    Group::Modes,
    EVERY_MODE,
  ),
  binding(
    "R",
    Command::Scope(Scope::Region),
    "scope.region",
    Group::Scopes,
    EVERY_MODE,
  ),
  binding(
    "W",
    Command::Scope(Scope::Window),
    "scope.window",
    Group::Scopes,
    EVERY_MODE,
  ),
  binding(
    "M",
    Command::Scope(Scope::Monitor),
    "scope.monitor",
    Group::Scopes,
    EVERY_MODE,
  ),
  binding(
    "A",
    Command::Scope(Scope::All),
    "scope.all",
    Group::Scopes,
    IMAGE,
  ),
  binding(
    "D",
    Command::Toggle(Toggle::Delay),
    "option.delay",
    Group::Options,
    EVERY_MODE,
  ),
  binding(
    "K",
    Command::Toggle(Toggle::Cursor),
    "option.cursor",
    Group::Options,
    IMAGE,
  ),
  binding(
    "O",
    Command::Toggle(Toggle::SystemAudio),
    "option.system_audio",
    Group::Options,
    VIDEO,
  ),
  binding(
    "N",
    Command::Toggle(Toggle::Microphone),
    "option.microphone",
    Group::Options,
    VIDEO,
  ),
  binding(
    "L",
    Command::Toggle(Toggle::Language),
    "option.language",
    Group::Options,
    TEXT,
  ),
  binding(
    "C",
    Command::Action(Action::Copy),
    "action.copy",
    Group::Actions,
    IMAGE,
  ),
  binding(
    "S",
    Command::Action(Action::Save),
    "action.save",
    Group::Actions,
    IMAGE,
  ),
  binding(
    "E",
    Command::Action(Action::Annotate),
    "action.annotate",
    Group::Actions,
    IMAGE,
  ),
  binding(
    "T",
    Command::Action(Action::Text),
    "action.text",
    Group::Actions,
    IMAGE,
  ),
  binding(
    "Q",
    Command::Action(Action::Qr),
    "action.qr",
    Group::Actions,
    PICTURE,
  ),
  binding(
    "P",
    Command::Action(Action::Pin),
    "action.pin",
    Group::Actions,
    IMAGE,
  ),
  binding(
    "H",
    Command::History,
    "action.history",
    Group::Session,
    EVERY_MODE,
  ),
  binding("?", Command::Help, "help", Group::Session, EVERY_MODE),
  binding("Esc", Command::Back, "back", Group::Session, EVERY_MODE),
];

/// The command of a printed character in `mode`, in any case.
pub fn command_for(character: char, mode: Mode) -> Option<Command> {
  let mut buffer = [0; 4];
  let typed = character.to_ascii_uppercase().encode_utf8(&mut buffer);
  BINDINGS
    .iter()
    .find(|binding| binding.key == typed && binding.is_available_in(mode))
    .map(|binding| binding.command)
}

#[cfg(test)]
mod tests {
  use super::*;
  use std::collections::HashSet;

  #[test]
  fn no_key_has_two_commands_in_the_same_mode() {
    for mode in [Mode::Image, Mode::Video, Mode::Text] {
      let mut keys = HashSet::new();
      for binding in BINDINGS.iter().filter(|b| b.is_available_in(mode)) {
        assert!(keys.insert(binding.key), "{} in {mode:?}", binding.key);
      }
    }
  }

  #[test]
  fn letters_work_in_any_case_and_only_in_their_modes() {
    let copy = Some(Command::Action(Action::Copy));
    assert_eq!(command_for('c', Mode::Image), copy);
    assert_eq!(command_for('C', Mode::Image), copy);
    assert_eq!(command_for('c', Mode::Video), None);
    assert_eq!(
      command_for('n', Mode::Video),
      Some(Command::Toggle(Toggle::Microphone))
    );
    assert_eq!(command_for('?', Mode::Text), Some(Command::Help));
    assert_eq!(command_for('z', Mode::Image), None);
  }

  #[test]
  fn every_command_has_a_label_in_the_catalog() {
    let lang = argvus_i18n::Lang::for_domain("en-US", crate::text::DOMAIN);
    for binding in &BINDINGS {
      assert_ne!(lang.tr(binding.label), binding.label);
    }
  }
}
