---
title: Packaging
description: Build and inspect ARGVUS Arch packages.
---

Each component owns its Arch packaging under its repository. Inspect `packaging/archlinux/`, the package functions and the installed file list before documenting a payload. Package defaults under `/usr/share/argvus` and administrator configuration under `/etc/argvus` are not interchangeable.

For runtime verification, compare package contents with `pacman -Ql <package>` and inspect active user overrides separately.

Local builds keep the Cargo objects in `build/cargo-target`, outside the package source tree, so a repeated `make build` recompiles only what changed. Before building, `make build` compares a fingerprint of the package inputs (the content of the source files, the makepkg configuration, the Rust toolchain and the `CARGO_*`/`RUST*` environment) with the one recorded in `build/artifacts/argvus-<version>.inputs` by the last build. When nothing changed and the package is still in `build/dist`, makepkg does not run at all: the package is kept and the command ends at once. `make build FORCE=1`, `MAKEPKG_FLAGS` or extra makepkg arguments always build again. `make clean` removes the `build/` directory, and the next build starts cold.

Do not infer the runtime payload from the repository name alone. A package may own binaries, user services, `/usr/share/argvus` defaults, `/etc/argvus` administrator configuration or assets. Confirm the actual payload with the repository's `PKGBUILD` and `pacman -Ql` after installation.
