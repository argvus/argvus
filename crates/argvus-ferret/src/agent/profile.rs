//! Agent profiles: the instructions, tools, mode and limits a Plan or Build
//! turn runs with.
//!
//! A profile is a Markdown file whose `---` block of fields comes first and
//! whose body is the system prompt. Ferret ships the profiles in
//! `profiles/`; a project replaces one, or adds its own, with
//! `.agents/agents/<name>.md`, read like `$skill` files.

use std::fmt;
use std::io;
use std::path::Path;

use super::tools::EXTENSION_SEPARATOR;
use crate::settings::Options;
use crate::{Mode, Permission};

/// Largest profile file read from a project.
const FILE_LIMIT: u64 = 32 * 1024;
/// Project profiles, relative to the project.
pub const PROJECT_DIRECTORY: &str = ".agents/agents";
/// The profile of a Plan turn when none is chosen.
pub const PLANNER: &str = "planner";
/// The profile of a Build turn when none is chosen.
pub const CODER: &str = "coder";
/// The tool that hands a task to another agent.
pub const DELEGATE: &str = "delegate";

/// Profiles shipped with Ferret, by name.
const BUILT_IN: [(&str, &str); 6] = [
  ("coder", include_str!("profiles/coder.md")),
  ("committer", include_str!("profiles/committer.md")),
  ("explorer", include_str!("profiles/explorer.md")),
  ("packager", include_str!("profiles/packager.md")),
  ("planner", include_str!("profiles/planner.md")),
  ("reviewer", include_str!("profiles/reviewer.md")),
];

/// Where a profile comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origin {
  BuiltIn,
  Project,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Profile {
  pub name: String,
  pub description: String,
  /// Tools the profile may use; `None` offers every tool of the mode.
  pub tools: Option<Vec<String>>,
  /// `Plan` keeps every turn of the profile read-only; `Build` lets it
  /// change the project when the session is in Build.
  pub mode: Option<Mode>,
  /// The most the profile may do; the session permission still applies.
  pub permission: Option<Permission>,
  /// Model the profile runs with instead of the session model.
  pub model: Option<String>,
  pub max_steps: Option<u32>,
  pub temperature: Option<f64>,
  /// The system prompt: the body of the file.
  pub prompt: String,
  pub origin: Origin,
}

/// Why a profile cannot be used.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProfileError {
  /// No profile has this name.
  Unknown(String),
  /// The file does not start with a closed `---` block of fields.
  MissingFrontmatter,
  /// The field line, counted from the start of the file, is not
  /// `key: value` or a list item.
  Syntax(usize),
  Duplicate(String),
  /// The `name` field differs from the file name.
  NameMismatch(String),
  /// A required field, or the instructions, are missing.
  Missing(&'static str),
  InvalidValue {
    field: String,
    value: String,
  },
  UnknownTool(String),
  Unreadable(String),
}

impl fmt::Display for ProfileError {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Self::Unknown(name) => write!(formatter, "unknown agent {name}"),
      Self::MissingFrontmatter => {
        formatter.write_str("the file must start with a block of fields between --- lines")
      }
      Self::Syntax(line) => write!(formatter, "line {line} is not `key: value`"),
      Self::Duplicate(field) => write!(formatter, "the field {field} appears twice"),
      Self::NameMismatch(name) => write!(formatter, "the name {name} differs from the file name"),
      Self::Missing("instructions") => formatter.write_str("no instructions after the fields"),
      Self::Missing(field) => write!(formatter, "the field {field} is missing"),
      Self::InvalidValue { field, value } => write!(formatter, "invalid {field}: {value}"),
      Self::UnknownTool(tool) => write!(formatter, "unknown tool {tool}"),
      Self::Unreadable(error) => formatter.write_str(error),
    }
  }
}

impl std::error::Error for ProfileError {}

/// A frontmatter value.
#[derive(Debug, PartialEq)]
enum Field {
  Text(String),
  List(Vec<String>),
}

/// The fields of a profile in file order.
type Fields = Vec<(String, Field)>;

impl Profile {
  /// Whether a turn of the profile may change the project, given whether
  /// the session allows it: a Plan profile never does.
  pub fn builds(&self, build: bool) -> bool {
    build && self.mode != Some(Mode::Plan)
  }

  /// The session permission, lowered to the profile's when that is
  /// stricter.
  pub fn permission_within(&self, session: Permission) -> Permission {
    match self.permission {
      Some(limit) if strictness(limit) > strictness(session) => limit,
      _ => session,
    }
  }

