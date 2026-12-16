---
title: Verpackung
description: Erstellen und überprüfen Sie ARGVUS-Arch-Pakete.
---
Jede Komponente besitzt ihr Arch-Paket unter ihrem Repository. Untersuche `packaging/archlinux/`, die Paketfunktionen und die installierte Dateiliste, bevor du ein Payload dokumentierst. Paketstandards unter `/usr/share/argvus` und Administrator-Konfiguration unter `/etc/argvus` sind nicht austauschbar.

Für die Laufzeitüberprüfung vergleiche den Paketinhalt mit `pacman -Ql <package>` und überprüfe aktive Benutzerüberschreibungen separat.

Lokale Builds halten die Cargo-Objekte in `build/cargo-target`, außerhalb des Paketquellbaums, sodass eine wiederholte `make build` nur das neu kompiliert, was sich geändert hat. Vor dem Bauen vergleicht `make build` einen Fingerabdruck der Paketeingaben (den Inhalt der Quelldateien, die makepkg-Konfiguration, die Rust-Toolchain und die Umgebung `CARGO_*`/`RUST*`) mit dem Fingerabdruck, der beim letzten Build in `build/artifacts/argvus-<version>.inputs` vermerkt wurde. Wenn sich nichts geändert hat und das Paket noch in `build/dist` liegt, wird makepkg gar nicht erst ausgeführt: Das Paket bleibt erhalten und der Befehl endet sofort. `make build FORCE=1`, `MAKEPKG_FLAGS` oder zusätzliche makepkg-Argumente bauen immer neu. `make clean` entfernt das Verzeichnis `build/`, und der nächste Build startet kalt.

Leite das Runtime-Payload nicht allein aus dem Repository-Namen ab. Ein Paket kann Binärdateien, Benutzerdienste, `/usr/share/argvus`-Standards, `/etc/argvus`-Administrator-Konfiguration oder Assets besitzen. Bestätige das tatsächliche Payload mit dem `PKGBUILD` und `pacman -Ql` des Repositorys nach der Installation.
