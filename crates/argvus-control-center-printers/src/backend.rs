//! What a normal user asks CUPS: the printers, the queue, the search and the
//! actions that need no password.
use crate::model::{
  Connection, FoundPrinter, Overview, PrintJob, Printer, PrinterState, Service, host, is_queue_name,
};
use argvus_control_center_core::{
  process::{ProcessOutput, ProcessRequest, ProcessRunner},
  sanitize::terminal_text,
};
use std::{
  fs,
  path::{Path, PathBuf},
  time::Duration,
};

const USB_DEVICES: &str = "/sys/bus/usb/devices";
/// USB interface class of printers.
const USB_PRINTER_CLASS: &str = "07";
/// Test pages installed by cups-filters and CUPS, best first.
const TEST_PAGES: [&str; 2] = [
  "/usr/share/cups/data/default-testpage.pdf",
  "/usr/share/cups/data/testprint",
];
/// The network search listens for a few seconds before it answers.
const SEARCH_TIMEOUT: Duration = Duration::from_secs(30);

pub struct PrintersBackend<R> {
  runner: R,
}

impl<R: ProcessRunner> PrintersBackend<R> {
  pub fn new(runner: R) -> Self {
    Self { runner }
  }

  /// The printers and the queue. `is_installed` tells whether the CUPS commands
  /// exist.
  pub fn overview(&self, is_installed: bool) -> Result<Overview, String> {
    if !is_installed {
      return Ok(Overview {
        service: Service::Missing,
        ..Overview::default()
      });
    }
    // Without printers, lpstat fails but still says whether CUPS is running.
    let output = self.run(cups("lpstat").arg("-r").arg("-d").arg("-v").arg("-p"))?;
    let mut overview = parse_overview(&String::from_utf8_lossy(&output.stdout));
    if overview.service == Service::Running && !overview.printers.is_empty() {
      let output = self.run(cups("lpstat").arg("-o"))?;
      overview.jobs = parse_jobs(&String::from_utf8_lossy(&output.stdout));
    }
    Ok(overview)
  }

  /// Printers in the network and in the USB ports that are not set up yet.
  pub fn search(&self, installed: &[Printer]) -> Result<Vec<FoundPrinter>, String> {
    let request = cups("lpstat").arg("-l").arg("-e").timeout(SEARCH_TIMEOUT);
    let output = self.run(request)?;
    let network = parse_network(&String::from_utf8_lossy(&output.stdout));
    let usb = usb_printers(Path::new(USB_DEVICES));
    Ok(merge(network, usb, installed))
  }

  /// Sends a test page.
  pub fn print_test_page(&self, printer: &str) -> Result<(), String> {
    let printer = checked(printer)?;
    let request = cups("lp").arg("-d").arg(printer).arg("-t").arg("ARGVUS");
    let page = TEST_PAGES.iter().find(|page| Path::new(page).exists());
    let request = match page {
      Some(page) => request.arg(*page),
      None => request.stdin("ARGVUS\n"),
    };
    self.succeed(request)
  }

  /// Makes `printer` the default of this user, which needs no password.
  pub fn set_default(&self, printer: &str) -> Result<(), String> {
    self.succeed(cups("lpoptions").arg("-d").arg(checked(printer)?))
  }

  pub fn cancel_job(&self, id: &str) -> Result<(), String> {
    self.succeed(cups("cancel").arg(checked(id)?))
  }

  fn run(&self, request: ProcessRequest) -> Result<ProcessOutput, String> {
    let output = self
      .runner
      .run(&request)
      .map_err(|error| error.to_string())?;
    if output.timed_out {
      return Err(format!("{} timed out", request.program));
    }
    Ok(output)
  }

  fn succeed(&self, request: ProcessRequest) -> Result<(), String> {
    let output = self.run(request)?;
    if output.status == Some(0) {
      Ok(())
    } else {
      Err(failure(&output))
    }
  }
}

/// A CUPS command that answers in English, so its output can be parsed.
pub(crate) fn cups(program: &str) -> ProcessRequest {
  ProcessRequest::new(program).env("LC_ALL", "C")
}

/// The error text of a command, without the control characters it may carry.
pub(crate) fn failure(output: &ProcessOutput) -> String {
  let text = terminal_text(String::from_utf8_lossy(&output.stderr).trim());
  if text.is_empty() {
    "CUPS refused the operation".into()
  } else {
    text
  }
}

fn checked(name: &str) -> Result<&str, String> {
  is_queue_name(name)
    .then_some(name)
    .ok_or_else(|| format!("invalid printer name: {name}"))
}