  /// The profile offers `tool`. An entry that ends in `__` offers every
  /// extension tool whose name starts with it, such as `mcp__` or
  /// `mcp__github__`.
  pub fn allows(&self, tool: &str) -> bool {
    self.tools.as_ref().is_none_or(|tools| {
      tools.iter().any(|allowed| {
        allowed == tool
          || (allowed.ends_with(EXTENSION_SEPARATOR) && tool.starts_with(allowed.as_str()))
      })
    })
  }

  /// Apply the profile's step limit and temperature to `options`.
  pub fn apply(&self, options: &mut Options) {
    if let Some(steps) = self.max_steps {
      options.agent.max_steps = Some(steps);
    }
    if let Some(temperature) = self.temperature {
      options.sampling.temperature = Some(temperature);
    }
  }
}

/// How much a permission holds back, from Full to Read-only.
fn strictness(permission: Permission) -> u8 {
  match permission {
    Permission::Full => 0,
    Permission::Auto => 1,
    Permission::Ask => 2,
    Permission::ReadOnly => 3,
  }
}

/// The profile a turn uses when none is chosen.
pub fn default_name(build: bool) -> &'static str {
  if build { CODER } else { PLANNER }
}

/// A name a profile file may have: letters, digits, `-` and `_`.
pub fn valid_name(name: &str) -> bool {
  !name.is_empty()
    && name.len() <= 64
    && name
      .chars()
      .all(|character| character.is_ascii_alphanumeric() || matches!(character, '-' | '_'))
}

/// The built-in profile `name`.
pub fn built_in(name: &str) -> Option<Profile> {
  let (name, text) = BUILT_IN.iter().find(|(built_in, _)| *built_in == name)?;
  Some(parse(name, text, Origin::BuiltIn).expect("built-in profiles are valid"))
}

/// The profile `name`: the project file when there is one, otherwise the
/// built-in profile.
///
/// # Errors
///
/// `Unknown` when neither exists; any other error describes an invalid or
/// unreadable project file.
pub fn load(root: &Path, name: &str) -> Result<Profile, ProfileError> {
  if !valid_name(name) {
    return Err(ProfileError::Unknown(name.to_owned()));
  }
  let relative = Path::new("agents").join(format!("{name}.md"));
  match crate::workspace::agents_file(root, &relative, FILE_LIMIT) {
    Ok(text) => parse(name, &text, Origin::Project),
    Err(error) if error.kind() == io::ErrorKind::NotFound => {
      built_in(name).ok_or_else(|| ProfileError::Unknown(name.to_owned()))
    }
    Err(error) => Err(ProfileError::Unreadable(error.to_string())),
  }
}

/// Every usable profile sorted by name, project files replacing built-in
/// profiles of the same name, and the project files that cannot be used.
pub fn available(root: &Path) -> (Vec<Profile>, Vec<(String, ProfileError)>) {
  let mut profiles: Vec<Profile> = BUILT_IN
    .iter()
    .filter_map(|(name, _)| built_in(name))
    .collect();
  let mut invalid = Vec::new();
  for name in project_names(root) {
    match load(root, &name) {
      Ok(profile) => {
        profiles.retain(|known| known.name != name);
        profiles.push(profile);
      }
      Err(error) => invalid.push((name, error)),
    }
  }
  profiles.sort_by(|left, right| left.name.cmp(&right.name));
  (profiles, invalid)
}

/// Names of the profile files of a project with `AGENTS.md`.
fn project_names(root: &Path) -> Vec<String> {
  if !root.join("AGENTS.md").is_file() {
    return Vec::new();
  }
  let Ok(entries) = std::fs::read_dir(root.join(PROJECT_DIRECTORY)) else {
    return Vec::new();
  };
  let mut names: Vec<String> = entries
    .flatten()
    .filter_map(|entry| {
      let file = entry.file_name().into_string().ok()?;
      let name = file.strip_suffix(".md")?;
      valid_name(name).then(|| name.to_owned())
    })
    .collect();
  names.sort_unstable();
  names
}

