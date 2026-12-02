use crate::{App, Draft, Error, Icon, browser, icon, normalize_url};
use serde::{Deserialize, Serialize};
use std::{
  env, fs,
  io::{self, Write},
  os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt},
  path::{Path, PathBuf},
};
use uuid::Uuid;

#[derive(Clone)]
pub struct Store {
  config: PathBuf,
  data: PathBuf,
  uid: u32,
}

#[derive(Serialize, Deserialize)]
struct Snapshot {
  id: String,
  metadata: Option<Vec<u8>>,
  desktop: Option<Vec<u8>>,
  icon: Option<Vec<u8>>,
  profile_moved: bool,
}

impl Store {
  pub fn from_environment() -> Result<Self, Error> {
    fn root(key: &str, suffix: &str) -> Result<PathBuf, Error> {
      env::var_os(key)
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| {
          env::var_os("HOME")
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
            .map(|home| home.join(suffix))
        })
        .ok_or(Error::Environment)
    }
    // geteuid has no pointer arguments or preconditions.
    let uid = unsafe { libc::geteuid() };
    if uid == 0 {
      return Err(Error::Environment);
    }
    Ok(Self {
      config: root("XDG_CONFIG_HOME", ".config")?,
      data: root("XDG_DATA_HOME", ".local/share")?,
      uid,
    })
  }

  fn base(&self) -> PathBuf {
    self.config.join("argvus/web-apps")
  }
  fn metadata(&self, id: &str) -> PathBuf {
    self.base().join(format!("{id}.json"))
  }
  fn desktop(&self, id: &str) -> PathBuf {
    self
      .data
      .join("applications")
      .join(format!("argvus-web-app-{id}.desktop"))
  }
  fn icon(&self, id: &str) -> PathBuf {
    self
      .data
      .join("icons/hicolor/256x256/apps")
      .join(format!("argvus-web-app-{id}.png"))
  }
  fn profile(&self, id: &str) -> PathBuf {
    self.data.join("argvus/web-apps/profiles").join(id)
  }
  fn journal(&self) -> PathBuf {
    self.base().join(".transaction")
  }
  fn quarantine(&self, id: &str) -> PathBuf {
    self.profile(id).with_file_name(format!(".delete-{id}"))
  }

  fn directory(&self, path: &Path) -> Result<(), Error> {
    let root = [&self.config, &self.data]
      .into_iter()
      .filter(|root| path.starts_with(root))
      .max_by_key(|root| root.components().count())
      .ok_or(Error::Ownership)?;
    if !root.exists() {
      fs::create_dir_all(root)?;
    }
    let root_metadata = fs::symlink_metadata(root)?;
    if !root_metadata.is_dir() || root_metadata.uid() != self.uid {
      return Err(Error::Ownership);
    }
    let mut current = root.clone();
    for component in path
      .strip_prefix(root)
      .map_err(|_| Error::Ownership)?
      .components()
    {
      current.push(component);
      match fs::DirBuilder::new().mode(0o700).create(&current) {
        Ok(()) => {}
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
        Err(error) => return Err(error.into()),
      }
      let metadata = fs::symlink_metadata(&current)?;
      if !metadata.is_dir() || metadata.uid() != self.uid {
        return Err(Error::Ownership);
      }
    }
    Ok(())
  }

  fn file(&self, path: &Path) -> Result<Option<Vec<u8>>, Error> {
    match fs::symlink_metadata(path) {
      Ok(metadata)
        if metadata.is_file()
          && metadata.uid() == self.uid
          && metadata.nlink() == 1
          && metadata.len() <= 16 * 1024 * 1024 =>
      {
        Ok(Some(fs::read(path)?))
      }
      Ok(_) => Err(Error::Ownership),
      Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
      Err(error) => Err(error.into()),
    }
  }

  fn locked(&self) -> Result<fs::File, Error> {
    self.directory(&self.base())?;
    let lock = fs::OpenOptions::new()
      .read(true)
      .write(true)
      .create(true)
      .truncate(false)
      .mode(0o600)
      .custom_flags(libc::O_NOFOLLOW)
      .open(self.base().join(".lock"))?;
    if !lock.metadata()?.is_file()
      || lock.metadata()?.uid() != self.uid
      || lock.metadata()?.nlink() != 1
    {
      return Err(Error::Ownership);
    }
    lock.lock()?;
    if let Some(bytes) = self.file(&self.journal())? {
      let snapshot: Snapshot = serde_json::from_slice(&bytes)?;
      valid_id(&snapshot.id)?;
      self.restore(&snapshot)?;
      write(&self.journal(), None)?;
    }
    Ok(lock)
  }

  fn read(&self, id: &str) -> Result<App, Error> {
    valid_id(id)?;
    let app: App = serde_json::from_slice(&self.file(&self.metadata(id))?.ok_or(Error::Missing)?)?;
    if app.id != id || app.version != 1 {
      return Err(Error::Ownership);
    }
    Ok(app)
  }

  fn entries(&self) -> Result<Vec<App>, Error> {
    let mut apps = Vec::new();
    for entry in fs::read_dir(self.base())? {
      let entry = entry?;
      if let Some(id) = entry
        .file_name()
        .to_str()
        .and_then(|name| name.strip_suffix(".json"))
        && valid_id(id).is_ok()
      {
        apps.push(self.read(id)?);
      }
    }
    apps.sort_by_key(|app| (app.name.to_lowercase(), app.id.clone()));
    Ok(apps)
  }

  pub fn list(&self) -> Result<Vec<App>, Error> {
    let _lock = self.locked()?;
    self.entries()
  }

  pub fn get(&self, id: &str) -> Result<App, Error> {
    let _lock = self.locked()?;
    self.read(id)
  }

  pub fn save(&self, previous: Option<&App>, draft: Draft) -> Result<App, Error> {
    if draft.name.trim().is_empty()
      || draft.name.len() > 512
      || draft.name.chars().any(char::is_control)
    {
      return Err(Error::Name);
    }
    let url = normalize_url(&draft.url)?;
    let reuse_icon = previous.is_some_and(|app| {
      app.icon == draft.icon && (draft.icon != Icon::Automatic || app.url == url.as_str())
    });
    let prepared = if reuse_icon {
      None
    } else {
      Some(icon::prepare(&draft.icon, &url)?)
    };
    let _lock = self.locked()?;
    let id = previous.map_or_else(|| Uuid::new_v4().to_string(), |app| app.id.clone());
    if let Some(previous) = previous
      && serde_json::to_vec(&self.read(&id)?)? != serde_json::to_vec(previous)?
    {
      return Err(Error::Conflict);
    }
    let mut app = App {
      version: 1,
      id,
      name: draft.name.trim().into(),
      url: url.to_string(),
      browser: draft.browser,
      isolated: draft.isolated,
      icon: draft.icon,
      installed_icon: String::new(),
      window_class: None,
    };
    let selected = browser::resolve(app.browser.as_deref());
    if selected.is_err()
      && app.browser.is_some()
      && previous.is_none_or(|old| old.browser != app.browser)
    {
      return Err(Error::SelectedBrowser);
    }
    if let Ok(browser) = selected {
      app.window_class = browser.window_class(&url, &browser.profile(&app, &self.config));
    }
    self.check_collision(&app)?;
    let snapshot = self.snapshot(&app.id, previous.is_some(), false)?;
    let png = match prepared {
      Some(icon::Prepared::Png(bytes)) => {
        app.installed_icon = format!("argvus-web-app-{}", app.id);
        Some(bytes)
      }
      Some(icon::Prepared::Theme(name)) => {
        app.installed_icon = name;
        None
      }
      None => {
        app.installed_icon = previous.ok_or(Error::Conflict)?.installed_icon.clone();
        snapshot.icon.clone()
      }
    };
    self.apply(&snapshot, || {
      write(&self.icon(&app.id), png.as_deref())?;
      write(&self.metadata(&app.id), Some(&serde_json::to_vec(&app)?))?;
      write(&self.desktop(&app.id), Some(desktop_entry(&app).as_bytes()))
    })?;
    Ok(app)
  }

  fn check_collision(&self, app: &App) -> Result<(), Error> {
    let class = |url: &str| normalize_url(url).map(|url| browser::app_name(&url));
    let current = class(&app.url)?;
    for other in self
      .entries()?
      .into_iter()
      .filter(|other| other.id != app.id)
    {
      if (app.window_class.is_some() && app.window_class == other.window_class)
        || (!app.isolated
          && !other.isolated
          && (app.window_class.is_none() || other.window_class.is_none())
          && class(&other.url)? == current)
      {
        return Err(Error::Collision);
      }
    }
    Ok(())
  }

  fn snapshot(&self, id: &str, existing: bool, profile_moved: bool) -> Result<Snapshot, Error> {
    valid_id(id)?;
    for path in [self.desktop(id), self.icon(id)] {
      self.directory(parent(&path)?)?;
    }
    let snapshot = Snapshot {
      id: id.into(),
      metadata: self.file(&self.metadata(id))?,
      desktop: self.file(&self.desktop(id))?,
      icon: self.file(&self.icon(id))?,
      profile_moved,
    };
    let owner = format!("X-ARGVUS-WebApp-ID={id}");
    if (!existing
      && (snapshot.metadata.is_some() || snapshot.desktop.is_some() || snapshot.icon.is_some()))
      || snapshot.desktop.as_ref().is_some_and(|bytes| {
        !String::from_utf8_lossy(bytes)
          .lines()
          .any(|line| line == owner)
      })
      || (snapshot.icon.is_some()
        && self.read(id)?.installed_icon != format!("argvus-web-app-{id}"))
    {
      return Err(Error::Ownership);
    }
    Ok(snapshot)
  }

  fn restore(&self, snapshot: &Snapshot) -> Result<(), Error> {
    let id = &snapshot.id;
    if snapshot.profile_moved && fs::symlink_metadata(self.quarantine(id)).is_ok() {
      fs::rename(self.quarantine(id), self.profile(id))?;
    }
    for (path, bytes) in [
      (self.icon(id), &snapshot.icon),
      (self.metadata(id), &snapshot.metadata),
      (self.desktop(id), &snapshot.desktop),
    ] {
      self.directory(parent(&path)?)?;
      self.file(&path)?;
      write(&path, bytes.as_deref())?;
    }
    Ok(())
  }

  fn apply(
    &self,
    snapshot: &Snapshot,
    change: impl FnOnce() -> Result<(), Error>,
  ) -> Result<(), Error> {
    write(&self.journal(), Some(&serde_json::to_vec(snapshot)?))?;
    match change().and_then(|()| write(&self.journal(), None)) {
      Ok(()) => Ok(()),
      Err(error) => {
        self.restore(snapshot)?;
        write(&self.journal(), None)?;
        Err(error)
      }
    }
  }

  pub fn remove(&self, id: &str, delete_profile: bool) -> Result<(), Error> {
    let _lock = self.locked()?;
    self.read(id)?;
    let profile = self.profile(id);
    let profile_moved = delete_profile && fs::symlink_metadata(&profile).is_ok();
    if profile_moved {
      self.directory(&profile)?;
      if fs::symlink_metadata(self.quarantine(id)).is_ok() {
        return Err(Error::Ownership);
      }
      for entry in fs::read_dir(&profile)? {
        let entry = entry?;
        if !entry.file_type()?.is_dir() || !profile_idle(&entry.path())? {
          return Err(Error::Profile);
        }
      }
    }
    let snapshot = self.snapshot(id, true, profile_moved)?;
    self.apply(&snapshot, || {
      if profile_moved {
        fs::rename(&profile, self.quarantine(id))?;
      }
      write(&self.desktop(id), None)?;
      write(&self.icon(id), None)?;
      write(&self.metadata(id), None)
    })?;
    if profile_moved {
      fs::remove_dir_all(self.quarantine(id))?;
    }
    Ok(())
  }

  pub fn launch(&self, id: &str) -> Result<(), Error> {
    let _lock = self.locked()?;
    let mut app = self.read(id)?;
    let url = normalize_url(&app.url)?;
    let browser = browser::resolve(app.browser.as_deref())?;
    let profile = browser.profile(&app, &self.config);
    let class = browser.window_class(&url, &profile);
    if app.window_class != class {
      app.window_class = class;
      self.check_collision(&app)?;
      let snapshot = self.snapshot(id, true, false)?;
      self.apply(&snapshot, || {
        write(&self.metadata(id), Some(&serde_json::to_vec(&app)?))?;
        write(&self.desktop(id), Some(desktop_entry(&app).as_bytes()))
      })?;
    }
    let directory = app.isolated.then(|| self.profile(id).join(browser.id));
    if let Some(directory) = &directory {
      self.directory(directory)?;
    }
    let marker = directory
      .as_ref()
      .map(|directory| directory.join(".argvus-launching"));
    if let Some(marker) = &marker {
      self.file(marker)?;
      write(marker, Some(b"starting"))?;
    }
    let mut child = match browser::spawn(browser.command(&app, &profile, directory.as_deref())) {
      Ok(child) => child,
      Err(error) => {
        if let Some(marker) = marker {
          write(&marker, None)?;
        }
        return Err(error);
      }
    };
    if let Some(marker) = marker {
      write(&marker, Some(child.id().to_string().as_bytes()))?;
    }
    std::thread::sleep(std::time::Duration::from_millis(350));
    if let Some(status) = child.try_wait()? {
      if !status.success() {
        return Err(io::Error::other(format!("Browser exited with {status}")).into());
      }
    } else {
      std::thread::spawn(move || {
        let _ = child.wait();
      });
    }
    Ok(())
  }
}

