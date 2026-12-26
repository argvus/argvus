//! Printers, print jobs and the rules for names and addresses.

/// The longest queue name CUPS accepts.
const MAX_QUEUE_NAME: usize = 127;
const MAX_ADDRESS: usize = 1024;

/// Whether CUPS can answer.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Service {
  /// The CUPS commands are not installed.
  Missing,
  #[default]
  Stopped,
  Running,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrinterState {
  Ready,
  Printing,
  /// Stopped by a person or by an error; it keeps the jobs until resumed.
  Paused,
}

/// A printer that is already set up on this computer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Printer {
  pub name: String,
  pub state: PrinterState,
  /// What CUPS says about the state, for example why it stopped.
  pub message: Option<String>,
  pub address: String,
  pub is_default: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrintJob {
  /// `<printer>-<number>`, as the CUPS commands expect it.
  pub id: String,
  pub user: String,
  pub bytes: u64,
  /// Hour and minute when the job was sent.
  pub time: String,
}

impl PrintJob {
  pub fn number(&self) -> &str {
    self.id.rsplit('-').next().unwrap_or_default()
  }

  pub fn belongs_to(&self, printer: &str) -> bool {
    self
      .id
      .rsplit_once('-')
      .is_some_and(|(name, _)| name == printer)
  }
}

/// Everything the page shows about the printers that are set up.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Overview {
  pub service: Service,
  pub printers: Vec<Printer>,
  pub jobs: Vec<PrintJob>,
}

/// How to reach a printer that was found but is not set up yet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Connection {
  Network {
    address: String,
  },
  /// Only root can ask the device for its CUPS address, so the page keeps what
  /// identifies the device: this and its name.
  Usb {
    serial: String,
  },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FoundPrinter {
  pub label: String,
  pub connection: Connection,
}

/// Whether `name` can name a print queue. Only plain characters are accepted,
/// so the name is safe in every command and in job identifiers.
pub fn is_queue_name(name: &str) -> bool {
  (1..=MAX_QUEUE_NAME).contains(&name.len())
    && name.starts_with(|first: char| first.is_ascii_alphanumeric())
    && name
      .chars()
      .all(|letter| letter.is_ascii_alphanumeric() || matches!(letter, '_' | '-' | '.'))
}

/// A queue name made from the name of a printer, different from the `taken` ones.
pub fn queue_name(label: &str, taken: &[Printer]) -> String {
  let mut name = String::new();
  for letter in label.chars() {
    if letter.is_ascii_alphanumeric() {
      name.push(letter);
    } else if !name.is_empty() && !name.ends_with('_') {
      name.push('_');
    }
  }
  name.truncate(MAX_QUEUE_NAME - 4);
  let name = name.trim_end_matches('_');
  let name = if name.is_empty() { "Printer" } else { name };
  let is_free = |candidate: &str| {
    taken
      .iter()
      .all(|printer| !printer.name.eq_ignore_ascii_case(candidate))
  };
  if is_free(name) {
    return name.to_owned();
  }
  (2..)
    .map(|number| format!("{name}_{number}"))
    .find(|candidate| is_free(candidate))
    .unwrap_or_else(|| name.to_owned())
}

/// Whether `address` is a network address this page may give to CUPS.
/// Only IPP is accepted: it is what driverless printing uses, and other schemes
/// could point CUPS at a local file or program.
pub fn is_network_address(address: &str) -> bool {
  let host = address
    .strip_prefix("ipp://")
    .or_else(|| address.strip_prefix("ipps://"));
  address.len() <= MAX_ADDRESS
    && address.chars().all(|letter| letter.is_ascii_graphic())
    && host.is_some_and(|rest| rest.starts_with(|first: char| !matches!(first, '/' | ':' | '-')))
}

/// The address for what a person typed: a complete IPP address, or only the
/// name or number of the printer in the network.
pub fn typed_address(text: &str) -> Option<String> {
  let text = text.trim();
  let address = if text.contains("://") {
    text.to_owned()
  } else if text.contains('/') {
    format!("ipp://{text}")
  } else {
    format!("ipp://{text}/ipp/print")
  };
  is_network_address(&address).then_some(address)
}

/// The host of a network address, to name a printer added by address.
pub fn host(address: &str) -> &str {
  let rest = address.split_once("://").map_or(address, |(_, rest)| rest);
  let end = rest.find('/').unwrap_or(rest.len());
  let host = &rest[..end];
  // `[2001:db8::1]:631` keeps its brackets; only a port is dropped.
  match host.rsplit_once(':') {
    Some((name, port)) if !port.contains(']') && !name.is_empty() => name,
    _ => host,
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  fn printer(name: &str) -> Printer {
    Printer {
      name: name.into(),
      state: PrinterState::Ready,
      message: None,
      address: String::new(),
      is_default: false,
    }
  }

  #[test]
  fn queue_names_are_plain_and_unique() {
    assert_eq!(
      queue_name("HP LaserJet (M110w) @ sala", &[]),
      "HP_LaserJet_M110w_sala"
    );
    assert_eq!(queue_name("プリンター", &[]), "Printer");
    assert_eq!(queue_name("-x", &[]), "x");
    let taken = [printer("epson"), printer("Epson_2")];
    assert_eq!(queue_name("Epson", &taken), "Epson_3");
    assert!(is_queue_name(&queue_name(&"a b".repeat(200), &[])));
    for name in ["", "-d", "a b", "a;b", "a/b", ".hidden", &"a".repeat(128)] {
      assert!(!is_queue_name(name), "{name}");
    }
  }

  #[test]
  fn a_typed_address_becomes_an_ipp_address() {
    let cases = [
      (" 192.168.0.20 ", "ipp://192.168.0.20/ipp/print"),
      ("printer.local:8631", "ipp://printer.local:8631/ipp/print"),
      ("printer.local/ipp/3", "ipp://printer.local/ipp/3"),
      ("ipps://printer/ipp/print", "ipps://printer/ipp/print"),
    ];
    for (typed, expected) in cases {
      assert_eq!(typed_address(typed).as_deref(), Some(expected));
    }
    for typed in [
      "",
      "a b",
      "file:///etc/passwd",
      "usb://HP/X",
      "ipp:///x",
      "-o",
    ] {
      assert_eq!(typed_address(typed), None, "{typed}");
    }
  }

  #[test]
  fn the_host_names_a_printer_added_by_address() {
    assert_eq!(host("ipp://192.168.0.20/ipp/print"), "192.168.0.20");
    assert_eq!(host("ipp://printer.local:631/ipp"), "printer.local");
    assert_eq!(host("ipp://[2001:db8::1]:631/ipp"), "[2001:db8::1]");
    assert_eq!(host("ipp://[2001:db8::1]/ipp"), "[2001:db8::1]");
  }

  #[test]
  fn jobs_belong_to_the_whole_printer_name() {
    let job = PrintJob {
      id: "Office-Color-12".into(),
      user: "ana".into(),
      bytes: 1,
      time: "10:00".into(),
    };
    assert_eq!(job.number(), "12");
    assert!(job.belongs_to("Office-Color"));
    assert!(!job.belongs_to("Office"));
  }
}