/// Read a profile file named `name`. Fields other tools define are ignored,
/// so files shared with them still load.
///
/// # Errors
///
/// Returns the first problem of the fields or the body.
pub fn parse(name: &str, text: &str, origin: Origin) -> Result<Profile, ProfileError> {
  let (fields, body) = frontmatter(text)?;
  let mut profile = Profile {
    name: name.to_owned(),
    description: String::new(),
    tools: None,
    mode: None,
    permission: None,
    model: None,
    max_steps: None,
    temperature: None,
    prompt: body.trim().to_owned(),
    origin,
  };
  for (key, value) in fields {
    let invalid = |value: &str| ProfileError::InvalidValue {
      field: key.clone(),
      value: value.to_owned(),
    };
    match key.as_str() {
      "name" => {
        if let Some(found) = single(&key, value)?
          && found != name
        {
          return Err(ProfileError::NameMismatch(found));
        }
      }
      "description" => profile.description = single(&key, value)?.unwrap_or_default(),
      "tools" => profile.tools = Some(tool_list(value)?),
      "mode" => {
        profile.mode = match single(&key, value)?.as_deref() {
          None => None,
          Some("plan") => Some(Mode::Plan),
          Some("build") => Some(Mode::Build),
          Some(other) => return Err(invalid(other)),
        };
      }
      "permission" => {
        profile.permission = match single(&key, value)?.as_deref() {
          None => None,
          Some("ask") => Some(Permission::Ask),
          Some("auto") => Some(Permission::Auto),
          Some("full") => Some(Permission::Full),
          Some("read_only" | "read-only") => Some(Permission::ReadOnly),
          Some(other) => return Err(invalid(other)),
        };
      }
      "model" => profile.model = single(&key, value)?,
      "max_steps" => {
        profile.max_steps = match single(&key, value)? {
          None => None,
          Some(text) => Some(
            setting("max_steps", &text)
              .and_then(|value| value.as_u64())
              .and_then(|steps| u32::try_from(steps).ok())
              .ok_or_else(|| invalid(&text))?,
          ),
        };
      }
      "temperature" => {
        profile.temperature = match single(&key, value)? {
          None => None,
          Some(text) => Some(
            setting("temperature", &text)
              .and_then(|value| value.as_f64())
              .ok_or_else(|| invalid(&text))?,
          ),
        };
      }
      _ => {}
    }
  }
  if profile.description.is_empty() {
    return Err(ProfileError::Missing("description"));
  }
  if profile.prompt.is_empty() {
    return Err(ProfileError::Missing("instructions"));
  }
  Ok(profile)
}

/// `text` checked against the setting `name`, as `/set` checks it.
fn setting(name: &str, text: &str) -> Option<serde_json::Value> {
  crate::settings::parameter(name).kind.parse(name, text).ok()
}

/// The text of a field that takes one value; an empty field is unset.
fn single(key: &str, value: Field) -> Result<Option<String>, ProfileError> {
  match value {
    Field::Text(text) if text.is_empty() => Ok(None),
    Field::Text(text) => Ok(Some(text)),
    Field::List(items) if items.is_empty() => Ok(None),
    Field::List(items) => Err(ProfileError::InvalidValue {
      field: key.to_owned(),
      value: items.join(", "),
    }),
  }
}

/// The tools of a `tools` field: a list or comma-separated text.
fn tool_list(value: Field) -> Result<Vec<String>, ProfileError> {
  let items = match value {
    Field::Text(text) => text
      .split(',')
      .map(|tool| tool.trim().to_owned())
      .filter(|tool| !tool.is_empty())
      .collect(),
    Field::List(items) => items,
  };
  let mut tools: Vec<String> = Vec::with_capacity(items.len());
  for tool in items {
    // Extension tools are known only when a turn starts, so their names
    // are accepted as written.
    let extension = tool.contains(EXTENSION_SEPARATOR);
    if tool != DELEGATE && !extension && super::tools::find(&tool).is_none() {
      return Err(ProfileError::UnknownTool(tool));
    }
    if !tools.contains(&tool) {
      tools.push(tool);
    }
  }
  Ok(tools)
}

