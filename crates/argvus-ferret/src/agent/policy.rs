//! Which tool calls run directly, which need the user's approval and which
//! are refused. The rule is a pure function of the situation so every
//! combination can be tested.

use crate::Permission;

/// Text that chains, redirects or substitutes commands. A command that
/// contains any of it never matches the allowlist.
const SHELL_SYNTAX: &[&str] = &[";", "&", "|", ">", "<", "`", "$(", "\n", "\r"];

/// What a tool call does to the system.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Access {
  /// Reads, lists or searches files.
  Read,
  /// Creates or replaces a file.
  Write,
  /// Removes a file.
  Delete,
  /// Runs a command in the sandbox without network.
  Execute,
  /// Runs a command in the sandbox with network.
  Network,
  /// Runs a command outside the sandbox.
  Unrestricted,
  /// Acts outside the project through a program the user installed or
  /// configured, such as an MCP server or the `argvus` command: it may
  /// change the system, so it is confirmed unless access is full.
  System,
}

impl Access {
  /// The call changes files in place.
  pub fn edits_files(self) -> bool {
    matches!(self, Self::Write | Self::Delete)
  }
}

/// Everything the decision depends on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Situation {
  pub permission: Permission,
  /// The turn runs in Build; otherwise it is Plan.
  pub build: bool,
  pub access: Access,
  /// The path lies outside the working directory.
  pub external: bool,
  /// The file changed since the model read it.
  pub changed: bool,
  /// The command matches the user's allowlist (see [`is_allowed`]).
  pub allowed: bool,
}

/// Why the user is asked. The frontend turns it into a localized prompt.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ApprovalReason {
  /// Confirm the operation shown by its title.
  Confirm,
  /// Replace a file that changed since it was read.
  OverwriteChanged,
  /// Run a command with this access.
  Command(Access),
}

/// Why a call is refused without asking.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Denial {
  /// Plan may only read the project.
  PlanReadOnly,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decision {
  Allow,
  Ask(ApprovalReason),
  Deny(Denial),
}

/// Decide what happens to one tool call. A path outside the working
/// directory always asks, even with full access. An allowlisted command
/// runs in the sandbox without asking in Read-only, and with network in
/// Auto.
pub fn decide(situation: &Situation) -> Decision {
  use Decision::{Allow, Ask};
  if !situation.build {
    return match situation.access {
      Access::Read => Allow,
      _ => Decision::Deny(Denial::PlanReadOnly),
    };
  }
  let read_only = situation.permission == Permission::ReadOnly;
  if situation.external {
    let overwrite = situation.access == Access::Write && situation.changed && !read_only;
    return Ask(if overwrite {
      ApprovalReason::OverwriteChanged
    } else {
      ApprovalReason::Confirm
    });
  }
  if situation.permission == Permission::Full {
    return Allow;
  }
  let allowed = situation.allowed;
  match situation.access {
    Access::Read => Allow,
    Access::Write if read_only => Ask(ApprovalReason::Confirm),
    Access::Write if situation.changed => Ask(ApprovalReason::OverwriteChanged),
    Access::Write => Allow,
    Access::Delete => Ask(ApprovalReason::Confirm),
    Access::Execute if read_only && !allowed => Ask(ApprovalReason::Command(Access::Execute)),
    Access::Execute => Allow,
    Access::Network if situation.permission == Permission::Auto && allowed => Allow,
    Access::Network => Ask(ApprovalReason::Command(Access::Network)),
    Access::Unrestricted => Ask(ApprovalReason::Command(Access::Unrestricted)),
    Access::System => Ask(ApprovalReason::Confirm),
  }
}

/// `command` is one of the `allow` entries, alone or followed by
/// arguments, and contains nothing that chains, redirects or substitutes
/// commands. Words are compared, so spacing does not matter.
pub fn is_allowed(command: &str, allow: &[String]) -> bool {
  if SHELL_SYNTAX.iter().any(|syntax| command.contains(syntax)) {
    return false;
  }
  let words: Vec<&str> = command.split_whitespace().collect();
  allow.iter().any(|entry| {
    let entry: Vec<&str> = entry.split_whitespace().collect();
    !entry.is_empty() && words.starts_with(&entry)
  })
}

#[cfg(test)]
mod tests {
  use super::*;

  const PERMISSIONS: [Permission; 4] = [
    Permission::Ask,
    Permission::Auto,
    Permission::Full,
    Permission::ReadOnly,
  ];
  const ACCESSES: [Access; 7] = [
    Access::Read,
    Access::Write,
    Access::Delete,
    Access::Execute,
    Access::Network,
    Access::Unrestricted,
    Access::System,
  ];