fn profile_idle(directory: &Path) -> Result<bool, Error> {
  match fs::symlink_metadata(directory.join("SingletonLock")) {
    Ok(_) => return Ok(false),
    Err(error) if error.kind() == io::ErrorKind::NotFound => {}
    Err(error) => return Err(error.into()),
  }
  let marker = directory.join(".argvus-launching");
  match fs::symlink_metadata(&marker) {
    Ok(metadata) if metadata.is_file() && metadata.len() <= 32 => {}
    Ok(_) => return Ok(false),
    Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(true),
    Err(error) => return Err(error.into()),
  }
  let Ok(pid) = fs::read_to_string(marker)?.parse::<u32>() else {
    return Ok(false);
  };
  match fs::metadata(Path::new("/proc").join(pid.to_string())) {
    Ok(_) => Ok(false),
    Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(true),
    Err(error) => Err(error.into()),
  }
}

fn valid_id(id: &str) -> Result<(), Error> {
  if Uuid::parse_str(id).is_ok_and(|uuid| uuid.hyphenated().to_string() == id) {
    Ok(())
  } else {
    Err(Error::Missing)
  }
}

fn parent(path: &Path) -> Result<&Path, Error> {
  path.parent().ok_or(Error::Ownership)
}

fn write(path: &Path, bytes: Option<&[u8]>) -> Result<(), Error> {
  let directory = parent(path)?;
  if let Some(bytes) = bytes {
    let mut file = tempfile::NamedTempFile::new_in(directory)?;
    file.write_all(bytes)?;
    file.as_file().sync_all()?;
    file.persist(path).map_err(|error| error.error)?;
  } else if let Err(error) = fs::remove_file(path)
    && error.kind() != io::ErrorKind::NotFound
  {
    return Err(error.into());
  }
  fs::File::open(directory)?.sync_all()?;
  Ok(())
}

