# ARGVUS Emoji data

The offline catalog embedded by `argvus-emoji` combines [Unicode Emoji 17.0](https://www.unicode.org/Public/17.0.0/emoji/emoji-test.txt) and [CLDR 48.2](https://github.com/unicode-org/cldr/tree/release-48-2/common). The license ships with the package.

For a data refresh, retain fully qualified rows in `emoji-test.txt` order as tuples of the original sequence, group and descriptive name. Merge CLDR `annotations` and `annotationsDerived` for each ARGVUS locale, applying territory overrides where present. Index only sequences in the Unicode catalog. Remove U+FE0F from annotation lookup keys while retaining it in output sequences. Each annotation value contains the short name and pipe-separated keywords. Inherit missing fields from the English annotations.

The picker uses `XDG_STATE_HOME/argvus/emoji.json` for personal history and favorites, with the usual XDG fallback to `~/.local/state`.

## Insertion

Insert offers the emoji only on the regular clipboard, through a temporary selection with a private marker MIME type. The primary selection is not touched.

The GUI picker unmaps its layer and waits up to about 300 ms for the destination window to become active again. It checks that focus again just before it sends the shortcut.

The TUI picker runs in a Kitty window with the class `argvus-emoji-picker-tui`. On Enter it moves its own window to the hidden special workspace `special:argvus-emoji` and focuses the destination window in one Hyprland Lua eval. Focusing warps the cursor to the centre of the target, often under the floating picker, and with `follow_mouse` any motion would give focus back to the picker. If insertion fails, the picker returns to its original workspace with focus and shows the localized error. On success it exits.

The paste shortcut is sent through the compositor with `hl.dsp.send_shortcut`, which uses the real keyboard keymap. Ordinary windows get Ctrl+V. Terminals get Ctrl+Shift+V. A window counts as a terminal when its class, initial class or `/proc/<pid>/comm` matches an entry in `TERMINALS` in `crates/argvus-emoji/src/wayland.rs`. The list covers kitty, foot, Alacritty, WezTerm, Ghostty, Konsole, GNOME Terminal and Console, Ptyxis, xfce4-terminal, Tilix and Terminator.

`wtype` is only a fallback, used when the compositor rejects `send_shortcut`. It is avoided on purpose: its virtual keyboard uploads its own keymap with arbitrary keycodes, so browsers reported a wrong `KeyboardEvent.code`, for example "Escape" for the pasted key. Only the `wtype` path writes the keyboard-layout notification suppression stamp, `hypr/keyboard-layout-notify.suppress` under the ARGVUS cache directory. It removes the stamp about one second later if it still holds the value it wrote.

Clients read the selection asynchronously, so the temporary offer stays installed for about 500 ms after the shortcut. Then the previous regular clipboard is restored, but only if the temporary offer still owns the selection. The process that serves the restored clipboard starts in its own session (`setsid`), so it survives the closing of the TUI's Kitty window. Its stderr is discarded when the picker runs in a terminal, so it does not keep the terminal open.

Explicit Copy writes to the regular clipboard with `wl-copy`.

## Grid rendering

The GTK grid binds catalog indices to reusable cells. Search and category changes replace the model items, while GTK creates and binds widgets for the scrollable viewport.
