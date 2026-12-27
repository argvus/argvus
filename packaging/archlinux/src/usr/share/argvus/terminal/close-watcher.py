"""Handle the ARGVUS title-bar close request inside the target Kitty instance."""

import atexit
import json
import os
import socket
import stat
import struct
import time
from pathlib import Path

from kitty.boss import _
from kitty.fast_data_types import add_timer

# Read the executable and actual argument vector, never the pane's title.
ARGVUS_COMMANDS = {
    "system-monitor", "--system-monitor", "game-snake", "--game-snake", "sensors",
}
# File managers are left out on purpose: closing one may interrupt a copy.
PACKAGED_APPS = {
    "/usr/lib/argvus/commands/control-center",
    "/usr/lib/argvus/commands/game-snake",
    "/usr/lib/argvus/commands/password-generator",
    "/usr/lib/argvus/commands/argvus-du",
    "/usr/bin/btop",
}
SHELLS = {"/usr/bin/bash", "/usr/bin/zsh", "/usr/bin/fish", "/usr/bin/dash"}
listener = None


def process_table():
    processes = {}
    for entry in Path("/proc").iterdir():
        if not entry.name.isdecimal():
            continue
        try:
            fields = (entry / "stat").read_bytes().rsplit(b")", 1)[1].split()
        except FileNotFoundError:
            continue
        if fields[0] not in (b"Z", b"X"):
            # PID -> parent, process group, session and controlling terminal.
            processes[int(entry.name)] = tuple(map(int, fields[1:5]))
    return processes


def pane_can_close(window, processes):
    child = window.child
    pid = child.root_pid
    if pid not in processes or child.child_fd is None:
        return False
    _, group, session, tty = processes[pid]
    if not tty or os.tcgetpgrp(child.child_fd) != group:
        return False
    proc = Path("/proc") / str(pid)
    executable = os.readlink(proc / "exe")
    args = (proc / "cmdline").read_bytes().split(b"\0")
    argvus_command = os.fsdecode(args[1]) if executable == "/usr/bin/argvus" and len(args) >= 2 else ""
    framed_monitor = argvus_command in ("system-monitor", "--system-monitor") and b"--panel" in args

    for other, (parent, _, other_session, other_tty) in processes.items():
        if other == pid:
            continue
        # The panel starts only btop. Its file capabilities make /proc/<pid>/exe
        # unreadable, so the parent identifies it instead of the executable.
        if framed_monitor and parent == pid:
            continue
        if other_session == session or other_tty == tty:
            return False
        while parent in processes and parent > 1:
            if parent == pid:
                return False
            parent = processes[parent][0]

    if executable in SHELLS:
        return window.at_prompt
    return executable in PACKAGED_APPS or argvus_command in ARGVUS_COMMANDS


def is_application_window(window_class):
    """Whether `argvus tui-terminal` opened this window for a single application.

    The launcher exports the class of the window. A Kitty started from inside
    that application inherits the variable but has another class.
    """
    return os.environ.get("ARGVUS_APP_WINDOW") == window_class


def expired(request):
    return time.time_ns() // 1_000_000 >= request["deadline"]


def target_manager(boss, request, runtime):
    signature = request["signature"]
    if signature != os.environ.get("HYPRLAND_INSTANCE_SIGNATURE") or expired(request):
        return None
    if (runtime / "argvus" / f"window-mode-{signature}.status").read_text().splitlines()[0] != "floating":
        return None

    # Check against the compositor again from the Kitty event loop. The Rust
    # caller's snapshot alone cannot rule out a window being replaced.
    with socket.socket(socket.AF_UNIX, socket.SOCK_STREAM) as query:
        query.settimeout(0.03)
        query.connect(str(runtime / "hypr" / signature / ".socket.sock"))
        query.sendall(b"j/clients")
        with query.makefile("rb") as response:
            clients = json.loads(response.read(4 * 1024 * 1024))
    candidates = [
        client for client in clients
        if client["pid"] == os.getpid() and client["initialClass"] == request["class"]
    ]
    if len(candidates) != 1:
        return None
    client = candidates[0]
    if (client["address"], client["stableId"], client["mapped"]) != (
        request["address"], request["stable_id"], True
    ):
        return None
    managers = [tm for tm in boss.os_window_map.values() if tm.wm_class == request["class"]]
    return managers[0] if len(managers) == 1 else None


def handle(boss, connection, runtime):
    connection.settimeout(0.015)
    credentials = connection.getsockopt(socket.SOL_SOCKET, socket.SO_PEERCRED, 12)
    if struct.unpack("3i", credentials)[1] != os.getuid():
        return
    with connection.makefile("rb") as source:
        request = json.loads(source.readline(4096))
    manager = target_manager(boss, request, runtime)
    if manager is None:
        connection.sendall(b"\0")
        return

    windows = [window for tab in manager for window in tab]
    try:
        safe = bool(windows) and not manager.confirm_close_window_id
        if safe and not is_application_window(request["class"]):
            processes = process_table()
            safe = all(pane_can_close(window, processes) for window in windows)
    except (OSError, ValueError, IndexError):
        safe = False
    if expired(request):
        return
    if safe:
        boss.mark_os_window_for_close(manager.os_window_id)
    elif manager.confirm_close_window_id:
        confirmation = boss.window_id_map.get(manager.confirm_close_window_id)
        if confirmation is not None:
            boss.set_active_window(confirmation, switch_os_window_if_needed=True)
    else:
        details, _count = boss.close_windows_with_confirmation_msg(windows, manager.active_window)
        message = _("Are you sure you want to close this OS Window?")
        confirmation = boss.confirm(
            f"{message} {details}".rstrip(), boss.handle_close_os_window_confirmation,
            manager.os_window_id, window=manager.active_window, title=_("Close OS window"),
        )
        manager.confirm_close_window_id = confirmation.id
    connection.sendall(b"\1")


def on_load(boss, _data):
    global listener
    if listener is not None or not os.environ.get("HYPRLAND_INSTANCE_SIGNATURE"):
        return
    runtime = Path(os.environ.get("XDG_RUNTIME_DIR", ""))
    if not runtime.is_absolute():
        return
    directory = runtime / "argvus-kitty"
    directory.mkdir(mode=0o700, exist_ok=True)
    info = directory.lstat()
    if not stat.S_ISDIR(info.st_mode) or info.st_uid != os.getuid() or info.st_mode & 0o077:
        return
    path = directory / f"{os.getpid()}.sock"
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    try:
        path.unlink(missing_ok=True)
        listener.bind(str(path))
        listener.listen(4)
        listener.setblocking(False)
    except OSError:
        listener.close()
        listener = None
        return
    atexit.register(path.unlink, missing_ok=True)

    def poll(_timer_id):
        try:
            connection, _address = listener.accept()
        except BlockingIOError:
            return
        with connection:
            try:
                handle(boss, connection, runtime)
            except (OSError, ValueError, TypeError, KeyError, IndexError):
                pass

    add_timer(poll, 0.05, True)
