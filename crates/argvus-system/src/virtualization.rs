//! The one answer to "is this a virtual machine, and can it draw with its GPU?".
//!
//! The login greeter, the session launcher and the Control Center all ask here,
//! so they never disagree about the same machine.

use std::io::Read;
use std::path::Path;
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

/// Overrides the detected renderer: `auto`, `software` or `hardware`.
/// It is read before any user configuration exists, so `/etc/environment` is the
/// place that reaches both the greeter and the session.
pub const RENDERING_VARIABLE: &str = "ARGVUS_VM_RENDERING";

const DMI_DIRECTORY: &str = "/sys/class/dmi/id";
/// A virtual GPU answers in well under a second; a broken driver may never do it.
const PROBE_LIMIT: Duration = Duration::from_secs(5);
const PROBE_POLL: Duration = Duration::from_millis(10);

/// How the applications of a virtual machine draw.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Renderer {
  Hardware,
  Software,
}

impl Renderer {
  pub fn name(self) -> &'static str {
    match self {
      Self::Hardware => "hardware",
      Self::Software => "software",
    }
  }
}

/// Returns the hypervisor of this machine, such as `kvm` or `oracle`, or `None`
/// on physical hardware. Containers are not virtual machines.
pub fn hypervisor() -> Option<String> {
  let detected = Command::new("systemd-detect-virt")
    .arg("--vm")
    .stdin(Stdio::null())
    .stderr(Stdio::null())
    .output()
    .ok()
    // The tool exits with 1 on physical hardware and still prints `none`.
    .map(|output| String::from_utf8_lossy(&output.stdout).into_owned());
  hypervisor_from(detected.as_deref())
}

/// Same answer as [`hypervisor`], from what `systemd-detect-virt --vm` printed.
/// `None` means that the tool could not run, and the firmware names decide.
pub fn hypervisor_from(detector_output: Option<&str>) -> Option<String> {
  match detector_output {
    Some(output) => parse_detector(output),
    None => hypervisor_from_dmi(Path::new(DMI_DIRECTORY)),
  }
}

fn parse_detector(output: &str) -> Option<String> {
  let name = output.lines().next().unwrap_or_default().trim();
  (!name.is_empty() && name != "none").then(|| name.to_owned())
}

/// Reads the firmware names when systemd's detector is missing. Microsoft also
/// makes computers, so its vendor name alone does not mean Hyper-V.
fn hypervisor_from_dmi(directory: &Path) -> Option<String> {
  let read = |name: &str| {
    std::fs::read_to_string(directory.join(name))
      .unwrap_or_default()
      .trim()
      .to_ascii_lowercase()
  };
  let vendor = read("sys_vendor");
  let product = read("product_name");
  if vendor.contains("microsoft") {
    return product
      .contains("virtual machine")
      .then(|| "microsoft".to_owned());
  }
  [
    ("virtualbox", "oracle"),
    ("vmware", "vmware"),
    ("qemu", "qemu"),
    ("kvm", "kvm"),
    ("parallels", "parallels"),
    ("bhyve", "bhyve"),
    ("xen", "xen"),
  ]
  .into_iter()
  .find(|(mark, _)| vendor.contains(mark) || product.contains(mark))
  .map(|(_, name)| name.to_owned())
}

/// Chooses how the applications of a virtual machine draw. Without an override,
/// the answer comes from the GPU itself.
pub fn renderer() -> Renderer {
  choose_renderer(std::env::var(RENDERING_VARIABLE).ok().as_deref(), probe_gpu)
}

fn choose_renderer(setting: Option<&str>, probe: impl FnOnce() -> Option<String>) -> Renderer {
  match setting.map(str::trim) {
    Some("software") => Renderer::Software,
    Some("hardware") => Renderer::Hardware,
    // No answer means no usable GPU: software always shows a picture.
    _ => match probe() {
      Some(report) if has_gpu_renderer(&report) => Renderer::Hardware,
      _ => Renderer::Software,
    },
  }
}

/// Whether `name` is one of Mesa's CPU renderers.
pub fn is_software_renderer(name: &str) -> bool {
  let name = name.to_ascii_lowercase();
  ["llvmpipe", "softpipe", "swrast", "software rasterizer"]
    .iter()
    .any(|renderer| name.contains(renderer))
}

fn has_gpu_renderer(report: &str) -> bool {
  let mut renderers = report
    .lines()
    .filter_map(|line| line.split_once("renderer:"))
    .map(|(_, name)| name.trim())
    .filter(|name| !name.is_empty())
    .peekable();
  renderers.peek().is_some() && renderers.all(|name| !is_software_renderer(name))
}

/// Asks Mesa for the renderer of the display device, without a compositor.
fn probe_gpu() -> Option<String> {
  let mut child = Command::new("eglinfo")
    .args(["-B", "-p", "gbm"])
    .env("LC_ALL", "C.UTF-8")
    .env_remove("LIBGL_ALWAYS_SOFTWARE")
    .stdin(Stdio::null())
    .stdout(Stdio::piped())
    .stderr(Stdio::null())
    .spawn()
    .ok()?;
  let mut stdout = child.stdout.take()?;
  let reader = thread::spawn(move || {
    let mut report = String::new();
    stdout.read_to_string(&mut report).map(|_| report).ok()
  });
  let deadline = Instant::now() + PROBE_LIMIT;
  while matches!(child.try_wait(), Ok(None)) {
    if Instant::now() >= deadline {
      let _ = child.kill();
      let _ = child.wait();
      return None;
    }
    thread::sleep(PROBE_POLL);
  }
  reader.join().ok().flatten()
}

