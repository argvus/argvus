use super::control::{Command, parse_command};
use super::drawing::{mix_rgb, spinner_pixel};
use super::drm::ModeInfo;
use super::outputs::{ConnectedMonitor, CrtcSample, CrtcWatch, active_outputs, group_by_crtc};
use super::overlay::{OverlayPlane, list, overlay_expired, take_overlay_plane};
use super::surface::painted_buffer;
use super::*;
use argvus_loading_theme_core::{DEFAULT_ACCENT, DEFAULT_BACKGROUND};
use std::io::Read;

#[test]
fn palette_uses_the_splash_theme_colors() {
  assert_eq!(Palette::new("ARGVUS Light", None).background, 0xf7f7f7);
  assert_eq!(Palette::new("tokyo-night", None).background, 0x1a1b26);
  assert_eq!(Palette::new("tokyo-night", None).accent, 0x7aa2f7);
  assert_eq!(Palette::new("solitude", None).background, 0x101315);
  assert_eq!(Palette::new("solitude", None).accent, 0x798186);
  assert_eq!(Palette::new("argvus-dark", None).background, 0x111316);
}

#[test]
fn unknown_themes_use_the_splash_defaults() {
  let palette = Palette::new("custom", None);
  assert_eq!(Some(palette.background), hex_to_rgb(DEFAULT_BACKGROUND));
  assert_eq!(Some(palette.accent), hex_to_rgb(DEFAULT_ACCENT));
}

#[test]
fn the_user_accent_survives_a_theme_change() {
  let palette = Palette::new("argvus-dark", Some(0x12_3456));
  assert_eq!(palette.accent, 0x12_3456);
  let changed = palette.with_theme("tokyo-night");
  assert_eq!(changed.background, 0x1a1b26);
  assert_eq!(changed.accent, 0x12_3456);
}

#[test]
fn spinner_pixels_show_the_squares_and_the_background() {
  let palette = Palette::new("argvus-dark", Some(0xff_0000));
  let rest = spinner::frame(0);
  // The top-left square covers this pixel completely.
  assert_eq!(spinner_pixel(&palette, &rest, -20.0, -20.0), 0xff_0000);
  assert_eq!(
    spinner_pixel(&palette, &rest, 25.0, 25.0),
    palette.background
  );
  // A pixel that straddles the left edge of the top-left square is half covered.
  assert_eq!(
    spinner_pixel(&palette, &rest, -20.5, -20.0),
    mix_rgb(palette.background, 0xff_0000, 0.5)
  );
}

fn mode(clock: u32, vrefresh: u32) -> ModeInfo {
  ModeInfo {
    clock,
    hdisplay: 1920,
    hsync_start: 2008,
    hsync_end: 2052,
    htotal: 2200,
    hskew: 0,
    vdisplay: 1080,
    vsync_start: 1084,
    vsync_end: 1089,
    vtotal: 1125,
    vscan: 0,
    vrefresh,
    flags: 5,
    mode_type: 0,
    name: [0; 32],
  }
}

#[test]
fn modes_with_the_same_timings_need_no_modeset() {
  let mut named = mode(185_580, 75);
  named.mode_type = 0x48;
  named.name[0] = b'1' as libc::c_char;
  assert!(mode(185_580, 75).same_timings(&named));
  assert!(!mode(185_580, 75).same_timings(&mode(148_500, 60)));
}

#[test]
fn bug_012_the_requests_declare_the_size_of_their_struct() {
  // The values `<drm/drm_mode.h>` gives in C.
  assert_eq!(drm::DRM_IOCTL_MODE_CREATE_DUMB, 0xc020_64b2);
  assert_eq!(drm::DRM_IOCTL_MODE_MAP_DUMB, 0xc010_64b3);
  assert_eq!(drm::DRM_IOCTL_MODE_DESTROY_DUMB, 0xc004_64b4);
}

fn monitor(connector_id: u32, crtc_id: u32, clock: u32) -> ConnectedMonitor {
  ConnectedMonitor {
    connector_id,
    crtc_id,
    first_mode: Some(mode(clock, 60)),
  }
}

