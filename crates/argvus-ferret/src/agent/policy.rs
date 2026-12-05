//! Which tool calls run directly, which need the user's approval and which
//! are refused. The rule is a pure function of the situation so every
//! combination can be tested.

use crate::Permission;

/// The only command that `Permission::Auto` lets use the network without
/// asking: a metadata request to the Hugging Face catalog.
pub const AUTOMATIC_NETWORK_COMMAND: &str = "curl -q --head https://huggingface.co/";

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
  /// The command is `AUTOMATIC_NETWORK_COMMAND`.
  pub automatic_network: bool,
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

/// Decide what happens to one tool call.
pub fn decide(situation: &Situation) -> Decision {
  use Decision::{Allow, Ask};
  if !situation.build {
    return match situation.access {
      Access::Read => Allow,
      _ => Decision::Deny(Denial::PlanReadOnly),
    };
  }
  if situation.permission == Permission::Full {
    return Allow;
  }
  let read_only = situation.permission == Permission::ReadOnly;
  match situation.access {
    Access::Read if situation.external => Ask(ApprovalReason::Confirm),
    Access::Read => Allow,
    Access::Write if read_only => Ask(ApprovalReason::Confirm),
    Access::Write if situation.changed => Ask(ApprovalReason::OverwriteChanged),
    Access::Write if situation.external => Ask(ApprovalReason::Confirm),
    Access::Write => Allow,
    Access::Delete => Ask(ApprovalReason::Confirm),
    Access::Execute if read_only => Ask(ApprovalReason::Command(Access::Execute)),
    Access::Execute => Allow,
    Access::Network if read_only || !situation.automatic_network => {
      Ask(ApprovalReason::Command(Access::Network))
    }
    Access::Network => Allow,
    Access::Unrestricted => Ask(ApprovalReason::Command(Access::Unrestricted)),
  }
}

/// `Permission::Auto` allows `command` on the network without asking.
pub fn is_automatic_network(permission: Permission, command: Option<&str>) -> bool {
  permission == Permission::Auto && command == Some(AUTOMATIC_NETWORK_COMMAND)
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
  const ACCESSES: [Access; 6] = [
    Access::Read,
    Access::Write,
    Access::Delete,
    Access::Execute,
    Access::Network,
    Access::Unrestricted,
  ];

  /// The rule as it was written inline in the frontend loop, kept to check
  /// that the pure function decides every case the same way.
  fn inline_rule(situation: &Situation) -> Decision {
    let Situation {
      permission,
      build,
      access,
      external,
      changed,
      automatic_network,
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
      let automatic = automatic_network && permission == Permission::Auto;
      if unrestricted || (network && !automatic) || permission == Permission::ReadOnly {
        confirmation = Some(ApprovalReason::Command(access));
      }
    }
    if access == Access::Delete {
      confirmation = Some(ApprovalReason::Confirm);
    }
    if access == Access::Write && changed {
      confirmation = Some(ApprovalReason::OverwriteChanged);
    }
    if permission == Permission::ReadOnly && access == Access::Write {
      confirmation = Some(ApprovalReason::Confirm);
    }
    if permission == Permission::Full {
      confirmation = None;
    }
    confirmation.map_or(Decision::Allow, Decision::Ask)
  }

  #[test]
  fn every_combination_matches_the_former_inline_rule() {
    let mut cases = 0;
    for permission in PERMISSIONS {
      for build in [false, true] {
        for access in ACCESSES {
          for external in [false, true] {
            for changed in [false, true] {
              for automatic in [false, true] {
                let shell = matches!(
                  access,
                  Access::Execute | Access::Network | Access::Unrestricted
                );
                // Commands have no path, and only an Auto session can hold
                // the automatic command; skip the impossible combinations.
                if (shell && (external || changed))
                  || (access != Access::Write && changed)
                  || (automatic && (!shell || permission != Permission::Auto))
                {
                  continue;
                }
                let situation = Situation {
                  permission,
                  build,
                  access,
                  external,
                  changed,
                  automatic_network: automatic,
                };
                assert_eq!(decide(&situation), inline_rule(&situation), "{situation:?}");
                cases += 1;
              }
            }
          }
        }
      }
    }
    assert_eq!(cases, 94);
  }

  #[test]
  fn representative_decisions() {
    let situation = |permission, build, access| Situation {
      permission,
      build,
      access,
      external: false,
      changed: false,
      automatic_network: false,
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
    let automatic = Situation {
      automatic_network: true,
      ..situation(Permission::Auto, true, Access::Network)
    };
    assert_eq!(decide(&automatic), Decision::Allow);
    assert!(is_automatic_network(
      Permission::Auto,
      Some(AUTOMATIC_NETWORK_COMMAND)
    ));
    assert!(!is_automatic_network(
      Permission::Ask,
      Some(AUTOMATIC_NETWORK_COMMAND)
    ));
  }
}
