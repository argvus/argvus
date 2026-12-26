//! What can be captured now: the monitors and the visible windows of Hyprland.

use std::process::Command;
use std::thread;

use serde_json::Value;

use crate::geometry::Rect;
use crate::{CaptureError, Result, run};

/// The level of the layer surfaces drawn above every window.
const OVERLAY_LEVEL: &str = "3";
/// Notifications are drawn above windows from the level below the overlay.
const NOTIFICATIONS_NAMESPACE: &str = "notifications";

#[derive(Clone, Debug, PartialEq)]
pub struct Monitor {
  pub name: String,
  /// Position and size in logical coordinates, after scale and rotation.
  pub area: Rect,
  pub scale: f64,
  pub focused: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Window {
  /// The identifier `grim -T` captures, when the compositor reports one.
  pub toplevel_id: Option<String>,
  pub title: String,
  pub class: String,
  pub area: Rect,
  pub focused: bool,
  /// Another window or a notification is drawn over part of it.
  pub covered: bool,
}

/// Everything that can be captured at one moment.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Targets {
  pub monitors: Vec<Monitor>,
  /// Visible windows, the topmost first.
  pub windows: Vec<Window>,
}

impl Targets {
  /// Asks Hyprland for the monitors, windows and layer surfaces.
  ///
  /// # Errors
  ///
  /// Returns an error when `hyprctl` fails or no monitor is reported.
  pub fn load() -> Result<Self> {
    let (monitors, clients, layers) = thread::scope(|scope| {
      let clients = scope.spawn(|| hyprctl("clients"));
      let layers = scope.spawn(|| hyprctl("layers"));
      let monitors = hyprctl("monitors");
      let stopped = |_| Err(CaptureError::tool("hyprctl", "the query stopped"));
      (
        monitors,
        clients.join().unwrap_or_else(stopped),
        layers.join().unwrap_or_else(stopped),
      )
    });
    let (monitors, clients) = (monitors?, clients?);
    // Surfaces only decide whether a window is covered.
    let layers = layers.unwrap_or(Value::Null);
    let targets = Self::from_json(&monitors, &clients, &layers);
    if targets.monitors.is_empty() {
      return Err(CaptureError::Invalid("no monitor to capture".into()));
    }
    Ok(targets)
  }

  pub fn from_json(monitors: &Value, clients: &Value, layers: &Value) -> Self {
    let shown_workspaces: Vec<i64> = items(monitors)
      .flat_map(|monitor| ["activeWorkspace", "specialWorkspace"].map(|key| &monitor[key]["id"]))
      .filter_map(Value::as_i64)
      .collect();
    let mut clients: Vec<&Value> = items(clients)
      .filter(|client| is_visible(client, &shown_workspaces))
      .collect();
    clients.sort_by_key(|client| stacking_key(client));

    let surfaces = surfaces_above_windows(layers);
    let areas: Vec<Rect> = clients
      .iter()
      .filter_map(|client| client_area(client))
      .collect();
    let windows = clients
      .iter()
      .filter_map(|client| client_area(client).map(|area| (client, area)))
      .enumerate()
      .map(|(index, (client, area))| Window {
        toplevel_id: identifier(&client["stableId"]),
        title: text(client, "title"),
        class: text(client, "class"),
        area,
        focused: client["focusHistoryID"].as_i64() == Some(0),
        covered: areas[..index]
          .iter()
          .chain(&surfaces)
          .any(|above| above.intersection(area).is_some()),
      })
      .collect();
    Self {
      monitors: items(monitors).filter_map(monitor).collect(),
      windows,
    }
  }

  /// The monitor with the focus, or the first one.
  pub fn focused_monitor(&self) -> Option<&Monitor> {
    self
      .monitors
      .iter()
      .find(|monitor| monitor.focused)
      .or_else(|| self.monitors.first())
  }

  pub fn focused_window(&self) -> Option<&Window> {
    self.windows.iter().find(|window| window.focused)
  }