/// Reads `lpstat -r -d -v -p`.
fn parse_overview(text: &str) -> Overview {
  let mut overview = Overview::default();
  let mut default = None;
  let mut addresses = Vec::new();
  for line in text.lines() {
    if line == "scheduler is running" {
      overview.service = Service::Running;
    } else if let Some(name) = line.strip_prefix("system default destination: ") {
      default = Some(name.to_owned());
    } else if let Some((name, address)) = line
      .strip_prefix("device for ")
      .and_then(|rest| rest.split_once(": "))
    {
      addresses.push((name.to_owned(), terminal_text(address)));
    } else if let Some(printer) = line.strip_prefix("printer ").and_then(parse_printer) {
      overview.printers.push(printer);
    } else if let Some(message) = line.strip_prefix('\t')
      && let Some(printer) = overview.printers.last_mut()
      && printer.message.is_none()
      && !message.trim().is_empty()
    {
      printer.message = Some(terminal_text(message.trim()));
    }
  }
  for printer in &mut overview.printers {
    printer.is_default = default.as_ref() == Some(&printer.name);
    if let Some((_, address)) = addresses.iter().find(|(name, _)| *name == printer.name) {
      printer.address.clone_from(address);
    }
  }
  overview
}

/// Reads the rest of a line such as `Office is idle.  enabled since …`.
fn parse_printer(rest: &str) -> Option<Printer> {
  let (name, state) = rest.split_once(' ')?;
  let state = if state.starts_with("disabled") {
    PrinterState::Paused
  } else if state.starts_with("now printing") {
    PrinterState::Printing
  } else {
    PrinterState::Ready
  };
  Some(Printer {
    name: name.to_owned(),
    state,
    message: None,
    address: String::new(),
    is_default: false,
  })
}

/// Reads `lpstat -o`: identifier, user, size and date of each job.
fn parse_jobs(text: &str) -> Vec<PrintJob> {
  text
    .lines()
    .filter_map(|line| {
      let mut fields = line.split_whitespace();
      let id = fields.next().filter(|id| is_queue_name(id))?;
      let user = terminal_text(fields.next()?);
      let bytes = fields.next()?.parse().ok()?;
      let time = fields.find(|field| field.contains(':')).unwrap_or_default();
      Some(PrintJob {
        id: id.to_owned(),
        user,
        bytes,
        time: time.chars().take(5).collect(),
      })
    })
    .collect()
}

/// Reads `lpstat -l -e`: name, kind, queue address and device address.
/// `permanent` printers are the ones that are already set up.
fn parse_network(text: &str) -> Vec<FoundPrinter> {
  text
    .lines()
    .filter_map(|line| {
      let mut fields = line.split_whitespace();
      let name = fields.next()?;
      let kind = fields.next()?;
      let address = fields.next_back()?;
      if kind == "permanent" || !crate::model::is_network_address(address) {
        return None;
      }
      Some(FoundPrinter {
        label: terminal_text(&name.replace('_', " ")),
        connection: Connection::Network {
          address: address.to_owned(),
        },
      })
    })
    .collect()
}

/// USB printers, read from the kernel: it needs no password and wakes no device.
fn usb_printers(devices: &Path) -> Vec<FoundPrinter> {
  let mut found: Vec<(PathBuf, FoundPrinter)> = Vec::new();
  let Ok(entries) = fs::read_dir(devices) else {
    return Vec::new();
  };
  for entry in entries.flatten() {
    let name = entry.file_name().to_string_lossy().into_owned();
    // `1-4:1.0` is an interface of the device `1-4`.
    let Some((device, _)) = name.split_once(':') else {
      continue;
    };
    if attribute(&entry.path(), "bInterfaceClass") != USB_PRINTER_CLASS {
      continue;
    }
    let device = devices.join(device);
    if found.iter().any(|(path, _)| *path == device) {
      continue;
    }
    let vendor = attribute(&device, "idVendor");
    let product = attribute(&device, "idProduct");
    let label = [
      attribute(&device, "manufacturer"),
      attribute(&device, "product"),
    ]
    .join(" ");
    let label = match label.trim() {
      "" => format!("USB {vendor}:{product}"),
      label => label.to_owned(),
    };
    let printer = FoundPrinter {
      label,
      connection: Connection::Usb {
        serial: attribute(&device, "serial"),
      },
    };
    found.push((device, printer));
  }
  found.sort_by(|left, right| left.0.cmp(&right.0));
  found.into_iter().map(|(_, printer)| printer).collect()
}

fn attribute(directory: &Path, name: &str) -> String {
  let text = fs::read(directory.join(name)).unwrap_or_default();
  terminal_text(String::from_utf8_lossy(&text).trim())
}