#[test]
fn bug_015_every_active_output_gets_a_surface() {
  // The first monitor is off, two are on, and the last mirrors the second.
  let monitors = [
    monitor(90, 0, 1),
    monitor(91, 57, 1),
    monitor(92, 67, 1),
    monitor(93, 57, 1),
  ];
  let outputs = group_by_crtc(&monitors, |crtc_id| Some(mode(crtc_id, 60)));
  let found: Vec<_> = outputs
    .iter()
    .map(|output| (output.crtc_id, output.connectors.clone()))
    .collect();
  assert_eq!(found, [(57, vec![91, 93]), (67, vec![92])]);
  assert!(group_by_crtc(&monitors[..1], |_| Some(mode(1, 60))).is_empty());
}

#[test]
fn bug_017_an_output_keeps_the_mode_it_is_driving() {
  let monitors = [monitor(91, 57, 148_500)];
  let current = group_by_crtc(&monitors, |_| Some(mode(185_580, 75)));
  assert!(current[0].mode.same_timings(&mode(185_580, 75)));
  let unknown = group_by_crtc(&monitors, |_| None);
  assert!(unknown[0].mode.same_timings(&mode(148_500, 60)));
}

#[test]
fn bug_023_a_plane_without_formats_gives_an_empty_list() {
  // SAFETY: a null pointer is allowed, and `values` holds two values.
  unsafe {
    assert!(list(std::ptr::null(), 0).is_empty());
    assert!(list(std::ptr::null(), 3).is_empty());
    let values = [1, 2];
    assert_eq!(list(values.as_ptr(), 2), values);
  }
}

/// Needs a real card, but neither DRM master nor any change on the screen.
#[test]
#[ignore = "needs a DRM card with an active output"]
fn perf_002_a_painted_buffer_moves_to_another_descriptor() {
  let (_, observers) = open_observers().unwrap();
  let palette = Palette::new("argvus-dark", None);
  let source = observers
    .iter()
    .find(|observer| active_outputs(observer.file.as_raw_fd()).is_ok())
    .expect("a card with an active output");
  let other = OpenOptions::new()
    .read(true)
    .write(true)
    .open(Path::new("/dev/dri").join(&source.name))
    .unwrap();
  let mut buffer = painted_buffer(source.file.as_raw_fd(), 640, 480, &palette).unwrap();
  let painted = buffer.pixels().to_vec();
  let mut moved = buffer.share_with(other.as_raw_fd()).unwrap();
  assert_eq!(moved.fd, other.as_raw_fd());
  assert_eq!(moved.pixels(), painted);
}

#[test]
fn commands_are_parsed_from_their_line() {
  assert_eq!(parse_command("ping\n"), Command::Ping);
  assert_eq!(parse_command("release\n"), Command::Release);
  assert_eq!(parse_command("retire"), Command::Retire);
  assert_eq!(parse_command("theme=nord\n"), Command::Theme("nord"));
  assert_eq!(parse_command("reboot"), Command::Unknown);
}

#[test]
fn the_overlay_is_a_free_xrgb_plane_of_the_crtc() {
  let plane = |plane_id, crtc_id, possible_crtcs, xrgb8888| OverlayPlane {
    plane_id,
    crtc_id,
    possible_crtcs,
    xrgb8888,
  };
  let mut planes = [
    plane(58, 0, 0b010, true),
    plane(68, 57, 0b001, true),
    plane(78, 0, 0b001, false),
    plane(88, 0, 0b001, true),
  ];
  assert_eq!(take_overlay_plane(&mut planes, 57, 0), Some(88));
  assert_eq!(take_overlay_plane(&mut planes, 67, 1), Some(58));
  assert_eq!(take_overlay_plane(&mut planes, 77, 2), None);
  assert_eq!(take_overlay_plane(&mut planes, 77, 40), None);
}

#[test]
fn two_outputs_never_share_an_overlay_plane() {
  let mut planes = [OverlayPlane {
    plane_id: 58,
    crtc_id: 0,
    possible_crtcs: 0b11,
    xrgb8888: true,
  }];
  assert_eq!(take_overlay_plane(&mut planes, 57, 0), Some(58));
  assert_eq!(take_overlay_plane(&mut planes, 67, 1), None);
}