/// The fields between the `---` lines and the body after them. Supports
/// `key: value`, quoted values, `[a, b]` lists, `- item` lists under an
/// empty key and `#` comments.
fn frontmatter(text: &str) -> Result<(Fields, &str), ProfileError> {
  let text = text.strip_prefix('\u{feff}').unwrap_or(text);
  let mut lines = text.split_inclusive('\n');
  let first = lines.next().unwrap_or_default();
  if first.trim_end() != "---" {
    return Err(ProfileError::MissingFrontmatter);
  }
  let mut offset = first.len();
  let mut fields: Vec<(String, Field)> = Vec::new();
  let mut list_open = false;
  for (index, line) in lines.enumerate() {
    let number = index + 2;
    offset += line.len();
    let line = line.trim_end_matches(['\n', '\r']);
    if line.trim_end() == "---" {
      return Ok((fields, &text[offset..]));
    }
    let trimmed = line.trim();
    if trimmed.is_empty() || trimmed.starts_with('#') {
      continue;
    }
    if let Some(item) = trimmed.strip_prefix("- ") {
      match fields.last_mut() {
        Some((_, Field::List(items))) if list_open => {
          items.push(scalar(item).ok_or(ProfileError::Syntax(number))?);
        }
        _ => return Err(ProfileError::Syntax(number)),
      }
      continue;
    }
    if line.starts_with(char::is_whitespace) {
      return Err(ProfileError::Syntax(number));
    }
    let (key, value) = line.split_once(':').ok_or(ProfileError::Syntax(number))?;
    let key = key.trim();
    if key.is_empty() || key.contains(char::is_whitespace) {
      return Err(ProfileError::Syntax(number));
    }
    if fields.iter().any(|(known, _)| known == key) {
      return Err(ProfileError::Duplicate(key.to_owned()));
    }
    let value = value.trim();
    list_open = value.is_empty() || value.starts_with('#');
    let field = if list_open {
      Field::List(Vec::new())
    } else if let Some(inner) = value.strip_prefix('[') {
      let inner = without_comment(inner)
        .strip_suffix(']')
        .ok_or(ProfileError::Syntax(number))?;
      Field::List(
        inner
          .split(',')
          .map(|item| scalar(item).ok_or(ProfileError::Syntax(number)))
          .filter(|item| !matches!(item, Ok(item) if item.is_empty()))
          .collect::<Result<_, _>>()?,
      )
    } else {
      Field::Text(scalar(value).ok_or(ProfileError::Syntax(number))?)
    };
    fields.push((key.to_owned(), field));
  }
  Err(ProfileError::MissingFrontmatter)
}

/// One value: the text between quotes, or the text before a comment.
/// `None` when a quote is not closed or text follows it.
fn scalar(value: &str) -> Option<String> {
  let value = value.trim();
  for quote in ['"', '\''] {
    if let Some(rest) = value.strip_prefix(quote) {
      let (inner, after) = rest.split_once(quote)?;
      let after = after.trim();
      return (after.is_empty() || after.starts_with('#')).then(|| inner.to_owned());
    }
  }
  Some(without_comment(value).to_owned())
}

/// `value` without a ` # comment` at its end.
fn without_comment(value: &str) -> &str {
  value
    .find(" #")
    .or_else(|| value.find("\t#"))
    .map_or(value, |end| &value[..end])
    .trim_end()
}

#[cfg(test)]
mod tests {
  use super::*;

  const REVIEWER: &str = "---
name: reviewer
description: Reviews the diff   # shown by /agents
tools: [read, grep, shell]
mode: plan                  # plan | build
permission: ask
model: qwen2.5-coder:14b
max_steps: 20
temperature: 0.2
color: red
---
Review the diff.
";

  #[test]
  fn every_built_in_profile_parses_under_its_name() {
    for (name, _) in BUILT_IN {
      let profile = built_in(name).unwrap();
      assert_eq!(profile.name, name);
      assert_eq!(profile.origin, Origin::BuiltIn);
      assert!(!profile.description.is_empty() && !profile.prompt.is_empty());
    }
    assert_eq!(built_in(PLANNER).unwrap().mode, Some(Mode::Plan));
    assert_eq!(built_in(CODER).unwrap().mode, Some(Mode::Build));
    assert_eq!(default_name(false), PLANNER);
    assert_eq!(default_name(true), CODER);
    let explorer = built_in("explorer").unwrap();
    assert!(explorer.allows("grep") && !explorer.allows("shell") && !explorer.allows(DELEGATE));
    assert!(built_in(CODER).unwrap().allows(DELEGATE));
  }

  #[test]
  fn fields_parse_with_comments_and_extra_fields_are_ignored() {
    let profile = parse("reviewer", REVIEWER, Origin::Project).unwrap();
    assert_eq!(
      profile,
      Profile {
        name: "reviewer".into(),
        description: "Reviews the diff".into(),
        tools: Some(vec!["read".into(), "grep".into(), "shell".into()]),
        mode: Some(Mode::Plan),
        permission: Some(Permission::Ask),
        model: Some("qwen2.5-coder:14b".into()),
        max_steps: Some(20),
        temperature: Some(0.2),
        prompt: "Review the diff.".into(),
        origin: Origin::Project,
      }
    );
    let block = "---\ndescription: 'Quoted: with a colon'\ntools:\n  - read\n  - \"glob\"\nmodel:\n---\n\nBody\n";
    let profile = parse("any", block, Origin::Project).unwrap();
    assert_eq!(profile.description, "Quoted: with a colon");
    assert_eq!(profile.tools, Some(vec!["read".into(), "glob".into()]));
    assert_eq!(profile.model, None);
    let text = "---\ndescription: d\ntools: read, grep, read\n---\nBody";
    let profile = parse("any", text, Origin::Project).unwrap();
    assert_eq!(profile.tools, Some(vec!["read".into(), "grep".into()]));
  }

