//! The operations that need root, run as `system-settings printer <action>`.
//!
//! Each argument is validated here again: this side does not trust the page.
use crate::{
  backend::{cups, failure, plain},
  model::{is_network_address, is_queue_name},
};
use argvus_control_center_core::process::{ProcessOutput, ProcessRequest, ProcessRunner};
use std::time::Duration;

/// Domain of these operations in the `system-settings` command.
pub const DOMAIN: &str = "printer";

// Errors the page translates; any other text comes from CUPS and is shown as is.
pub const NO_DRIVER: &str = "printer-no-driver";
pub const NOT_CONNECTED: &str = "printer-not-connected";
pub const NO_ANSWER: &str = "printer-no-answer";

/// The driver of printers that describe themselves over the network.
const DRIVERLESS: &str = "everywhere";
/// CUPS asks the printer for its features while it is added.
const ADD_TIMEOUT: Duration = Duration::from_secs(90);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Operation {
  /// Starts CUPS now and with the system.
  Start,
  AddNetwork {
    queue: String,
    address: String,
  },
  AddUsb {
    queue: String,
    model: String,
    serial: String,
  },
  Remove {
    queue: String,
  },
  Resume {
    queue: String,
  },
}

impl Operation {
  /// Reads and validates an action and its arguments.
  pub fn parse(action: &str, arguments: &[String]) -> Result<Self, String> {
    let queue = |name: &String| {
      is_queue_name(name)
        .then(|| name.clone())
        .ok_or_else(|| "invalid printer name".to_owned())
    };
    match (action, arguments) {
      ("start", []) => Ok(Self::Start),
      ("add", [name, address]) if is_network_address(address) => Ok(Self::AddNetwork {
        queue: queue(name)?,
        address: address.clone(),
      }),
      ("add-usb", [name, model, serial]) => Ok(Self::AddUsb {
        queue: queue(name)?,
        model: model.clone(),
        serial: serial.clone(),
      }),
      ("remove", [name]) => Ok(Self::Remove {
        queue: queue(name)?,
      }),
      ("resume", [name]) => Ok(Self::Resume {
        queue: queue(name)?,
      }),
      _ => Err("unsupported printer operation".into()),
    }
  }

  /// The action and the arguments that [`Self::parse`] reads back.
  pub fn arguments(&self) -> (&'static str, Vec<String>) {
    match self.clone() {
      Self::Start => ("start", Vec::new()),
      Self::AddNetwork { queue, address } => ("add", vec![queue, address]),
      Self::AddUsb {
        queue,
        model,
        serial,
      } => ("add-usb", vec![queue, model, serial]),
      Self::Remove { queue } => ("remove", vec![queue]),
      Self::Resume { queue } => ("resume", vec![queue]),
    }
  }

  pub fn run(&self, runner: &impl ProcessRunner) -> Result<(), String> {
    match self {
      Self::Start => start(runner),
      Self::AddNetwork { queue, address } => {
        start(runner)?;
        add(runner, queue, address, DRIVERLESS)
      }
      Self::AddUsb {
        queue,
        model,
        serial,
      } => {
        start(runner)?;
        let device = usb_device(runner, model, serial)?;
        let driver = usb_driver(runner, &device)?;
        add(runner, queue, &device.address, &driver)
      }
      Self::Remove { queue } => succeed(runner, cups("lpadmin").arg("-x").arg(queue)),
      Self::Resume { queue } => {
        succeed(runner, cups("cupsenable").arg(queue))?;
        succeed(runner, cups("cupsaccept").arg(queue))
      }
    }
  }
}

fn start(runner: &impl ProcessRunner) -> Result<(), String> {
  // systemd refuses to open the socket of a service that is already running.
  let request = ProcessRequest::new("systemctl")
    .arg("is-active")
    .arg("--quiet")
    .arg("cups.service");
  if run(runner, request)?.status == Some(0) {
    return Ok(());
  }
  let request = ProcessRequest::new("systemctl")
    .arg("enable")
    .arg("--now")
    .arg("cups.socket");
  succeed(runner, request)
}