/// Joins both searches without the printers that are already set up. A USB
/// printer that `ipp-usb` also offers as a network printer is listed once, in
/// its network form, which needs no driver.
fn merge(
  network: Vec<FoundPrinter>,
  usb: Vec<FoundPrinter>,
  installed: &[Printer],
) -> Vec<FoundPrinter> {
  let is_new = |found: &FoundPrinter| match &found.connection {
    Connection::Network { address } => installed.iter().all(|printer| printer.address != *address),
    Connection::Usb { serial } => installed.iter().all(|printer| {
      let Some(address) = printer.address.strip_prefix("usb://") else {
        return true;
      };
      match address.split_once("serial=") {
        Some((_, known)) if !serial.is_empty() => !known.starts_with(serial.as_str()),
        _ => {
          let model = address.split('?').next().unwrap_or_default();
          let model = plain(&model.replace("%20", ""));
          !plain(&found.label).contains(&model)
        }
      }
    }),
  };
  let mut printers: Vec<FoundPrinter> = Vec::new();
  for found in network.into_iter().chain(usb).filter(is_new) {
    let is_listed = printers.iter().any(|listed| {
      match (&listed.connection, &found.connection) {
        // One printer may answer in both IPP and IPPS.
        (Connection::Network { address: listed }, Connection::Network { address: new }) => {
          host(listed) == host(new)
        }
        (Connection::Network { .. }, Connection::Usb { .. }) => {
          let model = plain(&found.label);
          !model.is_empty() && plain(&listed.label).contains(&model)
        }
        _ => false,
      }
    });
    if !is_listed {
      printers.push(found);
    }
  }
  printers
}

/// Lowercase letters and digits only, to compare names written differently.
pub(crate) fn plain(text: &str) -> String {
  text
    .chars()
    .filter(char::is_ascii_alphanumeric)
    .map(|letter| letter.to_ascii_lowercase())
    .collect()
}

#[cfg(test)]
pub(crate) mod tests {
  use super::*;
  use argvus_control_center_core::process::ProcessError;
  use std::sync::Mutex;

  /// Answers each command with the first rule whose text is in it, and records
  /// the commands.
  #[derive(Default)]
  pub(crate) struct FakeRunner {
    pub(crate) rules: Vec<(&'static str, i32, String)>,
    pub(crate) commands: Mutex<Vec<String>>,
  }

  impl ProcessRunner for FakeRunner {
    fn run(&self, request: &ProcessRequest) -> Result<ProcessOutput, ProcessError> {
      let command = format!("{} {}", request.program, request.args.join(" "));
      let rule = self.rules.iter().find(|(text, ..)| command.contains(text));
      let (status, text) = rule.map_or((0, ""), |(_, status, text)| (*status, text));
      self.commands.lock().unwrap().push(command);
      let (stdout, stderr) = if status == 0 { (text, "") } else { ("", text) };
      Ok(ProcessOutput {
        stdout: stdout.as_bytes().to_vec(),
        stderr: stderr.as_bytes().to_vec(),
        status: Some(status),
        timed_out: false,
        cancelled: false,
      })
    }
  }

  /// Output of CUPS 2.4.21.
  const OVERVIEW: &str = "scheduler is running
system default destination: Argvus_Test
device for Argvus_Test: ipp://localhost:8632/ipp/print
device for Null_Printer: ///dev/null
printer Argvus_Test now printing Argvus_Test-4.  enabled since Sat Dec 26 17:45:20 2026
\tPrinting.
printer Null_Printer disabled since Sat Dec 26 17:44:13 2026 -
\tPaused
printer Idle is idle.  enabled since Sat Dec 26 17:44:13 2026
";
  const JOBS: &str = "Null_Printer-1          boss             40960   Sat Dec 26 17:44:13 2026
Argvus_Test-2           ana              1024   Sat Dec 26 09:05:13 2026
not a job
";

  fn found(label: &str, address: &str) -> FoundPrinter {
    FoundPrinter {
      label: label.into(),
      connection: Connection::Network {
        address: address.into(),
      },
    }
  }

  fn usb(label: &str, serial: &str) -> FoundPrinter {
    FoundPrinter {
      label: label.into(),
      connection: Connection::Usb {
        serial: serial.into(),
      },
    }
  }