#[test]
fn the_overlay_leaves_on_its_own_only_after_a_timeout() {
  assert_eq!(overlay_expired(Duration::from_secs(1), None), None);
  assert_eq!(
    overlay_expired(Duration::from_secs(5), Some(Duration::from_secs(1))),
    None
  );
  assert_eq!(
    overlay_expired(Duration::from_secs(5), Some(RETIRE_TIMEOUT)),
    Some("handoff.retire-timeout")
  );
  assert_eq!(
    overlay_expired(REPLACEMENT_TIMEOUT, None),
    Some("handoff.replacement-timeout")
  );
}

#[test]
fn the_crtc_watch_reports_only_changes() {
  let on = CrtcSample {
    crtc_id: 57,
    framebuffer: 111,
    mode_valid: true,
  };
  let off = CrtcSample {
    framebuffer: 0,
    mode_valid: false,
    ..on
  };
  let mut watch = CrtcWatch::default();
  assert_eq!(watch.changes(vec![on]), vec![on]);
  assert!(watch.changes(vec![on]).is_empty());
  assert_eq!(watch.changes(vec![off]), vec![off]);
}

fn clients() -> Clients {
  Clients::new(ClientPolicy::current(None))
}

fn test_directory(name: &str) -> PathBuf {
  let directory =
    Path::new("/tmp/argvus").join(format!("handoff-test-{name}-{}", std::process::id()));
  let _ = fs::remove_dir_all(&directory);
  fs::create_dir_all(&directory).expect("create test directory");
  directory
}

#[test]
fn release_cancels_acquisition_without_an_available_drm_card() {
  let directory = test_directory("acquiring-release");
  let socket = directory.join("handoff.sock");
  let listener = prepare_socket(&socket).unwrap();
  let mut ping = UnixStream::connect(&socket).unwrap();
  ping.write_all(b"ping\n").unwrap();
  let mut release = UnixStream::connect(&socket).unwrap();
  release.write_all(b"release\n").unwrap();
  release
    .set_read_timeout(Some(Duration::from_secs(2)))
    .unwrap();

  let started = Instant::now();
  let result = acquire_card(
    &[],
    &mut Vec::new(),
    None,
    &listener,
    &mut clients(),
    &mut Palette::new("argvus-dark", None),
  )
  .unwrap();
  let Acquisition::Released(mut stream) = result else {
    panic!("no DRM card can have been acquired");
  };
  assert!(started.elapsed() < Duration::from_secs(2));
  stream.write_all(b"released\n").unwrap();
  let mut answer = String::new();
  BufReader::new(&mut release).read_line(&mut answer).unwrap();
  assert_eq!(answer, "released\n");
  fs::remove_dir_all(directory).unwrap();
}

#[test]
fn an_unprivileged_prepared_observer_reopens_the_same_gpu_to_acquire_master() {
  use std::os::unix::fs::MetadataExt;

  let directory = test_directory("unprivileged-master");
  // Both files stand in for cards. The ioctl seam reproduces the kernel's
  // EACCES for an old non-master descriptor, without touching /dev/dri.
  let cards = [directory.join("card0"), directory.join("card1")];
  for card in &cards {
    fs::write(card, b"").unwrap();
  }
  let observer = OpenOptions::new()
    .read(true)
    .write(true)
    .open(&cards[1])
    .unwrap();
  let original_fd = observer.as_raw_fd();
  let mut observers = vec![outputs::Observer {
    name: "card1".into(),
    file: observer,
    watch: CrtcWatch::default(),
  }];
  let listener = prepare_socket(&directory.join("handoff.sock")).unwrap();
  let mut attempts = 0;
  let started = Instant::now();
  let acquired = outputs::acquire_card_with(
    &cards,
    &mut observers,
    Some(original_fd),
    &listener,
    &mut clients(),
    &mut Palette::new("argvus-dark", None),
    |fd| {
      attempts += 1;
      if fd == original_fd {
        Err(io::Error::from_raw_os_error(libc::EACCES))
      } else {
        Ok(())
      }
    },
  )
  .unwrap();
  let Acquisition::Acquired(master) = acquired else {
    panic!("expected a reopened master");
  };
  assert_ne!(master.as_raw_fd(), original_fd);
  assert_eq!(
    master.metadata().unwrap().ino(),
    fs::metadata(&cards[1]).unwrap().ino()
  );
  assert_ne!(
    master.metadata().unwrap().ino(),
    fs::metadata(&cards[0]).unwrap().ino()
  );
  assert!(
    observers[0].file.metadata().is_ok(),
    "keep the old scanout descriptor alive"
  );
  assert_eq!(attempts, 2);
  assert!(started.elapsed() < Duration::from_secs(1));
  drop(master);
  fs::remove_dir_all(directory).unwrap();
}

