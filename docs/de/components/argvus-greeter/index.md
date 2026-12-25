---
title: Begrüßer
description: Der Login-Begrüßer, der greetd startet, wird im argvus-Paket mitgeliefert.
---
`argvus-greeter` ist der Login-Begrüßer für greetd. Es ist ein keyboard-orientiertes Terminal-Frontend, das die installierten Wayland-Sitzungen erkennt, die Konten mit ihren Avataren anzeigt und das aktive ARGVUS-Thema für das ausgewählte Konto anwendet.

Es ist Teil des `argvus`-Pakets, des einzigen Pakets des Desktops. Sein Quellcode befindet sich in `crates/argvus-greeter` des `argvus`-Repositoriums, als Mitglied des Root-Cargo-Arbeitsbereichs, und es wird zusammen mit dem Rest von `argvus` gebaut.

Der Begrüßer authentifiziert die Benutzer nicht selbst. greetd übernimmt die Authentifizierung über PAM. Der Launcher öffnet den Begrüßer mit `argvus tui-terminal`, sodass der Begrüßer kein separates Terminalprogramm benötigt.

Die Konfigurationsdateien des Begrüßers werden unter `/etc/argvus` installiert. Verwenden Sie `argvus greeter-setup --help`, um die Einrichtungsoptionen zu sehen, die das Paket bereitstellt. `--enable` und `--now` installieren `/etc/greetd/config.toml` neu, behalten aber einen vorhandenen `[initial_session]`-Abschnitt (die in **System Administration > Users & Groups > Users** gesetzte automatische Anmeldung) und geben `Kept automatic login from the previous greetd config` aus. Für den Login-Ablauf siehe [Sessions](/docs/user-guide/sessions/).

Sitzungen werden in `/usr/share/wayland-sessions` und `/usr/share/xsessions` gefunden. X11-Sitzungen erscheinen nur, wenn sowohl `startx` (Paket `xorg-xinit`) als auch `Xorg` (Paket `xorg-server`) installiert sind; sie starten dann über `startx`. Nicht lesbare Sitzungsverzeichnisse und -einträge werden übersprungen und protokolliert, sodass eine defekte `.desktop`-Datei die anderen nicht verbirgt. `XDG_CURRENT_DESKTOP` erhält alle `DesktopNames` der Sitzung, mit `:` verbunden, und `XDG_SESSION_DESKTOP` erhält den ersten davon.

Der Wert `default` im Abschnitt `[session]` von `greeter.toml` wählt genau eine Sitzung: zuerst nach ID (dem Namen der `.desktop`-Datei), dann nach Name, dann nach `DesktopNames`. Zum Beispiel wählt `default = "hyprland"` das einfache Hyprland statt ARGVUS. Ist `default` gleich `argvus` und die ARGVUS-Sitzung nicht installiert, wird eine andere Hyprland-Sitzung gewählt.

Eine ungültige oder nicht lesbare `greeter.toml` verhindert die Anmeldung nicht: Der Begrüßer verwendet die Standardwerte und zeigt eine Warnung in der Statuszeile. Fehlende Übersetzungskataloge greifen auf das eingebaute Englisch zurück. Wird der Anmeldebildschirm unerwartet geschlossen, wird er erneut geöffnet. Nach fünf aufeinanderfolgenden Fehlern wird der Compositor des Begrüßers beendet und greetd startet den Begrüßer neu; ein Anmeldebildschirm, der mindestens 60 Sekunden lief, setzt die Zählung zurück.

Die Anmeldungsübergabe-Socket autorisiert jeden Client mit Kernel-Peer-Zugangsdaten. Nur root, der Besitzer des Hilfsprogramms und das von greetd authentifizierte Konto dürfen Steuerbefehle senden. Andere lokale Konten werden abgelehnt, obwohl die Socket Verbindungen zwischen Benutzern erlaubt. Ein vorbereitetes DRM-Frame wird mit dem Descriptor geteilt, der den Master erwirbt; der Helfer wartet auf diesen Descriptor, bevor er die Anzeige übernimmt. Der Spinner wird auf allen aktiven Monitoren angezeigt.

Wenn das Authentifizierungsfeld fokussiert ist, werden druckbare Zeichen (einschließlich `j` und `k`) in die Antwort eingegeben. Tab und Shift-Tab bewegen den Fokus; Rücktaste entfernt das letzte Zeichen. Dies gilt für geheime und nicht geheime Eingabeaufforderungen.

Mit Esc wird der eingegebene Text gelöscht. Ist nichts eingegeben, bricht Esc den laufenden Anmeldeversuch ab, auch während PAM noch arbeitet, und setzt den Fokus auf die Kontoliste. Sobald die Sitzung startet, kann der Versuch nicht mehr abgebrochen werden. Wird während eines offenen Versuchs ein anderes Konto oder eine andere Sitzung gewählt, wird dieser Versuch abgebrochen, sodass ein Passwort nie an das zuvor gewählte Konto gesendet wird.

Ctrl+U leert das Authentifizierungsfeld. Andere Kombinationen mit Ctrl, Alt oder Super geben kein Zeichen ein. Meldungen von PAM, etwa zu einem gesperrten Konto und den verbleibenden Minuten bis zur Entsperrung, bleiben zusammen mit dem Ergebnis des Versuchs sichtbar. Häufige PAM-Fehler (gesperrtes oder abgelaufenes Konto, abgelaufenes Passwort, zu viele Versuche, Anmeldung nicht erlaubt) werden übersetzt.

Beim Start übernimmt der Anmeldebildschirm die im System eingestellte Tastatur für seinen Compositor. Die Tastatureinstellungen stammen zuerst aus den `XKB*`-Werten in `/etc/vconsole.conf`, dann aus `/etc/X11/xorg.conf.d/00-keyboard.conf` und zuletzt aus `KEYMAP` in `/etc/vconsole.conf`, umgesetzt mit `/usr/share/systemd/kbd-model-map`. Das geschieht nur, solange `/etc/argvus/hyprland-argvus-greeter.lua` noch `kb_layout = "us"` ohne Variante setzt. Ein anderes Layout oder eine dort gesetzte Variante bleibt erhalten. Ist im System nichts konfiguriert oder schlägt das Anwenden fehl, bleibt das Layout unverändert und die Anmeldung läuft weiter. Um die Anmeldetastatur zu ändern, führen Sie zum Beispiel `localectl set-x11-keymap br abnt2` aus; die neue Tastatur wird beim nächsten Start des Anmeldebildschirms verwendet.

Das Passwortfeld zeigt in seiner unteren rechten Ecke ein Tastatursymbol und den Namen des aktiven Layouts an, zum Beispiel `Portuguese (Brazil)`. Ist Caps Lock aktiv, ersetzt der Hinweis „Feststelltaste ist aktiv“ den Layoutnamen neben dem Symbol. Der Hinweis aktualisiert sich innerhalb von etwa einer halben Sekunde. Meldet der Compositor keine Tastatur, wird nichts angezeigt.

Die Kontoliste scrollt, um das ausgewählte Konto sichtbar zu halten, während Sie navigieren oder das Terminalgröße ändern.