  /// The area of all monitors together.
  pub fn layout_area(&self) -> Option<Rect> {
    self
      .monitors
      .iter()
      .map(|monitor| monitor.area)
      .reduce(Rect::union)
  }
}

/// Where the pointer is, in logical coordinates.
pub fn pointer_position() -> Option<(i32, i32)> {
  let position = hyprctl("cursorpos").ok()?;
  Some((integer(&position["x"])?, integer(&position["y"])?))
}

/// Whether the session is locked. An unknown answer counts as unlocked: older
/// compositors do not report it.
pub fn session_is_locked() -> bool {
  hyprctl("locked").is_ok_and(|reply| reply["locked"].as_bool() == Some(true))
}

fn hyprctl(request: &str) -> Result<Value> {
  let output = run("hyprctl", Command::new("hyprctl").args(["-j", request]))?;
  serde_json::from_slice(&output.stdout).map_err(|error| CaptureError::tool("hyprctl", error))
}

fn items(list: &Value) -> impl Iterator<Item = &Value> {
  list.as_array().into_iter().flatten()
}

fn text(value: &Value, key: &str) -> String {
  value[key].as_str().unwrap_or_default().to_owned()
}

fn integer(value: &Value) -> Option<i32> {
  value.as_i64().and_then(|number| number.try_into().ok())
}

fn identifier(value: &Value) -> Option<String> {
  match value {
    Value::String(id) if !id.is_empty() => Some(id.clone()),
    Value::Number(id) => Some(id.to_string()),
    _ => None,
  }
}

fn monitor(value: &Value) -> Option<Monitor> {
  if value["disabled"].as_bool() == Some(true) {
    return None;
  }
  let scale = value["scale"]
    .as_f64()
    .filter(|scale| *scale > 0.0)
    .unwrap_or(1.0);
  let logical = |key: &str| {
    value[key]
      .as_f64()
      .map(|pixels| (pixels / scale).round() as i32)
  };
  let (mut width, mut height) = (logical("width")?, logical("height")?);
  // Odd transforms are the quarter turns, mirrored or not.
  if value["transform"].as_u64().unwrap_or_default() % 2 == 1 {
    std::mem::swap(&mut width, &mut height);
  }
  Some(Monitor {
    name: value["name"].as_str()?.to_owned(),
    area: Rect::new(integer(&value["x"])?, integer(&value["y"])?, width, height),
    scale,
    focused: value["focused"].as_bool() == Some(true),
  })
}

fn is_visible(client: &Value, shown_workspaces: &[i64]) -> bool {
  client["mapped"].as_bool() != Some(false)
    && client["hidden"].as_bool() != Some(true)
    && client["visible"].as_bool() != Some(false)
    && client["workspace"]["id"]
      .as_i64()
      .is_some_and(|workspace| shown_workspaces.contains(&workspace))
}

/// Orders windows from the topmost to the lowest. Hyprland does not report the
/// stacking order, so it follows the rules the compositor draws by: special
/// workspaces, pinned, fullscreen and floating windows are above tiled ones, and
/// within each group the last focused window is above.
fn stacking_key(client: &Value) -> (bool, bool, bool, bool, i64) {
  let flag = |key: &str| client[key].as_bool() == Some(true);
  (
    client["workspace"]["id"].as_i64().unwrap_or_default() >= 0,
    !flag("pinned"),
    client["fullscreen"].as_i64().unwrap_or_default() == 0,
    !flag("floating"),
    client["focusHistoryID"].as_i64().unwrap_or(i64::MAX),
  )
}

fn client_area(client: &Value) -> Option<Rect> {
  let area = Rect::new(
    integer(&client["at"][0])?,
    integer(&client["at"][1])?,
    integer(&client["size"][0])?,
    integer(&client["size"][1])?,
  );
  (area.width > 0 && area.height > 0).then_some(area)
}