#[test]
fn acquisition_ping_is_acknowledged_only_after_the_first_frame() {
  let directory = test_directory("acquiring-ping");
  let socket = directory.join("handoff.sock");
  let listener = prepare_socket(&socket).unwrap();
  let mut client = UnixStream::connect(&socket).unwrap();
  client.write_all(b"ping\n").unwrap();
  let mut requests = clients();
  let mut palette = Palette::new("argvus-dark", None);
  assert!(requests.poll_release(&listener, &mut palette).is_none());
  client.set_nonblocking(true).unwrap();
  let mut answer = [0; 3];
  assert_eq!(
    std::io::Read::read(&mut client, &mut answer)
      .unwrap_err()
      .kind(),
    io::ErrorKind::WouldBlock
  );
  requests.first_frame();
  client.set_nonblocking(false).unwrap();
  client
    .set_read_timeout(Some(Duration::from_secs(1)))
    .unwrap();
  std::io::Read::read_exact(&mut client, &mut answer).unwrap();
  assert_eq!(&answer, b"ok\n");
  fs::remove_dir_all(directory).unwrap();
}

#[test]
fn an_acquisition_client_that_disconnects_does_not_prevent_release() {
  let directory = test_directory("acquiring-disconnect");
  let socket = directory.join("handoff.sock");
  let listener = prepare_socket(&socket).unwrap();
  let mut requests = clients();
  let mut palette = Palette::new("argvus-dark", None);
  let client = UnixStream::connect(&socket).unwrap();
  drop(client);
  assert!(requests.poll_release(&listener, &mut palette).is_none());
  let mut client = UnixStream::connect(&socket).unwrap();
  client.write_all(b"release\n").unwrap();
  assert!(requests.poll_release(&listener, &mut palette).is_some());
  fs::remove_dir_all(directory).unwrap();
}

#[test]
fn acquisition_theme_update_preserves_the_user_accent() {
  let directory = test_directory("acquiring-theme");
  let socket = directory.join("handoff.sock");
  let listener = prepare_socket(&socket).unwrap();
  let mut client = UnixStream::connect(&socket).unwrap();
  client.write_all(b"theme=tokyo-night\n").unwrap();
  let mut palette = Palette::new("argvus-dark", Some(0x12_3456));
  assert!(clients().poll_release(&listener, &mut palette).is_none());
  assert_eq!(palette.background, 0x1a1b26);
  assert_eq!(palette.accent, 0x12_3456);
  fs::remove_dir_all(directory).unwrap();
}

#[test]
fn failed_presentation_closes_the_ping_without_acknowledging_a_frame() {
  let directory = test_directory("acquiring-no-frame");
  let socket = directory.join("handoff.sock");
  let listener = prepare_socket(&socket).unwrap();
  let mut client = UnixStream::connect(&socket).unwrap();
  client.write_all(b"ping\n").unwrap();
  client
    .set_read_timeout(Some(Duration::from_secs(1)))
    .unwrap();
  let mut requests = clients();
  let mut palette = Palette::new("argvus-dark", None);
  assert!(requests.poll_release(&listener, &mut palette).is_none());
  drop(requests);
  let mut answer = String::new();
  assert_eq!(BufReader::new(client).read_line(&mut answer).unwrap(), 0);
  fs::remove_dir_all(directory).unwrap();
}