fn escape(value: &str) -> String {
  value
    .replace('\\', "\\\\")
    .replace('\n', "\\n")
    .replace('\r', "\\r")
    .replace('\t', "\\t")
}

fn desktop_entry(app: &App) -> String {
  let mut entry = format!(
    "[Desktop Entry]\nVersion=1.0\nType=Application\nName={}\nExec=argvus web-apps launch {} --desktop\nIcon={}\nTerminal=false\nCategories=Network;\nStartupNotify=true\nX-ARGVUS-WebApp=true\nX-ARGVUS-WebApp-ID={}\n",
    escape(&app.name),
    app.id,
    escape(&app.installed_icon),
    app.id
  );
  if let Some(class) = &app.window_class {
    entry.push_str(&format!("StartupWMClass={}\n", escape(class)));
  }
  entry
}

#[cfg(test)]
mod tests {
  use super::*;

  fn fixture() -> (tempfile::TempDir, Store) {
    let directory = tempfile::tempdir().unwrap();
    let store = Store {
      config: directory.path().join("config"),
      data: directory.path().join("data"),
      uid: fs::metadata(directory.path()).unwrap().uid(),
    };
    (directory, store)
  }

  fn draft(name: &str, url: &str) -> Draft {
    Draft {
      name: name.into(),
      url: url.into(),
      icon: Icon::Generic,
      ..Draft::default()
    }
  }

