---
title: ARGVUS Capture
description: Screenshots, screen recording, text and QR code reading, pinned pictures and the capture history, all from the keyboard or the mouse.
---

ARGVUS Capture takes pictures of the screen and records the screen. It also reads text and QR codes from a picture. It replaces the older `hyprshot` script. It works for a region, a window, a monitor or all monitors.

Open it with **Print**, or run:

```sh
argvus capture                 # open the overlay in Image mode
argvus capture image window    # take the focused window now
argvus capture video toggle    # start or pause the recording of the focused monitor
argvus capture text region     # select a region and read its text
argvus capture history --gui   # open the history as a window
```

The overlay covers the screen. Choose a mode and a scope, then press **Enter** or double-click the selection.

## Commands

```text
argvus capture
argvus capture image [region|window|monitor|all] [--delay SECONDS] [--cursor] [--copy|--save|--annotate]
argvus capture video [toggle|stop|status] [region|window|monitor]
argvus capture text [region|window|monitor] [--lang LANGUAGE] [--stdout]
argvus capture history [--gui|--tui]
```

- `image` without a scope, or with `region`, opens the overlay. With `window`, `monitor` or `all`, it captures at once.
- `--delay` accepts `0`, `3`, `5` or `10` seconds. A countdown is shown first.
- `--cursor` includes the pointer in the picture.
- `--copy`, `--save` and `--annotate` choose the action for this capture only. Without them, a capture at once (`window`, `monitor` or `all`) is saved and copied. A region in the overlay uses the action set in Preferences.
- `video toggle` with no scope records the focused monitor. `video region` opens the overlay in Video mode. `video window` records the focused window. `all` is not available for recordings.
- `video stop` stops the recording and saves the file.
- `video status` prints one line of status. `video status --taskbar --follow` prints one JSON line each time the status changes. The taskbar uses this form.
- `text` reads the text of the chosen area. `--lang` takes a language code, for example `por`. `--stdout` prints the text instead of showing it.
- `history` lists the captures. Its interface follows the preference in Appearance. See [History](#history).

`argvus capture --help` prints the usage.

## Keyboard shortcuts

Default shortcuts are listed in [Keyboard shortcuts](/docs/argvus-hyprland/keyboard-shortcuts/).

| Shortcut | Action |
| --- | --- |
| `Print` | Open ARGVUS Capture |
| `SHIFT + Print` | Open the capture history (`argvus capture history`) |
| `SUPER + Print` | Capture the focused window (no click needed) |
| `SUPER + Shift + Print` | Capture the focused monitor |
| `SUPER + Ctrl + Print` | Read text (`argvus ocr`, see [Text and QR codes](#text-and-qr-codes)) |
| `SUPER + G` | Start, pause or resume a screen recording |
| `SUPER + Shift + G` | Stop and save the recording |

## Keys in the overlay

Each key works in the modes shown. A key that is not listed for a mode does nothing there.

| Key | Action | Modes |
| --- | --- | --- |
| `1` | Image mode | All |
| `2` | Video mode | All |
| `3` | Text mode | All |
| `R` | Region | All |
| `W` | Window | All |
| `M` | Monitor | All |
| `A` | All monitors | Image |
| `D` | Delay: cycles through 0, 3, 5 and 10 seconds | All |
| `K` | Include the pointer | Image |
| `O` | System sound in the recording | Video |
| `N` | Microphone in the recording | Video |
| `L` | Language for text | Text |
| `C` | Copy the picture | Image |
| `S` | Save and copy the picture | Image |
| `E` | Annotate | Image |
| `T` | Extract text | Image |
| `Q` | Read a QR code | Image, Text |
| `P` | Pin the picture to the screen | Image |
| `H` | Open the history | All |
| `?` or `F1` | Show help | All |
| `Esc` | Go back | All |
| `Enter` | Run the main action of the mode | All |
| Arrows | Move the crosshair, the selection or the target | All |
| `Ctrl` + Arrows | Move one pixel | All |
| `Shift` + Arrows | Resize the selection | All |
| `Space` | Set the first corner, then the second | All |
| `Tab` | Next window, monitor or control | All |

Letters work in upper or lower case. If **After selecting a region** is set to **Wait for an action key**, press one of the action keys (`C`, `S`, `E`, `T`, `Q` or `P`) after you select a region. In Text mode, `Enter` reads the text. In Video mode, `Enter` starts the recording.

## Mouse

The mouse does the same work as the keyboard.

- Move the pointer to highlight a window or monitor.
- Drag to select a region. Drag inside a selection to move it, or drag its edges to resize it.
- Double-click to confirm the highlighted area.
- Right-click to go back.

## Images

- **Copy** puts the picture in the clipboard.
- **Save and copy** saves a PNG file and copies it. If the file cannot be saved, the picture stays in the clipboard and a message says so.
- **Annotate** saves the picture and opens it in the annotation editor (`satty`). The original file is not changed. The annotated copy is saved next to it, with `- annotated` in its name.
- **Extract text** and **Read QR code** are described below.
- **Pin** saves the picture and shows it in a small window above the other windows. See [Pin](#pin).
- **Delay** waits before the capture, with a countdown. Starting ARGVUS Capture again during the countdown cancels it. A click on the countdown also cancels it.

A notification follows each saved image. It offers **Open**, **Open folder** and **Annotate**.

## Recording

- Pressing `2` opens Video mode. Select a region and press **Enter**. A thin border marks the recorded area.
- **SUPER + G** records the focused monitor. Press it again to pause, and again to resume.
- **SUPER + Shift + G** stops the recording and saves the file. A notification follows, with **Open** and **Open folder**.
- Recordings are written with `gpu-screen-recorder`. They keep running when the command that started them ends.
- Sound and microphone are mixed into one audio track. Turn them on or off with `O` and `N` in the overlay, or in Preferences.

**Known limitation:** a window recording records the place where the window is. It does not follow the window when the window moves.

The taskbar indicator shows the recording state. Its tooltip also says when the microphone is being recorded.

## Text and QR codes

- **Text** needs the optional package `argvus-assistive-tools` and at least one Tesseract language. Without them, the overlay shows: "Install argvus-assistive-tools and a Tesseract language to extract text".
- Without `--stdout`, the text is shown by `argvus ocr`. With `--stdout`, it is printed.
- Press `L` in Text mode, or use `--lang`, to choose another installed language for one capture. The saved language does not change.
- **SUPER + Ctrl + Print** runs `argvus ocr`. The region selection opens ARGVUS Capture in Text mode. The keybinding is created only when the assistive tools are installed.
- **QR codes:** `Q` reads the codes in the picture. The codes are shown as text in a window. They are never opened, because a code can hold any address. If no code is found, a notification says so.

## Pin

A pinned picture is a normal window with its own class. Hyprland floats it and pins it, so the usual window shortcuts also work on it.

In the pinned window:

| Key | Action |
| --- | --- |
| Arrows | Move the picture |
| `+` or `-` | Make it larger or smaller |
| `C` | Copy the picture |
| `E` | Annotate the picture |
| `Esc` or `Q` | Close the pinned window |

## History

`argvus capture history` lists the pictures and recordings from the two folders, newest first. Press **SHIFT + Print** to open it. Its interface is set in Control Center → Appearance → Application Style → Application Interfaces → **ARGVUS Capture**.

- **Graphical** opens a window. It stays above all other windows and closes when a file opens.
- **Terminal** (the default) opens a terminal window. It stays open after **Enter** or **F**, and the application opens as a floating window in front of it.

The history lists every image and recording directly inside the two capture folders. Subfolders and other folders are not listed. If a folder preference changes, older captures stay on the disk but are not listed.

The keys are the same in both interfaces:

| Key | Action | Works for |
| --- | --- | --- |
| `Enter` | Open the file in the default application for its type (image viewer or video player, set in Control Center → Default Apps) | Images and recordings |
| `F` | Open its folder | Images and recordings |
| `C` | Copy the picture | Images only |
| `E` | Annotate the picture | Images only |
| `P` | Pin the picture to the screen | Images only |
| `Delete` | Move the file to the trash, after confirmation | Images and recordings |
| `/` | Search by name or date | All |
| `N` | Start a new capture | All |
| `1` | Show all captures | All |
| `2` | Show only images | All |
| `3` | Show only recordings | All |
| `Esc` | Clear the search first, then close the history | All |

`C`, `E` and `P` do nothing for a recording, and the history shows a message. **Delete** asks for confirmation in both interfaces. In the window, **Esc** cancels the confirmation first. In the terminal, the arrows, `Page Up`, `Page Down`, `Home` and `End` move through the list.

**/** starts a search. It matches the name or the date. Type a day as `YYYY-MM-DD`; the time is not searched. Every word you type must match. An arrow key returns to the list and keeps the search.

**N** closes the history first, then starts a new capture. The history is not in the picture.

The filters, the search and the key hints can be clicked in both interfaces. In the terminal, a click selects a row, a click on the selected row opens it, and the mouse wheel moves the selection. In the window, a double-click opens the file.

## Preferences

Preferences are in **Control Center → Tools & Diagnostics → Capture**, or run `argvus control-center capture`. The page has two groups: **Images** and **Recordings**. Each change is saved at once. They are stored in the configuration under `/extensions/capture`.

| Label on the page | Stored key | Default | Choices (stored value) |
| --- | --- | --- | --- |
| After selecting a region | `region_action` | Annotate | Annotate (`annotate`), Save and copy (`save`), Copy (`copy`), Wait for an action key (`ask`) |
| Include the pointer in images | `show_cursor` | Off | On (`true`), Off (`false`) |
| Delay | `delay` | No delay | No delay (`0`), 3, 5 or 10 seconds (`3`, `5`, `10`) |
| Images folder | `image_directory` | Pictures folder → `Screenshots` | Absolute path or `~/...` |
| Frame rate | `video_fps` | 60 | `30`, `60` |
| File format | `video_format` | MKV | `mkv`, `mp4` |
| Record the system sound | `system_audio` | On | `true`, `false` |
| Record the microphone | `microphone` | When it is not muted | When it is not muted (`auto`), Always (`on`), Never (`off`) |
| Recordings folder | `video_directory` | Videos folder → `Screen recordings` | Absolute path or `~/...` |

- **When it is not muted** records the microphone when a default input exists and it is not muted. **Always** records it when a default input exists. **Never** does not record it.
- A folder preference that is empty or relative is ignored, and the default folder is used.
- A value that is not valid falls back to its default. Other preferences still apply.
- A folder preference changes only where new files go. Existing files are not moved.

## Files and folders

With no folder chosen, files go to the XDG user folders:

| Kind | Folder (English name) | File name |
| --- | --- | --- |
| Image | `Pictures/Screenshots` | `Screenshot 2026-12-26_13-00-00.png` |
| Annotated image | Same folder | `Screenshot 2026-12-26_13-00-00 - annotated.png` |
| Recording | `Videos/Screen recordings` | `Screen recording 2026-12-26_13-00-00.mkv` (or `.mp4`) |

- The folder names come from the translations and are shown here in English. When a folder does not exist, it is created.
- A file is never replaced. A name that is already used gets a number, for example `Screenshot 2026-12-26_13-00-00 (2).png`.
- The file appears only when it is complete.
- Recording state is kept in the cache under `$XDG_CACHE_HOME/argvus/hypr` (or `~/.cache/argvus/hypr`). The taskbar reads it. Do not edit these files.

## Compatibility with hypr-screenshot

`argvus hypr-screenshot` still works. It calls `argvus capture`:

| Old option | Now |
| --- | --- |
| `--image-region` | `argvus capture image region` |
| `--image-window` | `argvus capture image window` |
| `--image-full` | `argvus capture image monitor` |
| `--video-full` | `argvus capture video toggle` |
| `--video-full-stop` | `argvus capture video stop` |
| `--video-full-status` | `argvus capture video status` |
| `status --taskbar --follow` | `argvus capture video status --taskbar --follow` |

A copy of `hypr-screenshot.sh` in your user configuration still replaces this route only. The default shortcuts and the taskbar do not use that copy. They call `argvus capture` directly.

## Packages

ARGVUS Capture uses these programs:

- `grim` takes the pictures.
- `satty` edits the annotations.
- `gpu-screen-recorder` records the screen.
- `wl-clipboard` (`wl-copy`) fills the clipboard.
- `xdg-user-dirs` gives the folders for the pictures and recordings.
- `libnotify` (`notify-send`) shows the notifications.
- `libpulse` (`pactl`) checks the microphone.

The `argvus` package depends on `grim`, `satty`, `gpu-screen-recorder`, `xdg-user-dirs`, `libnotify` and `libpulse`. The `argvus-desktop` package depends on `wl-clipboard`. `argvus-assistive-tools` is optional and is needed for text reading only.

## Troubleshooting

- **The overlay does not open, or shows an error about the layer shell.** ARGVUS Capture needs a compositor with layer-shell support. Hyprland provides it.
- **A picture is not taken.** Check that `grim` is installed and that Hyprland is running.
- **Annotate does nothing.** Check that `satty` is installed.
- **Text reading says to install argvus-assistive-tools.** Install the optional package and a Tesseract language. Then run `argvus ocr languages` to list the installed languages.
- **A recording does not start.** The recorder must open its file within 10 seconds. If the screen is drawn by the processor (software rendering, such as `llvmpipe`), ARGVUS shows that recording needs a GPU. This is typical of a virtual machine without 3D acceleration: turn on 3D acceleration in the virtual machine's settings. Otherwise, check that `gpu-screen-recorder` is installed and run `argvus capture video status` to see the state.
- **A recording says that it was not saved.** Check the free space of the folder. Stopping a long recording can take up to two minutes.
- **The microphone is not recorded.** Check **Record the microphone** in Preferences. With **When it is not muted**, the default input must exist and not be muted. Check the taskbar tooltip.
- **A pinned picture does not close.** Click the pinned window and press **Esc** or **Q**.
- **A preference does not apply.** The value may be invalid. An invalid value falls back to its default. Set the preference again in Control Center.

## Related

- [Keyboard shortcuts](/docs/argvus-hyprland/keyboard-shortcuts/)
- [Taskbar](/docs/argvus-shell/taskbar/)
- [Command line](/docs/reference/command-line/)
- [Control Center](/docs/components/argvus-control-center/)
