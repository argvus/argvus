# ARGVUS Web Apps development

`argvus-web-apps-core` owns validation, XDG storage, icon discovery, and browser
process arguments. The GTK and Ratatui views in `argvus-web-apps` share form
conversion and invoke the core on a worker. The CLI dispatch publishes the same
operations without initializing either interface. The GTK view uses the
`argvus-web-apps` layer shell namespace. The dispatcher reads
`/appearance/application_interfaces/web_apps` for launches without arguments.

The versioned per-app JSON file is authoritative. The store serializes
operations with a file lock and journals the previous metadata, Desktop Entry,
and optional raster icon before publishing changes. Desktop Entries call the
dispatcher with the stable ID. Native Chromium-family window identities depend
on browser, host, path, and profile. The managed desktop filename is independent
of that window identity, and the shell matches the browser via `StartupWMClass`.

Use `cargo test -p argvus-web-apps-core --locked` for storage regression tests.
For live tests, use temporary XDG roots and a disposable browser profile. Verify
that two URLs differing only by query can coexist with separate profiles and
that creating, editing and removing entries refreshes launcher results.