  #[test]
  fn edits_preserve_identity_and_removes_only_owned_files() {
    let (_directory, store) = fixture();
    let app = store.save(None, draft("Example", "example.org")).unwrap();
    let foreign = store.data.join("applications/unrelated.desktop");
    fs::write(&foreign, "name").unwrap();
    let edited = store
      .save(Some(&app), draft("A \\ B % \"", "example.net"))
      .unwrap();
    assert_eq!(edited.id, app.id);
    assert_eq!(store.list().unwrap().len(), 1);
    let desktop = fs::read_to_string(store.desktop(&app.id)).unwrap();
    assert!(desktop.contains("Name=A \\\\ B % \"\n"));
    assert!(desktop.contains(&format!("Exec=argvus web-apps launch {} --desktop", app.id)));
    store.remove(&app.id, false).unwrap();
    assert!(!store.desktop(&app.id).exists());
    assert!(store.list().unwrap().is_empty());
    assert_eq!(fs::read_to_string(foreign).unwrap(), "name");
  }

  #[test]
  fn query_collisions_require_isolation() {
    let (_directory, store) = fixture();
    store
      .save(None, draft("First", "https://example.org/app?first"))
      .unwrap();
    let mut second = draft("Second", "https://example.org/app?second");
    assert!(matches!(
      store.save(None, second.clone()),
      Err(Error::Collision)
    ));
    second.isolated = true;
    assert!(store.save(None, second).is_ok());
  }