/// The session variables of this machine as `NAME=value` lines. The names are
/// fixed and the values never contain spaces, so a shell can read them line by line.
pub fn session_environment() -> String {
  match hypervisor() {
    Some(name) => environment_lines(Some((&name, renderer()))),
    None => environment_lines(None),
  }
}

fn environment_lines(machine: Option<(&str, Renderer)>) -> String {
  let Some((hypervisor, renderer)) = machine else {
    return "ARGVUS_VIRTUALIZATION=none\n".to_owned();
  };
  // Virtual GPUs advertise buffer modifiers that their scanout then refuses.
  let mut lines = format!(
    "ARGVUS_VIRTUALIZATION={hypervisor}\nARGVUS_VM_RENDERER={}\nAQ_NO_MODIFIERS=1\n",
    renderer.name()
  );
  if renderer == Renderer::Software {
    lines.push_str("LIBGL_ALWAYS_SOFTWARE=1\nARGVUS_LOW_POWER=1\n");
  }
  lines
}

#[cfg(test)]
mod tests {
  use super::*;

  fn dmi(vendor: &str, product: &str) -> Option<String> {
    let directory = tempfile::tempdir().unwrap();
    std::fs::write(directory.path().join("sys_vendor"), vendor).unwrap();
    std::fs::write(directory.path().join("product_name"), product).unwrap();
    hypervisor_from_dmi(directory.path())
  }

  #[test]
  fn detector_answer_none_is_physical_hardware() {
    assert_eq!(parse_detector("none\n"), None);
    assert_eq!(parse_detector(""), None);
    assert_eq!(parse_detector("kvm\n").as_deref(), Some("kvm"));
    assert_eq!(parse_detector("parallels\n").as_deref(), Some("parallels"));
  }

  #[test]
  fn dmi_tells_a_microsoft_computer_from_hyper_v() {
    assert_eq!(dmi("Microsoft Corporation\n", "Surface Laptop 5\n"), None);
    assert_eq!(
      dmi("Microsoft Corporation\n", "Virtual Machine\n").as_deref(),
      Some("microsoft")
    );
  }

  #[test]
  fn dmi_names_the_known_hypervisors() {
    assert_eq!(dmi("innotek GmbH", "VirtualBox").as_deref(), Some("oracle"));
    assert_eq!(dmi("VMware, Inc.", "VMware7,1").as_deref(), Some("vmware"));
    assert_eq!(
      dmi("QEMU", "Standard PC (Q35 + ICH9, 2009)").as_deref(),
      Some("qemu")
    );
    assert_eq!(dmi("LENOVO", "20XW"), None);
    assert_eq!(hypervisor_from_dmi(Path::new("/nonexistent")), None);
  }

  #[test]
  fn the_gpu_report_decides_the_renderer() {
    let virgl = "OpenGL core profile renderer: virgl (Mesa Intel)\n\
                 OpenGL ES profile renderer: virgl (Mesa Intel)\n";
    let llvmpipe = "OpenGL core profile renderer: llvmpipe (LLVM 23.1.7, 256 bits)\n";
    let choose = |report: Option<&str>| choose_renderer(None, || report.map(str::to_owned));
    assert_eq!(choose(Some(virgl)), Renderer::Hardware);
    assert_eq!(choose(Some(llvmpipe)), Renderer::Software);
    assert_eq!(choose(Some("eglInitialize failed\n")), Renderer::Software);
    assert_eq!(choose(None), Renderer::Software);
  }

  #[test]
  fn the_setting_wins_without_asking_the_gpu() {
    let unused = || -> Option<String> { panic!("the GPU must not be asked") };
    assert_eq!(
      choose_renderer(Some("hardware"), unused),
      Renderer::Hardware
    );
    assert_eq!(
      choose_renderer(Some("software"), unused),
      Renderer::Software
    );
    assert_eq!(
      choose_renderer(Some("unknown"), || None),
      Renderer::Software
    );
  }

  #[test]
  fn only_software_machines_get_the_software_variables() {
    assert_eq!(environment_lines(None), "ARGVUS_VIRTUALIZATION=none\n");
    let hardware = environment_lines(Some(("kvm", Renderer::Hardware)));
    assert!(hardware.contains("AQ_NO_MODIFIERS=1\n"));
    assert!(!hardware.contains("LIBGL_ALWAYS_SOFTWARE"));
    assert!(!hardware.contains("ARGVUS_LOW_POWER"));
    let software = environment_lines(Some(("oracle", Renderer::Software)));
    assert!(software.contains("LIBGL_ALWAYS_SOFTWARE=1\n"));
    assert!(software.contains("ARGVUS_LOW_POWER=1\n"));
  }
}