/// Creates the queue, or leaves nothing behind: when the printer does not
/// answer, `lpadmin` fails but keeps a queue that can never print.
fn add(
  runner: &impl ProcessRunner,
  queue: &str,
  address: &str,
  driver: &str,
) -> Result<(), String> {
  // The test below must not take someone else's queue for a leftover.
  if run(runner, cups("lpstat").arg("-v").arg(queue))?.status == Some(0) {
    return Err(format!("{queue} already exists"));
  }
  // `-E` after `-p` enables the queue; before it, it would ask for encryption.
  let request = cups("lpadmin")
    .arg("-p")
    .arg(queue)
    .arg("-E")
    .arg("-v")
    .arg(address)
    .arg("-m")
    .arg(driver)
    .timeout(ADD_TIMEOUT);
  succeed(runner, request).map_err(|error| {
    let _ = run(runner, cups("lpadmin").arg("-x").arg(queue));
    if driver == DRIVERLESS {
      format!("{NO_ANSWER}: {error}")
    } else {
      error
    }
  })
}

#[derive(Debug, Default, PartialEq, Eq)]
struct UsbDevice {
  address: String,
  model: String,
  device_id: String,
}

/// The CUPS address of the USB printer the page found.
fn usb_device(runner: &impl ProcessRunner, model: &str, serial: &str) -> Result<UsbDevice, String> {
  let request = cups("lpinfo")
    .arg("--include-schemes")
    .arg("usb")
    .arg("-l")
    .arg("-v");
  let output = run(runner, request)?;
  let mut devices = parse_devices(&String::from_utf8_lossy(&output.stdout));
  let position = devices
    .iter()
    .position(|device| !serial.is_empty() && device.address.ends_with(&format!("serial={serial}")))
    .or_else(|| {
      let model = plain(model);
      devices.iter().position(|device| {
        let candidate = plain(&device.model);
        !candidate.is_empty() && (candidate.contains(&model) || model.contains(&candidate))
      })
    })
    // The only USB printer connected can only be the one that was chosen.
    .or_else(|| (devices.len() == 1).then_some(0))
    .ok_or(NOT_CONNECTED)?;
  Ok(devices.swap_remove(position))
}

/// Reads `lpinfo -l -v`: one block of `name = value` lines per device. A scheme
/// alone, without `://`, is a kind of connection and not a device.
fn parse_devices(text: &str) -> Vec<UsbDevice> {
  let mut devices: Vec<UsbDevice> = Vec::new();
  for line in text.lines() {
    let line = line.trim();
    if let Some(address) = line.strip_prefix("Device: uri = ") {
      devices.push(UsbDevice {
        address: address.into(),
        ..UsbDevice::default()
      });
    } else if let Some(device) = devices.last_mut()
      && let Some((name, value)) = line.split_once(" = ")
    {
      match name {
        "make-and-model" => device.model = value.into(),
        "device-id" => device.device_id = value.into(),
        _ => {}
      }
    }
  }
  devices.retain(|device| device.address.starts_with("usb://"));
  devices
}

/// The driver CUPS recommends for the device, best first.
fn usb_driver(runner: &impl ProcessRunner, device: &UsbDevice) -> Result<String, String> {
  let filters = [
    ("--device-id", &device.device_id),
    ("--make-and-model", &device.model),
  ];
  for (option, value) in filters {
    if value.is_empty() {
      continue;
    }
    let output = run(
      runner,
      cups("lpinfo").arg(option).arg(value.as_str()).arg("-m"),
    )?;
    let text = String::from_utf8_lossy(&output.stdout);
    let driver = text
      .lines()
      .filter_map(|line| line.split_whitespace().next())
      // Driverless entries only work over the network.
      .find(|driver| !matches!(*driver, DRIVERLESS | "raw") && !driver.starts_with("driverless:"));
    if let Some(driver) = driver {
      return Ok(driver.to_owned());
    }
  }
  Err(NO_DRIVER.into())
}

fn run(runner: &impl ProcessRunner, request: ProcessRequest) -> Result<ProcessOutput, String> {
  let output = runner.run(&request).map_err(|error| error.to_string())?;
  if output.timed_out {
    return Err(format!("{} timed out", request.program));
  }
  Ok(output)
}

