//! Isolated integration with system tools and APIs of the Boot page.
use crate::model::*;
use argvus_control_center_core::{
  capabilities::Capabilities,
  process::{ProcessError, ProcessRequest, ProcessRunner},
  sanitize::terminal_text,
};
use std::{
  collections::BTreeMap,
  fs,
  path::{Path, PathBuf},
  time::Duration,
};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum BootError {
  #[error("boot information unavailable")]
  Unavailable,
  #[error("process failed: {0}")]
  Process(#[from] ProcessError),
  #[error("invalid boot configuration")]
  InvalidConfig,
  #[error("command failed: {0}")]
  Command(String),
}

pub struct BootBackend<R> {
  pub runner: R,
  pub capabilities: Capabilities,
}
impl<R: ProcessRunner> BootBackend<R> {
  pub fn new(runner: R, capabilities: Capabilities) -> Self {
    Self {
      runner,
      capabilities,
    }
  }
  pub fn collect(&self) -> BootSnapshot {
    let firmware = if self.capabilities.is_uefi {
      "UEFI"
    } else {
      "BIOS/Legacy"
    }
    .into();
    let (bootloader, bootloader_info) = detect_bootloader(&self.capabilities);
    let current_kernel = uname(&self.runner).unwrap_or_else(|| {
      argvus_control_center_core::i18n::label("control_center.not_available").into()
    });
    let kernels = detect_kernels(&current_kernel, &bootloader_info);
    let initramfs = read_initramfs(&self.capabilities);
    let plymouth = read_plymouth(&self.capabilities, &self.runner);
    BootSnapshot {
      firmware,
      bootloader,
      esp: detect_esp(),
      current_kernel,
      kernels,
      bootloader_info,
      initramfs,
      plymouth,
      secure_boot: detect_secure_boot(),
    }
  }
}

fn uname<R: ProcessRunner>(runner: &R) -> Option<String> {
  let o = runner
    .run(
      &ProcessRequest::new("uname")
        .arg("-r")
        .timeout(Duration::from_secs(2)),
    )
    .ok()?;
  (o.status == Some(0) && !o.timed_out)
    .then(|| {
      terminal_text(&String::from_utf8_lossy(&o.stdout))
        .trim()
        .to_owned()
    })
    .filter(|v| !v.is_empty())
}
fn detect_esp() -> Option<String> {
  ["/boot", "/efi", "/boot/efi"]
    .iter()
    .find(|p| Path::new(p).join("EFI").is_dir())
    .map(|p| (*p).into())
}
fn detect_bootloader(cap: &Capabilities) -> (BootloaderKind, BootloaderInfo) {
  let mut info = BootloaderInfo::default();
  let systemd = Path::new("/boot/loader/loader.conf").is_file()
    || Path::new("/efi/loader/loader.conf").is_file()
    || Path::new("/boot/EFI/Linux").is_dir();
  let grub = Path::new("/boot/grub/grub.cfg").is_file()
    || Path::new("/boot/grub2/grub.cfg").is_file()
    || Path::new("/etc/default/grub").is_file();
  if systemd && !grub {
    let root = if Path::new("/efi/loader/loader.conf").is_file() {
      PathBuf::from("/efi")
    } else {
      PathBuf::from("/boot")
    };
    info = parse_systemd_boot(&root);
    if root != Path::new("/boot") {
      // With a separate XBOOTLDR partition the entries can also be there.
      add_boot_entries(Path::new("/boot"), &mut info);
    }
    return (BootloaderKind::SystemdBoot, info);
  }
  if grub && !systemd {
    info = parse_grub_defaults(Path::new("/etc/default/grub")).unwrap_or_default();
    return (BootloaderKind::Grub, info);
  }
  if cap.has_systemd_boot && !grub && (Path::new("/boot/loader/entries").is_dir()) {
    return (
      BootloaderKind::SystemdBoot,
      parse_systemd_boot(Path::new("/boot")),
    );
  }
  (BootloaderKind::Unknown, info)
}
pub fn parse_systemd_boot(root: &Path) -> BootloaderInfo {
  let loader = root.join("loader/loader.conf");
  let mut info = BootloaderInfo::default();
  if let Ok(text) = fs::read_to_string(loader) {
    for line in text.lines().map(str::trim) {
      if line.starts_with('#') {
        continue;
      }
      let mut p = line.split_whitespace();
      match p.next() {
        Some("default") => info.default_entry = p.next().map(str::to_owned),
        Some("timeout") => info.timeout = p.next().and_then(|v| v.parse().ok()),
        _ => {}
      }
    }
  }
  add_boot_entries(root, &mut info);
  info
}

fn add_boot_entries(root: &Path, info: &mut BootloaderInfo) {
  let dir = root.join("loader/entries");
  if let Ok(entries) = fs::read_dir(dir) {
    for entry in entries
      .flatten()
      .filter(|e| e.path().extension().is_some_and(|v| v == "conf"))
    {
      if let Ok(text) = fs::read_to_string(entry.path()) {
        info.entries.push(parse_entry(
          entry.file_name().to_string_lossy().into_owned(),
          &text,
          info.default_entry.as_deref(),
        ));
      }
    }
  }
  info.entries.sort_by(|a, b| {
    (b.is_default as u8)
      .cmp(&(a.is_default as u8))
      .then_with(|| a.id.cmp(&b.id))
  });
}
fn parse_entry(id: String, text: &str, default: Option<&str>) -> BootEntry {
  let mut e = BootEntry {
    id: id.clone(),
    is_default: default.is_some_and(|v| v == id || v == id.trim_end_matches(".conf")),
    ..Default::default()
  };
  for line in text.lines().map(str::trim) {
    let mut p = line.splitn(2, char::is_whitespace);
    let key = p.next().unwrap_or("");
    let value = p.next().unwrap_or("").trim();
    match key {
      "title" => e.title = terminal_text(value),
      "linux" => e.linux = Some(terminal_text(value)),
      "initrd" => e.initrd.push(terminal_text(value)),
      "options" => e.options = Some(terminal_text(value)),
      _ => {}
    }
  }
  e
}
pub fn parse_grub_defaults(path: &Path) -> Option<BootloaderInfo> {
  let text = fs::read_to_string(path).ok()?;
  let mut values = BTreeMap::new();
  for line in text.lines().map(str::trim) {
    if line.is_empty() || line.starts_with('#') {
      continue;
    }
    if let Some((k, v)) = line.split_once('=') {
      let value = v.trim().trim_matches('"').trim_matches('\'').to_string();
      values.insert(k.to_string(), value);
    }
  }
  Some(BootloaderInfo {
    default_entry: values.get("GRUB_DEFAULT").cloned(),
    timeout: values.get("GRUB_TIMEOUT").and_then(|v| v.parse().ok()),
    grub_values: values.into_iter().collect(),
    ..Default::default()
  })
}
fn detect_kernels(current: &str, bootloader: &BootloaderInfo) -> Vec<KernelInfo> {
  detect_kernels_at(
    current,
    bootloader,
    Path::new("/usr/lib/modules"),
    Path::new("/boot"),
    Path::new("/etc/mkinitcpio.d"),
  )
}
fn detect_kernels_at(
  current: &str,
  bootloader: &BootloaderInfo,
  modules: &Path,
  boot: &Path,
  presets: &Path,
) -> Vec<KernelInfo> {
  let mut out = Vec::new();
  if let Ok(entries) = fs::read_dir(modules) {
    for e in entries.flatten() {
      let version = e.file_name().to_string_lossy().into_owned();
      let dir = e.path();
      let package = fs::read_to_string(dir.join("pkgbase"))
        .ok()
        .map(|value| value.trim().to_owned())
        .filter(|value| {
          !value.is_empty()
            && value
              .bytes()
              .all(|byte| byte.is_ascii_alphanumeric() || b"-_.+".contains(&byte))
        })
        .unwrap_or_else(|| version.clone());
      let image = boot.join(format!("vmlinuz-{package}"));
      let init = boot.join(format!("initramfs-{package}.img"));
      let fallback = boot.join(format!("initramfs-{package}-fallback.img"));
      let default = bootloader.entries.iter().any(|entry| {
        entry.is_default
          && entry
            .linux
            .as_deref()
            .is_some_and(|linux| linux.ends_with(&format!("vmlinuz-{package}")))
      });
      let uki = ["/boot", "/efi", "/boot/efi"].iter().find_map(|root| {
        let path = Path::new(root).join(format!("EFI/Linux/{package}.efi"));
        path.is_file().then(|| path.to_string_lossy().into_owned())
      });
      out.push(KernelInfo {
        package: package.clone(),
        current: version == current,
        version,
        headers: dir.join("build").exists(),
        image: image
          .is_file()
          .then(|| image.to_string_lossy().into_owned()),
        initramfs: init.is_file().then(|| init.to_string_lossy().into_owned()),
        fallback: fallback
          .is_file()
          .then(|| fallback.to_string_lossy().into_owned()),
        preset: presets
          .join(format!("{package}.preset"))
          .is_file()
          .then(|| {
            presets
              .join(format!("{package}.preset"))
              .to_string_lossy()
              .into_owned()
          }),
        default,
        uki,
      });
    }
  }
  out.sort_by(|a, b| {
    (b.current as u8, b.default as u8)
      .cmp(&(a.current as u8, a.default as u8))
      .then_with(|| a.package.cmp(&b.package))
  });
  out
}
fn read_initramfs(cap: &Capabilities) -> InitramfsInfo {
  let mut i = InitramfsInfo {
    available: cap.has_mkinitcpio,
    config_path: Path::new("/etc/mkinitcpio.conf")
      .is_file()
      .then(|| "/etc/mkinitcpio.conf".into()),
    ..Default::default()
  };
  if let Ok(text) = fs::read_to_string("/etc/mkinitcpio.conf") {
    let parsed = parse_initramfs_config(&text);
    i.modules = parsed.modules;
    i.binaries = parsed.binaries;
    i.files = parsed.files;
    i.hooks = parsed.hooks;
  }

  if let Ok(entries) = fs::read_dir("/etc/mkinitcpio.d") {
    i.presets = entries
      .flatten()
      .filter_map(|e| {
        e.path()
          .extension()
          .is_some_and(|v| v == "preset")
          .then(|| e.file_name().to_string_lossy().into_owned())
      })
      .collect()
  }
  i
}
fn parse_initramfs_config(text: &str) -> InitramfsInfo {
  let mut config = InitramfsInfo::default();
  let mut lines = text.lines();
  while let Some(line) = lines.next() {
    let Some((key, value)) = line.trim().split_once('=') else {
      continue;
    };
    if !matches!(key.trim(), "MODULES" | "BINARIES" | "FILES" | "HOOKS") {
      continue;
    }
    let mut value = value.trim().to_owned();
    let array = value.starts_with('(');
    let tokens = loop {
      let (tokens, closed) = initramfs_words(&value, array);
      if !array || closed {
        break tokens;
      }
      let Some(next) = lines.next() else {
        break Vec::new();
      };
      value.push('\n');
      value.push_str(next);
    };
    match key.trim() {
      "MODULES" => config.modules = tokens,
      "BINARIES" => config.binaries = tokens,
      "FILES" => config.files = tokens,
      "HOOKS" => config.hooks = tokens,
      _ => {}
    }
  }
  config
}

// Read shell-style literal words; never execute substitutions or source the file.
fn initramfs_words(value: &str, array: bool) -> (Vec<String>, bool) {
  if !array {
    return (
      value
        .trim_matches(['\'', '"'])
        .split_whitespace()
        .map(str::to_owned)
        .collect(),
      true,
    );
  }
  let mut words = Vec::new();
  let mut word = String::new();
  let mut quote = None;
  let mut chars = value[1..].chars();
  while let Some(character) = chars.next() {
    if quote == Some(character) {
      quote = None;
      continue;
    }
    if quote != Some('\'') && character == '\\' {
      if let Some(next) = chars.next()
        && next != '\n'
      {
        word.push(next);
      }
      continue;
    }
    if quote.is_none() {
      match character {
        '\'' | '"' => {
          quote = Some(character);
          continue;
        }
        '#' if word.is_empty() => {
          for next in chars.by_ref() {
            if next == '\n' {
              break;
            }
          }
          continue;
        }
        ')' => {
          if !word.is_empty() {
            words.push(word);
          }
          return (words, true);
        }
        character if character.is_whitespace() => {
          if !word.is_empty() {
            words.push(std::mem::take(&mut word));
          }
          continue;
        }
        _ => {}
      }
    }
    word.push(character);
  }
  (words, false)
}

fn read_plymouth<R: ProcessRunner>(cap: &Capabilities, runner: &R) -> PlymouthInfo {
  let installed = cap.has_plymouth;
  let current = runner
    .run(&ProcessRequest::new("plymouth-set-default-theme").arg("--get-default"))
    .ok()
    .filter(|o| o.status == Some(0) && !o.timed_out)
    .map(|o| {
      terminal_text(&String::from_utf8_lossy(&o.stdout))
        .trim()
        .to_owned()
    })
    .filter(|v| !v.is_empty())
    .or_else(|| default_theme_from("/etc/plymouth/plymouthd.conf"))
    .or_else(|| default_theme_from("/usr/share/plymouth/plymouthd.defaults"));
  let themes = fs::read_dir("/usr/share/plymouth/themes")
    .ok()
    .into_iter()
    .flatten()
    .filter_map(Result::ok)
    .filter(|e| e.path().is_dir())
    .map(|e| e.file_name().to_string_lossy().into_owned())
    .collect();
  PlymouthInfo {
    installed,
    current_theme: current,
    themes,
  }
}
/// Fall back to the `Theme=` value from the plymouth daemon configuration,
/// which is the archival source on distros whose `plymouth-set-default-theme`
/// lacks the `--get-default` flag (e.g. Arch).
fn default_theme_from(path: &str) -> Option<String> {
  let contents = fs::read_to_string(path).ok()?;
  let mut in_daemon = false;
  for line in contents.lines() {
    let line = line.trim();
    if line.is_empty() || line.starts_with('#') {
      continue;
    }
    if line.starts_with('[') && line.ends_with(']') {
      in_daemon = line == "[Daemon]";
      continue;
    }
    if in_daemon
      && let Some(value) = line.strip_prefix("Theme=")
      && let Some(theme) = value.split_whitespace().next()
    {
      return Some(theme.to_owned());
    }
  }
  None
}

fn detect_secure_boot() -> Option<bool> {
  let entry = fs::read_dir("/sys/firmware/efi/efivars")
    .ok()?
    .find_map(|entry| {
      entry
        .ok()
        .filter(|e| e.file_name().to_string_lossy().starts_with("SecureBoot-"))
    })?;
  let data = fs::read(entry.path()).ok()?;
  data.last().map(|v| *v == 1)
}
#[cfg(test)]
mod tests {
  use super::*;
  #[test]
  fn loader_preserves_unknown_and_parses_fields() {
    let root = std::env::temp_dir().join(format!("argvus-boot-{}", std::process::id()));
    let _ = fs::create_dir_all(root.join("loader/entries"));
    fs::write(
      root.join("loader/loader.conf"),
      "default arch.conf\ntimeout 5\nunknown x\n",
    )
    .unwrap();
    fs::write(
      root.join("loader/entries/arch.conf"),
      "title Arch Linux\nlinux /vmlinuz-linux\ninitrd /initramfs.img\noptions quiet\n",
    )
    .unwrap();
    let x = parse_systemd_boot(&root);
    assert_eq!(x.default_entry.as_deref(), Some("arch.conf"));
    assert_eq!(x.timeout, Some(5));
    assert_eq!(x.entries[0].title, "Arch Linux");
    let _ = fs::remove_dir_all(root);
  }
  #[test]
  fn grub_quotes_parse() {
    let p = std::env::temp_dir().join(format!("argvus-grub-{}", std::process::id()));
    fs::write(&p, "GRUB_DEFAULT=\"saved\"\nGRUB_TIMEOUT=7\n# x\n").unwrap();
    let x = parse_grub_defaults(&p).unwrap();
    assert_eq!(x.default_entry.as_deref(), Some("saved"));
    assert_eq!(x.timeout, Some(7));
    let _ = fs::remove_file(p);
  }

  #[test]
  fn plymouth_fallback_reads_only_the_daemon_theme() {
    let path = std::env::temp_dir().join(format!("argvus-plymouth-{}", std::process::id()));
    fs::write(
      &path,
      "# comment\n[Daemon]\nTheme=argvus\nShowDelay=0\n#Theme=fade-in\n",
    )
    .unwrap();
    assert_eq!(
      default_theme_from(path.to_str().unwrap()).as_deref(),
      Some("argvus")
    );
    let _ = fs::remove_file(path);

    let absent =
      std::env::temp_dir().join(format!("argvus-plymouth-absent-{}", std::process::id()));
    assert_eq!(default_theme_from(absent.to_str().unwrap()), None);
  }
  #[test]
  fn systemd_entries_are_sorted_default_first() {
    let root = std::env::temp_dir().join(format!("argvus-boot-sort-{}", std::process::id()));
    let _ = fs::create_dir_all(root.join("loader/entries"));
    fs::write(
      root.join("loader/loader.conf"),
      "default b.conf\ntimeout 3\n",
    )
    .unwrap();
    fs::write(
      root.join("loader/entries/a.conf"),
      "title A\nlinux /vmlinuz-a\n",
    )
    .unwrap();
    fs::write(
      root.join("loader/entries/b.conf"),
      "title B\nlinux /vmlinuz-b\n",
    )
    .unwrap();
    let x = parse_systemd_boot(&root);
    assert_eq!(x.entries.len(), 2);
    assert_eq!(x.entries[0].id, "b.conf");
    assert!(x.entries[0].is_default);
    let _ = fs::remove_dir_all(root);
  }
  #[test]
  fn mkinitcpio_arrays_do_not_include_parentheses() {
    let config = parse_initramfs_config(
      "MODULES=(nvidia nvidia_drm)\nHOOKS=(base systemd filesystems fsck)\n",
    );
    assert_eq!(config.modules, ["nvidia", "nvidia_drm"]);
    assert_eq!(config.hooks, ["base", "systemd", "filesystems", "fsck"]);
  }

  #[test]
  fn arch_kernel_paths_use_pkgbase_and_keep_release_version() {
    let root = std::path::PathBuf::from("/tmp/argvus")
      .join(format!("kernel-pkgbase-{}", std::process::id()));
    let modules = root.join("modules");
    let boot = root.join("boot");
    let presets = root.join("presets");
    let release = "6.18.57-2-lts";
    fs::create_dir_all(modules.join(release)).unwrap();
    fs::create_dir_all(&boot).unwrap();
    fs::create_dir_all(&presets).unwrap();
    fs::write(modules.join(release).join("pkgbase"), "linux-lts\n").unwrap();
    for name in [
      "vmlinuz-linux-lts",
      "initramfs-linux-lts.img",
      "initramfs-linux-lts-fallback.img",
    ] {
      fs::write(boot.join(name), "fixture").unwrap();
    }
    fs::write(presets.join("linux-lts.preset"), "fixture").unwrap();
    let kernels = detect_kernels_at(
      release,
      &BootloaderInfo::default(),
      &modules,
      &boot,
      &presets,
    );
    assert_eq!(kernels[0].package, "linux-lts");
    assert_eq!(kernels[0].version, release);
    assert!(kernels[0].current);
    assert!(
      kernels[0].image.is_some()
        && kernels[0].initramfs.is_some()
        && kernels[0].fallback.is_some()
        && kernels[0].preset.is_some()
    );
    fs::remove_dir_all(root).unwrap();
  }
  #[test]
  fn mkinitcpio_multiline_arrays_preserve_literal_words() {
    let config = parse_initramfs_config(
      "MODULES=()\nHOOKS=(\n base # comment\n 'systemd' filesystems\n) # end\nFILES=(\"/path with spaces\" /plain)\n",
    );
    assert!(config.modules.is_empty());
    assert_eq!(config.hooks, ["base", "systemd", "filesystems"]);
    assert_eq!(config.files, ["/path with spaces", "/plain"]);
  }

  #[test]
  #[ignore = "read-only integration check requiring an Arch kernel installation"]
  fn real_arch_kernel_and_mkinitcpio_inventory() {
    let release = fs::read_to_string("/proc/sys/kernel/osrelease").unwrap();
    let release = release.trim();
    let pkgbase =
      fs::read_to_string(Path::new("/usr/lib/modules").join(release).join("pkgbase")).unwrap();
    let kernels = detect_kernels(release, &BootloaderInfo::default());
    let kernel = kernels.iter().find(|kernel| kernel.current).unwrap();
    assert_eq!(kernel.version, release);
    assert_eq!(kernel.package, pkgbase.trim());
    let image = format!("/boot/vmlinuz-{}", pkgbase.trim());
    if Path::new(&image).is_file() {
      assert_eq!(kernel.image.as_deref(), Some(image.as_str()));
    }
    let config = parse_initramfs_config(&fs::read_to_string("/etc/mkinitcpio.conf").unwrap());
    assert!(!config.hooks.is_empty());
    assert!(
      config
        .hooks
        .iter()
        .chain(config.modules.iter())
        .all(|word| !word.contains(['(', ')']))
    );
  }
}