  #[test]
  fn invalid_files_name_their_problem() {
    let cases: [(&str, ProfileError); 12] = [
      ("Body only", ProfileError::MissingFrontmatter),
      ("---\ndescription: d\n", ProfileError::MissingFrontmatter),
      ("---\ndescription d\n---\nBody", ProfileError::Syntax(2)),
      ("---\n  - read\n---\nBody", ProfileError::Syntax(2)),
      (
        "---\ndescription: d\ndescription: e\n---\nBody",
        ProfileError::Duplicate("description".into()),
      ),
      (
        "---\nname: other\ndescription: d\n---\nBody",
        ProfileError::NameMismatch("other".into()),
      ),
      (
        "---\nmode: plan\n---\nBody",
        ProfileError::Missing("description"),
      ),
      (
        "---\ndescription: d\n---\n\n",
        ProfileError::Missing("instructions"),
      ),
      (
        "---\ndescription: d\ntools: [read, rm]\n---\nBody",
        ProfileError::UnknownTool("rm".into()),
      ),
      (
        "---\ndescription: d\nmode: chat\n---\nBody",
        ProfileError::InvalidValue {
          field: "mode".into(),
          value: "chat".into(),
        },
      ),
      (
        "---\ndescription: d\nmax_steps: 0\n---\nBody",
        ProfileError::InvalidValue {
          field: "max_steps".into(),
          value: "0".into(),
        },
      ),
      (
        "---\ndescription: d\ntemperature: 9\n---\nBody",
        ProfileError::InvalidValue {
          field: "temperature".into(),
          value: "9".into(),
        },
      ),
    ];
    for (text, error) in cases {
      assert_eq!(parse("any", text, Origin::Project), Err(error), "{text}");
    }
  }

  #[test]
  fn the_profile_never_raises_the_session_permission_or_mode() {
    let mut profile = built_in("explorer").unwrap();
    let permissions = [
      Permission::Full,
      Permission::Auto,
      Permission::Ask,
      Permission::ReadOnly,
    ];
    for limit in permissions {
      profile.permission = Some(limit);
      for session in permissions {
        let effective = profile.permission_within(session);
        assert_eq!(
          strictness(effective),
          strictness(limit).max(strictness(session))
        );
      }
    }
    profile.permission = None;
    assert_eq!(
      profile.permission_within(Permission::Full),
      Permission::Full
    );
    assert!(!profile.builds(true));
    let coder = built_in(CODER).unwrap();
    assert!(coder.builds(true) && !coder.builds(false));
    let mut options = Options::default();
    built_in("reviewer").unwrap().apply(&mut options);
    assert_eq!(options.max_steps(), 20);
    assert_eq!(options.sampling.temperature, Some(0.2));
  }

  #[test]
  fn project_files_replace_built_in_profiles_only_with_agents_md() {
    let project = tempfile::tempdir().unwrap();
    let root = project.path();
    let directory = root.join(PROJECT_DIRECTORY);
    std::fs::create_dir_all(&directory).unwrap();
    std::fs::write(
      directory.join("explorer.md"),
      "---\ndescription: Local explorer\n---\nLook around.",
    )
    .unwrap();
    std::fs::write(directory.join("broken.md"), "no fields").unwrap();
    // Without AGENTS.md the project files are not read.
    assert_eq!(load(root, "explorer").unwrap().origin, Origin::BuiltIn);
    assert!(available(root).1.is_empty());
    std::fs::write(root.join("AGENTS.md"), "# Rules\n").unwrap();
    let explorer = load(root, "explorer").unwrap();
    assert_eq!(
      (explorer.origin, explorer.description.as_str()),
      (Origin::Project, "Local explorer")
    );
    assert_eq!(load(root, "broken"), Err(ProfileError::MissingFrontmatter));
    assert_eq!(
      load(root, "missing"),
      Err(ProfileError::Unknown("missing".into()))
    );
    assert_eq!(
      load(root, "../AGENTS"),
      Err(ProfileError::Unknown("../AGENTS".into()))
    );
    let (profiles, invalid) = available(root);
    let names: Vec<&str> = profiles
      .iter()
      .map(|profile| profile.name.as_str())
      .collect();
    assert_eq!(
      names,
      [
        "coder",
        "committer",
        "explorer",
        "packager",
        "planner",
        "reviewer"
      ]
    );
    assert_eq!(profiles[2].origin, Origin::Project);
    assert_eq!(
      invalid,
      [("broken".to_owned(), ProfileError::MissingFrontmatter)]
    );
  }
}