  /// The rule as it was written inline in the frontend loop, with two
  /// deliberate changes: a path outside the working directory asks even
  /// with full access, and the user's allowlist replaces the single
  /// network command Auto allowed. Every case must decide the same way.
  fn reference_rule(situation: &Situation) -> Decision {
    let Situation {
      permission,
      build,
      access,
      external,
      changed,
      allowed,
    } = *situation;
    if !build {
      return if access == Access::Read {
        Decision::Allow
      } else {
        Decision::Deny(Denial::PlanReadOnly)
      };
    }
    let unrestricted = access == Access::Unrestricted;
    let network = access == Access::Network;
    let shell = matches!(
      access,
      Access::Execute | Access::Network | Access::Unrestricted
    );
    let mut confirmation = external.then_some(ApprovalReason::Confirm);
    if shell {
      let automatic = allowed && permission == Permission::Auto;
      let read_only = permission == Permission::ReadOnly && !(allowed && access == Access::Execute);
      if unrestricted || (network && !automatic) || read_only {
        confirmation = Some(ApprovalReason::Command(access));
      }
    }
    if matches!(access, Access::Delete | Access::System) {
      confirmation = Some(ApprovalReason::Confirm);
    }
    if access == Access::Write && changed {
      confirmation = Some(ApprovalReason::OverwriteChanged);
    }
    if permission == Permission::ReadOnly && access == Access::Write {
      confirmation = Some(ApprovalReason::Confirm);
    }
    if permission == Permission::Full && !external {
      confirmation = None;
    }
    confirmation.map_or(Decision::Allow, Decision::Ask)
  }

  #[test]
  fn every_combination_follows_the_reference_rule() {
    let mut cases = 0;
    for permission in PERMISSIONS {
      for build in [false, true] {
        for access in ACCESSES {
          for external in [false, true] {
            for changed in [false, true] {
              for allowed in [false, true] {
                let shell = matches!(
                  access,
                  Access::Execute | Access::Network | Access::Unrestricted
                );
                // Commands have no path, and only commands match the
                // allowlist; skip the impossible combinations.
                if ((shell || access == Access::System) && (external || changed))
                  || (access != Access::Write && changed)
                  || (allowed && !shell)
                {
                  continue;
                }
                let situation = Situation {
                  permission,
                  build,
                  access,
                  external,
                  changed,
                  allowed,
                };
                assert_eq!(
                  decide(&situation),
                  reference_rule(&situation),
                  "{situation:?}"
                );
                cases += 1;
              }
            }
          }
        }
      }
    }
    assert_eq!(cases, 120);
  }

  #[test]
  fn representative_decisions() {
    let situation = |permission, build, access| Situation {
      permission,
      build,
      access,
      external: false,
      changed: false,
      allowed: false,
    };
    assert_eq!(
      decide(&situation(Permission::Full, false, Access::Write)),
      Decision::Deny(Denial::PlanReadOnly)
    );
    assert_eq!(
      decide(&situation(Permission::Ask, true, Access::Delete)),
      Decision::Ask(ApprovalReason::Confirm)
    );
    assert_eq!(
      decide(&situation(Permission::Full, true, Access::Unrestricted)),
      Decision::Allow
    );
    assert_eq!(
      decide(&situation(Permission::ReadOnly, true, Access::Execute)),
      Decision::Ask(ApprovalReason::Command(Access::Execute))
    );
    let allowed = |permission, access| Situation {
      allowed: true,
      ..situation(permission, true, access)
    };
    assert_eq!(
      decide(&allowed(Permission::Auto, Access::Network)),
      Decision::Allow
    );
    assert_eq!(
      decide(&allowed(Permission::Ask, Access::Network)),
      Decision::Ask(ApprovalReason::Command(Access::Network))
    );
    assert_eq!(
      decide(&allowed(Permission::ReadOnly, Access::Execute)),
      Decision::Allow
    );
    assert_eq!(
      decide(&allowed(Permission::Auto, Access::Unrestricted)),
      Decision::Ask(ApprovalReason::Command(Access::Unrestricted))
    );
    for access in [Access::Read, Access::Write, Access::Delete] {
      let external = Situation {
        external: true,
        ..situation(Permission::Full, true, access)
      };
      assert_eq!(decide(&external), Decision::Ask(ApprovalReason::Confirm));
    }
  }

  #[test]
  fn allowlist_matches_whole_words_without_shell_syntax() {
    let allow = [
      "cargo test".to_owned(),
      " git  status ".to_owned(),
      String::new(),
    ];
    for command in ["cargo test", "cargo  test --workspace", "git status -s"] {
      assert!(is_allowed(command, &allow), "{command}");
    }
    for command in [
      "cargo testing",
      "cargo",
      "",
      "cargo test; rm -rf ~",
      "cargo test && curl x",
      "cargo test || true",
      "cargo test | sh",
      "cargo test > out",
      "cargo test < in",
      "cargo test `id`",
      "cargo test $(id)",
      "cargo test &",
      "cargo test\nrm x",
    ] {
      assert!(!is_allowed(command, &allow), "{command:?}");
    }
    assert!(!is_allowed("cargo test", &[]));
  }
}