fn succeed(runner: &impl ProcessRunner, request: ProcessRequest) -> Result<(), String> {
  let output = run(runner, request)?;
  if output.status == Some(0) {
    Ok(())
  } else {
    Err(failure(&output))
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::backend::tests::FakeRunner;

  const DEVICES: &str = "Device: uri = usb
        class = direct
        make-and-model = Unknown
        device-id =
Device: uri = usb://HP/LaserJet%201020?serial=JL123
        class = direct
        info = HP LaserJet 1020
        make-and-model = HP LaserJet 1020
        device-id = MFG:HP;MDL:LaserJet 1020;
Device: uri = usb://EPSON/L355%20Series?serial=B2
        class = direct
        make-and-model = EPSON L355 Series
        device-id = MFG:EPSON;MDL:L355 Series;
";

  fn strings(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| (*value).to_owned()).collect()
  }

  fn commands(runner: &FakeRunner) -> Vec<String> {
    runner.commands.lock().unwrap().clone()
  }

  #[test]
  fn arguments_are_validated_and_read_back() {
    let operations = [
      Operation::Start,
      Operation::AddNetwork {
        queue: "Office".into(),
        address: "ipp://10.0.0.2/ipp/print".into(),
      },
      Operation::AddUsb {
        queue: "HP".into(),
        model: "HP LaserJet 1020".into(),
        serial: String::new(),
      },
      Operation::Remove {
        queue: "Office".into(),
      },
      Operation::Resume {
        queue: "Office".into(),
      },
    ];
    for operation in operations {
      let (action, arguments) = operation.arguments();
      assert_eq!(Operation::parse(action, &arguments), Ok(operation));
    }
    let rejected: [(&str, &[&str]); 6] = [
      ("add", &["Office", "file:///etc/shadow"]),
      ("add", &["-x", "ipp://10.0.0.2/ipp"]),
      ("remove", &["a b"]),
      ("remove", &[]),
      ("start", &["now"]),
      ("destroy", &["Office"]),
    ];
    for (action, arguments) in rejected {
      assert!(
        Operation::parse(action, &strings(arguments)).is_err(),
        "{action}"
      );
    }
  }

  #[test]
  fn a_printer_that_does_not_answer_leaves_no_queue() {
    let runner = FakeRunner {
      rules: vec![
        ("is-active", 3, String::new()),
        ("lpstat -v", 1, "Invalid destination".into()),
        ("lpadmin -p", 1, "Host is down".into()),
      ],
      ..FakeRunner::default()
    };
    let operation = Operation::AddNetwork {
      queue: "Office".into(),
      address: "ipp://10.0.0.2/ipp/print".into(),
    };
    let error = operation.run(&runner).unwrap_err();
    assert!(error.starts_with(NO_ANSWER) && error.contains("Host is down"));
    assert_eq!(
      commands(&runner),
      [
        "systemctl is-active --quiet cups.service",
        "systemctl enable --now cups.socket",
        "lpstat -v Office",
        "lpadmin -p Office -E -v ipp://10.0.0.2/ipp/print -m everywhere",
        "lpadmin -x Office",
      ]
    );
  }

  #[test]
  fn an_existing_queue_is_never_replaced_or_removed() {
    let runner = FakeRunner::default();
    let operation = Operation::AddNetwork {
      queue: "Office".into(),
      address: "ipp://10.0.0.2/ipp/print".into(),
    };
    assert!(operation.run(&runner).is_err());
    assert!(
      commands(&runner)
        .iter()
        .all(|command| !command.contains("lpadmin"))
    );
  }

  #[test]
  fn a_usb_printer_uses_its_own_address_and_driver() {
    let runner = FakeRunner {
      rules: vec![
        ("--include-schemes usb", 0, DEVICES.into()),
        (
          "--device-id MFG:EPSON",
          0,
          "driverless:usb Epson\ndrv:///epson.ppd Epson L355\n".into(),
        ),
        ("lpstat -v", 1, String::new()),
      ],
      ..FakeRunner::default()
    };
    let operation = Operation::AddUsb {
      queue: "Epson".into(),
      model: "EPSON L355".into(),
      serial: "B2".into(),
    };
    operation.run(&runner).unwrap();
    assert_eq!(
      commands(&runner).last().unwrap(),
      "lpadmin -p Epson -E -v usb://EPSON/L355%20Series?serial=B2 -m drv:///epson.ppd"
    );
  }

  #[test]
  fn missing_usb_devices_and_drivers_have_their_own_errors() {
    let add = Operation::AddUsb {
      queue: "HP".into(),
      model: "Brother DCP".into(),
      serial: String::new(),
    };
    let runner = FakeRunner {
      rules: vec![("--include-schemes usb", 0, DEVICES.into())],
      ..FakeRunner::default()
    };
    assert_eq!(add.run(&runner), Err(NOT_CONNECTED.into()));
    let hp = Operation::AddUsb {
      queue: "HP".into(),
      model: "Hewlett-Packard HP LaserJet 1020".into(),
      serial: String::new(),
    };
    assert_eq!(hp.run(&runner), Err(NO_DRIVER.into()));
  }
}