#[test]
fn bug_024_a_silent_client_does_not_hold_the_surface() {
  let directory = test_directory("silent");
  let socket = directory.join("handoff.sock");
  let listener = prepare_socket(&socket).unwrap();
  let mut silent = UnixStream::connect(&socket).unwrap();
  let mut requests = clients();
  let mut palette = Palette::new("argvus-dark", None);
  let started = Instant::now();
  assert!(requests.poll_release(&listener, &mut palette).is_none());
  // Another client is served while the silent one is still connected.
  let mut release = UnixStream::connect(&socket).unwrap();
  release.write_all(b"release\n").unwrap();
  assert!(requests.poll_release(&listener, &mut palette).is_some());
  assert!(started.elapsed() < CLIENT_TIMEOUT / 2);
  // The silent one is disconnected once its time is over.
  thread::sleep(CLIENT_TIMEOUT.saturating_sub(started.elapsed()) + POLL_DELAY);
  assert!(requests.poll_release(&listener, &mut palette).is_none());
  silent
    .set_read_timeout(Some(Duration::from_secs(1)))
    .unwrap();
  assert_eq!(silent.read(&mut [0]).unwrap(), 0);
  let _ = fs::remove_dir_all(&directory);
}

#[test]
fn bug_024_a_command_may_arrive_in_pieces() {
  let directory = test_directory("pieces");
  let socket = directory.join("handoff.sock");
  let listener = prepare_socket(&socket).unwrap();
  let mut client = UnixStream::connect(&socket).unwrap();
  let mut requests = clients();
  let mut palette = Palette::new("argvus-dark", None);
  client.write_all(b"rel").unwrap();
  assert!(requests.poll_release(&listener, &mut palette).is_none());
  client.write_all(b"ease\n").unwrap();
  assert!(requests.poll_release(&listener, &mut palette).is_some());
  let _ = fs::remove_dir_all(&directory);
}

#[test]
fn bug_024_a_failing_accept_does_not_end_the_surface() {
  // accept(2) on a socket that does not listen fails with EINVAL, which
  // stands in for a passing failure such as EMFILE.
  let socket = std::os::unix::net::UnixDatagram::unbound().unwrap();
  let listener = UnixListener::from(OwnedFd::from(socket));
  let mut requests = clients();
  let mut palette = Palette::new("argvus-dark", None);
  assert!(requests.poll_release(&listener, &mut palette).is_none());
  let (mut client, server) = UnixStream::pair().unwrap();
  client.write_all(b"release\n").unwrap();
  requests.admit(server).unwrap();
  assert!(requests.poll_release(&listener, &mut palette).is_some());
}

#[test]
fn sending_without_a_running_surface_succeeds() {
  let directory = test_directory("absent");
  assert!(send_command(&directory.join("missing.sock"), "release").is_ok());
  let _ = fs::remove_dir_all(&directory);
}

#[test]
fn bug_002_the_surface_gives_the_display_up_when_no_session_asks_for_it() {
  let directory = test_directory("release-timeout");
  let listener = prepare_socket(&directory.join("handoff.sock")).unwrap();
  let mut palette = Palette::new("argvus-dark", None);
  let mut frames = 0;
  let started = Instant::now();
  let result = wait_for_release(
    &listener,
    &mut clients(),
    &mut palette,
    Duration::from_millis(100),
    |_, _| frames += 1,
  );
  assert_eq!(result.unwrap_err().kind(), io::ErrorKind::TimedOut);
  assert!(started.elapsed() >= Duration::from_millis(100));
  assert!(frames > 1, "the spinner stopped while waiting");
  let _ = fs::remove_dir_all(&directory);
}

#[test]
fn the_release_connection_is_returned_after_other_commands() {
  let directory = test_directory("release-wait");
  let socket = directory.join("handoff.sock");
  let listener = prepare_socket(&socket).unwrap();
  let client = thread::spawn(move || {
    send_command(&socket, "theme=tokyo-night").unwrap();
    send_command(&socket, "release")
  });
  let mut palette = Palette::new("argvus-dark", None);
  let mut theme_changes = 0;
  let mut stream = wait_for_release(
    &listener,
    &mut clients(),
    &mut palette,
    Duration::from_secs(5),
    |_, changed| theme_changes += usize::from(changed),
  )
  .unwrap();
  // The caller answers only after it dropped DRM master.
  stream.write_all(b"released\n").unwrap();
  assert!(client.join().unwrap().is_ok());
  assert_eq!(palette.background, 0x1a1b26);
  // The new colors are on every buffer before the overlay covers the output.
  assert_eq!(theme_changes, 1);
  let _ = fs::remove_dir_all(&directory);
}