  #[test]
  fn overview_reads_states_default_addresses_and_jobs() {
    let backend = PrintersBackend::new(FakeRunner {
      rules: vec![("-o", 0, JOBS.into()), ("-r", 0, OVERVIEW.into())],
      ..FakeRunner::default()
    });
    let overview = backend.overview(true).unwrap();
    assert_eq!(overview.service, Service::Running);
    let states: Vec<_> = overview
      .printers
      .iter()
      .map(|printer| (printer.name.as_str(), printer.state, printer.is_default))
      .collect();
    assert_eq!(
      states,
      [
        ("Argvus_Test", PrinterState::Printing, true),
        ("Null_Printer", PrinterState::Paused, false),
        ("Idle", PrinterState::Ready, false),
      ]
    );
    assert_eq!(
      overview.printers[0].address,
      "ipp://localhost:8632/ipp/print"
    );
    assert_eq!(overview.printers[1].message.as_deref(), Some("Paused"));
    assert_eq!(overview.printers[2].message, None);
    assert_eq!(overview.jobs.len(), 2);
    assert_eq!(overview.jobs[1].time, "09:05");
    assert_eq!(overview.jobs[1].bytes, 1024);
  }

  #[test]
  fn a_missing_or_stopped_service_is_told_apart() {
    let backend = PrintersBackend::new(FakeRunner {
      rules: vec![("lpstat", 0, "scheduler is not running\n".into())],
      ..FakeRunner::default()
    });
    assert_eq!(backend.overview(false).unwrap().service, Service::Missing);
    assert!(backend.runner.commands.lock().unwrap().is_empty());
    assert_eq!(backend.overview(true).unwrap().service, Service::Stopped);
  }

  #[test]
  fn network_search_lists_only_printers_that_are_not_set_up() {
    let text = "Office permanent ipp://localhost/printers/Office ipp://10.0.0.2/ipp/print
HP_LaserJet_M110w network none ipps://HP%20LaserJet._ipps._tcp.local/
Local temporary ipp://localhost/printers/Local ipp://10.0.0.3/ipp/print
Bad network none file:///dev/null
";
    let labels: Vec<_> = parse_network(text)
      .into_iter()
      .map(|printer| printer.label)
      .collect();
    assert_eq!(labels, ["HP LaserJet M110w", "Local"]);
  }

  #[test]
  fn usb_printers_are_read_once_per_device() {
    let root = tempfile::tempdir().unwrap();
    let write = |path: &str, text: &str| {
      let path = root.path().join(path);
      fs::create_dir_all(path.parent().unwrap()).unwrap();
      fs::write(path, text).unwrap();
    };
    for interface in ["1-4:1.0", "1-4:1.1"] {
      write(&format!("{interface}/bInterfaceClass"), "07\n");
    }
    write("1-2:1.0/bInterfaceClass", "03\n");
    write("1-4/manufacturer", "HP\n");
    write("1-4/product", "LaserJet 1020\n");
    write("1-4/serial", "JL123\n");
    write("1-4/idVendor", "03f0\n");
    write("1-4/idProduct", "0c17\n");
    write("2-1:1.0/bInterfaceClass", "07\n");
    write("2-1/idVendor", "04b8\n");
    write("2-1/idProduct", "0005\n");
    let printers = usb_printers(root.path());
    assert_eq!(printers.len(), 2);
    assert_eq!(printers[0].label, "HP LaserJet 1020");
    assert_eq!(printers[1].label, "USB 04b8:0005");
    assert!(usb_printers(&root.path().join("missing")).is_empty());
  }

  #[test]
  fn one_printer_is_listed_once() {
    let network = vec![
      found("HP LaserJet M110w", "ipps://hp.local/ipp/print"),
      found("HP LaserJet M110w", "ipp://hp.local:631/ipp/print"),
    ];
    let usb_list = vec![usb("HP LaserJet M110w", "A1"), usb("Epson L355", "B2")];
    let merged = merge(network, usb_list, &[]);
    let labels: Vec<_> = merged.iter().map(|item| item.label.as_str()).collect();
    assert_eq!(labels, ["HP LaserJet M110w", "Epson L355"]);

    let installed = Printer {
      name: "Epson".into(),
      state: PrinterState::Ready,
      message: None,
      address: "usb://EPSON/L355%20Series?serial=B2".into(),
      is_default: false,
    };
    let second = usb("Epson L355", "C3");
    let connected = vec![usb("Epson L355", "B2"), second.clone()];
    assert_eq!(merge(Vec::new(), connected, &[installed]), [second]);
  }

  #[test]
  fn actions_reject_names_that_could_be_options() {
    let backend = PrintersBackend::new(FakeRunner::default());
    assert!(backend.set_default("-x").is_err());
    assert!(backend.cancel_job("-a").is_err());
    assert!(backend.print_test_page("a b").is_err());
    assert!(backend.runner.commands.lock().unwrap().is_empty());
    backend.cancel_job("Office-3").unwrap();
    assert_eq!(
      *backend.runner.commands.lock().unwrap(),
      ["cancel Office-3"]
    );
  }
}