fn surfaces_above_windows(layers: &Value) -> Vec<Rect> {
  let monitors = layers.as_object().into_iter().flat_map(|all| all.values());
  monitors
    .filter_map(|monitor| monitor["levels"].as_object())
    .flatten()
    .flat_map(|(level, surfaces)| {
      items(surfaces).filter(move |surface| {
        level == OVERLAY_LEVEL || surface["namespace"].as_str() == Some(NOTIFICATIONS_NAMESPACE)
      })
    })
    .filter_map(|surface| {
      Some(Rect::new(
        integer(&surface["x"])?,
        integer(&surface["y"])?,
        integer(&surface["w"])?,
        integer(&surface["h"])?,
      ))
    })
    .collect()
}

#[cfg(test)]
mod tests {
  use super::*;
  use serde_json::json;

  fn monitors() -> Value {
    json!([
      {"name": "DP-1", "x": -1536, "y": 0, "width": 1920, "height": 1080, "scale": 1.25,
       "transform": 0, "focused": false, "activeWorkspace": {"id": 1}, "specialWorkspace": {"id": 0}},
      {"name": "DP-2", "x": 0, "y": 0, "width": 3840, "height": 2160, "scale": 2.0,
       "transform": 1, "focused": true, "activeWorkspace": {"id": 2}, "specialWorkspace": {"id": -98}},
    ])
  }

  fn client(id: &str, workspace: i64, at: [i32; 2], floating: bool, focus: i64) -> Value {
    json!({
      "stableId": id, "title": id, "class": "app", "mapped": true, "hidden": false,
      "workspace": {"id": workspace}, "at": at, "size": [100, 100],
      "floating": floating, "focusHistoryID": focus,
    })
  }

  #[test]
  fn monitor_areas_are_logical_after_scale_and_rotation() {
    let targets = Targets::from_json(&monitors(), &json!([]), &Value::Null);
    assert_eq!(targets.monitors[0].area, Rect::new(-1536, 0, 1536, 864));
    assert_eq!(targets.monitors[1].area, Rect::new(0, 0, 1080, 1920));
    assert_eq!(targets.focused_monitor().unwrap().name, "DP-2");
    assert_eq!(targets.layout_area(), Some(Rect::new(-1536, 0, 2616, 1920)));
  }

  #[test]
  fn only_windows_of_shown_workspaces_are_listed_topmost_first() {
    let clients = json!([
      client("tiled", 2, [0, 0], false, 0),
      client("floating", 2, [50, 50], true, 3),
      client("other-workspace", 7, [0, 0], false, 1),
      client("special", -98, [500, 500], false, 4),
    ]);
    let targets = Targets::from_json(&monitors(), &clients, &Value::Null);
    let titles: Vec<_> = targets.windows.iter().map(|w| w.title.as_str()).collect();
    assert_eq!(titles, ["special", "floating", "tiled"]);
    let covered: Vec<_> = targets.windows.iter().map(|w| w.covered).collect();
    assert_eq!(covered, [false, false, true]);
    assert_eq!(targets.focused_window().unwrap().title, "tiled");
  }

  #[test]
  fn a_notification_covers_a_window_and_the_taskbar_does_not() {
    let clients = json!([client("tiled", 2, [0, 0], false, 0)]);
    let surface =
      |namespace: &str| json!([{"x": 0, "y": 0, "w": 500, "h": 500, "namespace": namespace}]);
    let taskbar = json!({"DP-2": {"levels": {"2": surface("argvus-taskbar-visual")}}});
    let notification = json!({"DP-2": {"levels": {"2": surface("notifications")}}});
    assert!(!Targets::from_json(&monitors(), &clients, &taskbar).windows[0].covered);
    assert!(Targets::from_json(&monitors(), &clients, &notification).windows[0].covered);
  }

  #[test]
  fn malformed_replies_yield_no_targets() {
    assert_eq!(
      Targets::from_json(&Value::Null, &json!({"a": 1}), &json!([1])),
      Targets::default()
    );
  }
}