#[test]
fn p10_unrelated_peer_cannot_release_or_change_the_surface() {
  if ClientPolicy::current(None).owner_uid == 0 {
    return;
  } // root is intentionally authorized.
  let directory = test_directory("unrelated");
  let socket = directory.join("handoff.sock");
  let listener = prepare_socket(&socket).unwrap();
  let mut requests = Clients::new(ClientPolicy {
    owner_uid: u32::MAX,
    session_uid: None,
  });
  let original = Palette::new("argvus-dark", None);
  let mut palette = original;
  for command in ["release\n", "theme=argvus-light\n", "retire\n"] {
    let mut client = UnixStream::connect(&socket).unwrap();
    client.write_all(command.as_bytes()).unwrap();
    assert!(requests.poll_release(&listener, &mut palette).is_none());
    assert!(palette == original);
    // Disconnected without an answer.
    let mut answer = Vec::new();
    let _ = client.read_to_end(&mut answer);
    assert!(answer.is_empty());
  }
  let (_client, server) = UnixStream::pair().unwrap();
  assert_eq!(
    requests.admit(server).unwrap_err().kind(),
    io::ErrorKind::PermissionDenied
  );
  let _ = fs::remove_dir_all(&directory);
}

#[test]
fn p10_only_owner_root_and_authenticated_uid_are_authorized() {
  let policy = ClientPolicy {
    owner_uid: 900,
    session_uid: Some(1000),
  };
  for uid in [0, 900, 1000] {
    assert!(policy.allows(uid));
  }
  for uid in [901, 1001, 65534] {
    assert!(!policy.allows(uid));
  }
  assert!(
    !ClientPolicy {
      owner_uid: 900,
      session_uid: None
    }
    .allows(1000)
  );
}

#[test]
fn p10_real_peer_credentials_allow_the_selected_session_uid() {
  let directory = test_directory("session-uid");
  let socket = directory.join("handoff.sock");
  let listener = prepare_socket(&socket).unwrap();
  let mut requests = Clients::new(ClientPolicy {
    owner_uid: u32::MAX,
    session_uid: Some(ClientPolicy::current(None).owner_uid),
  });
  let mut client = UnixStream::connect(&socket).unwrap();
  client.write_all(b"release\n").unwrap();
  let mut palette = Palette::new("argvus-dark", None);
  assert!(requests.poll_release(&listener, &mut palette).is_some());
  let _ = fs::remove_dir_all(&directory);
}

#[test]
fn p10_authorized_commands_have_a_bounded_size() {
  let directory = test_directory("bounded");
  let socket = directory.join("handoff.sock");
  let listener = prepare_socket(&socket).unwrap();
  let mut client = UnixStream::connect(&socket).unwrap();
  client
    .write_all(format!("theme={}\n", "x".repeat(5000)).as_bytes())
    .unwrap();
  assert!(clients().next_command(&listener).is_none());
  let _ = fs::remove_dir_all(&directory);
}

#[test]
fn p10_refused_acknowledgement_is_not_success() {
  let directory = test_directory("refused");
  let path = directory.join("handoff.sock");
  let listener = UnixListener::bind(&path).unwrap();
  let server = thread::spawn(move || {
    let (mut stream, _) = listener.accept().unwrap();
    let mut line = String::new();
    BufReader::new(&mut stream).read_line(&mut line).unwrap();
    stream.write_all(b"error\n").unwrap();
  });
  assert_eq!(
    send_command(&path, "release").unwrap_err().kind(),
    io::ErrorKind::PermissionDenied
  );
  server.join().unwrap();
  fs::remove_dir_all(directory).unwrap();
}