  #[test]
  fn interrupted_write_restores_previous_registration() {
    let (_directory, store) = fixture();
    let app = store.save(None, draft("Example", "example.org")).unwrap();
    let previous = store.snapshot(&app.id, true, false).unwrap();
    write(
      &store.journal(),
      Some(&serde_json::to_vec(&previous).unwrap()),
    )
    .unwrap();
    write(&store.desktop(&app.id), None).unwrap();
    assert_eq!(store.list().unwrap()[0].id, app.id);
    assert!(store.desktop(&app.id).exists());
    assert!(!store.journal().exists());
  }

  #[test]
  fn rejects_symlinked_destination_and_preserves_foreign_entry() {
    let (_directory, store) = fixture();
    let app = store.save(None, draft("Example", "example.org")).unwrap();
    write(&store.desktop(&app.id), Some(b"foreign")).unwrap();
    assert!(matches!(
      store.remove(&app.id, false),
      Err(Error::Ownership)
    ));
    assert_eq!(fs::read(store.desktop(&app.id)).unwrap(), b"foreign");
    fs::remove_file(store.desktop(&app.id)).unwrap();
    std::os::unix::fs::symlink("/etc/passwd", store.desktop(&app.id)).unwrap();
    assert!(matches!(
      store.remove(&app.id, false),
      Err(Error::Ownership)
    ));
  }

  #[test]
  fn removing_registration_retains_profile_by_default() {
    let (_directory, store) = fixture();
    let mut isolated = draft("Example", "example.org");
    isolated.isolated = true;
    let first = store.save(None, isolated.clone()).unwrap();
    let second = store.save(None, isolated).unwrap();
    for app in [&first, &second] {
      store
        .directory(&store.profile(&app.id).join("chromium"))
        .unwrap();
    }
    store.remove(&first.id, false).unwrap();
    store.remove(&second.id, true).unwrap();
    assert!(store.profile(&first.id).exists());
    assert!(!store.profile(&second.id).exists());
  }
}
