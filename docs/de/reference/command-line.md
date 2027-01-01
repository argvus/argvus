---
title: Befehlszeile
description: Der argvus-Befehl, seine Unterbefehle, die für Tastenkombinationen vorgesehenen Flags und wo jeder ausgeführt wird.
---
`/usr/bin/argvus` ist der öffentliche Einstiegspunkt von ARGVUS. Es ist ein Rust-Programm, das aus dem `argvus-cli`-Crate erstellt wurde. Jeder Unterbefehl wird entweder innerhalb dieses Programms ausgeführt, startet ein Hilfsprogramm aus dem Befehlsverzeichnis oder führt ein verpacktes Skript aus.

Führen Sie `argvus --help` aus, um die mit Ihrer Version installierten Unterbefehle aufzulisten. Die Unterbefehle werden ohne das führende `--` geschrieben. Die `--`-Formen werden nur beibehalten, wenn eine Tastenkombination oder ein Desktop-Eintrag sie verwendet.

## Wo jeder Befehl ausgeführt wird

- **Im Prozess:** der Befehl ist eine Bibliothek des Arbeitsbereichs und wird innerhalb von `argvus` ausgeführt. Es existiert keine separate ausführbare Datei. Diese sind `config`, `theme`, `i18n`, `keys`, `gpg`, `projects`, `ssh`, `terminal`, `system-monitor`, `network`, `bluetooth`, `focus status`, `widget-telemetry`, `tui-terminal`, `sensors` und `setup`.
- **Helfer:** eine separate ausführbare Datei in `/usr/lib/argvus/commands/`, installiert durch das `argvus`-Paket. Dies sind `control-center` (Terminalanwendung), `argvus-du` (gestartet mit `argvus du`) und die GTK 4-Anwendungen `taskbar-calendar`, `removable-devices`, `focus` und `clock`.
- **Private ausführbare Datei:** eine ausführbare Datei, die ein anderes Paket in `/usr/lib/argvus/commands/` installiert. `argvus` startet es nur. Dazu gehören `session`, `start`, `tty`, `sessionctl`, `launcher`, `snippets`, `git`, `app-profiles-yazi-keymap`, `notifications`, `displayctl`, `firewall`, `accounts`, `taskbar-actions` und die `greeter-*`-Einstiegspunkte.
- **Skript:** ein gepacktes Shell-Skript, das mit `/bin/sh` ausgeführt wird. Dies sind die unten aufgeführten Hyprland-Skriptbefehle.

`ARGVUS_COMMANDS_DIR` ändert das Befehlsverzeichnis für Tests und `DESTDIR`-Prüfungen. Eine private ausführbare Datei, die dort nicht gefunden wird, wird unter `PATH` gesucht.

## Ein Fenster pro Anwendung

Die meisten ARGVUS-Anwendungen behalten ein Fenster. Ein erneuter Start öffnet kein zweites Fenster. Ist das Fenster bereits offen, fokussiert Hyprland es (und wechselt auf seinen Arbeitsbereich, wenn es auf einem anderen liegt), und der neue Befehl endet, ohne etwas zu öffnen. Das gilt für:

- die Terminal-Auswahlen, die mit `argvus launcher`, `clipboard`, `snippets`, `calculator`, `wallpapers`, `ai-agents` und `weather --tui` gestartet werden;
- die GTK-Overlays `argvus clipboard --gui` und `argvus weather --gui`. Sie sind Layer-Shell-Overlays ohne eigenen Arbeitsbereich, daher bewirkt ein zweiter Aufruf nichts: Er öffnet keine Kopie und schließt auch nicht das erste Fenster. `argvus weather-location` hat eine eigene Sperre;
- `argvus control-center` und `argvus game-snake`;
- die unabhängigen Pakete `argvus-connect`, `argvus-todo`, `argvus-backup` und `argvus-wellness`, die dieselbe Regel in ihren eigenen Repositories verwenden.

Außerhalb von Hyprland lässt sich kein Fenster finden. Stattdessen entscheidet die Sperrdatei `argvus-<name>.lock` in `$XDG_RUNTIME_DIR` (oder `/tmp`, wenn diese Variable nicht gesetzt ist).

Ausnahmen: `argvus ferret` darf mehrere Fenster öffnen. `argvus terminal`, `argvus spf` und `argvus yazi` sind nicht auf ein Fenster begrenzt. `argvus viewer` ist nicht auf ein Fenster begrenzt; jeder Start öffnet ein neues Fenster. `argvus files` öffnet ebenfalls bei jedem Start ein neues Fenster.

## Unterbefehle

| Befehl | Läuft | Notizen |
| --- | --- | --- |
| `argvus config ...` | In Bearbeitung | Konfigurationsmodell und Werkzeuge. Ebenfalls erreichbar über `theme-switch` und `effects-toggle`. |
| `argvus theme ...` | In Bearbeitung | `apply ID` ist der Themenumschalter (derselbe wie `theme-switch`). Themen-Erstellungen: `list` die installierten Themen, `check DIRECTORY` ein Thema gegen die installierten Vorlagen, `render ID [--variant sticky\|spaced] [--accent #RRGGBB] [--output DIRECTORY]`. Siehe [Aussehen und Themen](/docs/developer-guide/subsystems/appearance-and-themes/). |
| `argvus i18n ...` | In Bearbeitung | Übersetzungen: `get DOMAIN KEY [name=value...]`, `locale`, `list`, `validate [LOCALE]`. |
| `argvus keys ...` | In Bearbeitung | SSH-Schlüsselmanager. `gpg` ist ein Alias für die GPG-Unterbefehle. |
| `argvus gpg ...` | In Bearbeitung | GPG-Schlüssel: `list`, `status`, `generate`, `export-public`, `export-private`, `import`, `import-private`, `delete`, `edit`, `keyserver`. |
| `argvus projects ...` | In Bearbeitung | Projektwähler, in der Oberfläche, die für ARGVUS Projects gewählt ist (`--gui` oder `--tui` für einen Aufruf). |
| `argvus ssh ...` | In Bearbeitung | SSH-Host-Auswahl, in der Oberfläche, die für ARGVUS SSH gewählt ist: `[--gui\|--tui]`, `open HOST`, `list`. Außer bei `list` braucht sie den laufenden SSH-Dienst (`sshd.service` oder `sshd.socket`). |
| `argvus terminal ...` | In Bearbeitung | Das ARGVUS-Terminalprofil. |
| `argvus system-monitor ...` | In Bearbeitung | Der btop-Systemmonitor; `--gpu` wählt nur GPU-Boxen, und `--panel [--cpu|--mem|--gpu]` bettet ihn in die ARGVUS-TUI-Shell ein. |
| `argvus du` | Helfer (Terminalanwendung) | Öffnet den ARGVUS-Disk-Usage-Analyzer in einem eigenen Kitty-Fenster und führt ncdu aus. |
| `argvus network ...` | In Bearbeitung | NetworkManager-Status und -Steuerung (`networkctl` bleibt als Alias erhalten). |
| `argvus bluetooth ...` | In Bearbeitung | Bluetooth-Status und -Steuerung (`bluetoothctl` bleibt als Alias erhalten). |
| `argvus widget-telemetry block ...` | In Bearbeitung | Der Taskbar-Telemetrieblock. Dies ist der heiße Pfad der Leiste. |
| `argvus widget-telemetry toggle ...` | In Bearbeitung | Schaltet die Telemetrieblöcke ein und aus sowie deren Reihenfolge. |
| `argvus game-snake` | Private ausführbare Datei | Das Terminal-Snake-Spiel, vom unabhängigen `argvus-game-snake` Projekt, ein optionales Paket. Außerhalb eines Terminals öffnet es eines. |
| `argvus connect` | Private ausführbare Datei | ARGVUS Connect, Google Drive als Ordner mit Lese- und Schreibzugriff, aus dem unabhängigen Paket `argvus-connect`, ein optionales Paket. Ist es nicht installiert, stoppt der Befehl und zeigt, wie es installiert wird (`sudo pacman -S argvus-connect`). Formen: `argvus connect [--gui\|--tui\|status\|login\|logout\|mount\|unmount\|sync]`. |
| `argvus todo` | Private ausführbare Datei | ARGVUS TODO, ein lokal arbeitender Aufgabenmanager (Projekte, Abschnitte und Aufgaben) mit GTK-Fenster und TUI, aus dem unabhängigen Paket `argvus-todo`, ein optionales Paket. Ist es nicht installiert, stoppt der Befehl und zeigt, wie es installiert wird (`sudo pacman -S argvus-todo`). Formen: `argvus todo [--gui\|--tui\|quick-add\|backup\|backups\|verify\|restore\|export-json\|import-json]`. Alle Argumente werden unverändert weitergeleitet. |
| `argvus backup` | Private ausführbare Datei | ARGVUS Backup, ein restic-basiertes Sicherungswerkzeug mit GTK-Fenster und TUI, aus dem unabhängigen Paket `argvus-backup`, ein optionales Paket. Ist es nicht installiert, stoppt der Befehl und zeigt, wie es installiert wird (`sudo pacman -S argvus-backup`). Formen: `argvus backup [--gui\|--tui\|quick\|presets\|run\|snapshots\|restore\|status]`. Alle Argumente werden unverändert weitergeleitet. |
| `argvus wellness` | Private ausführbare Datei | ARGVUS Wellness, Erinnerungen an Augenpausen, Wasser und Bewegung, mit GTK-Fenster und TUI, aus dem unabhängigen Paket `argvus-wellness`, ein optionales Paket. Ist es nicht installiert, stoppt der Befehl und zeigt, wie es installiert wird (`sudo pacman -S argvus-wellness`). Formen: `argvus wellness [--gui\|--tui\|status\|hydration\|break\|done\|snooze\|skip\|pause\|resume\|stats]`. Alle Argumente werden unverändert weitergeleitet. |
| `argvus viewer` | Private ausführbare Datei | ARGVUS Viewer, Bild- und PDF-Betrachter mit GTK-Fenster, aus dem unabhängigen Paket `argvus-viewer`, das `argvus` als Abhängigkeit installiert. Ist es nicht installiert, bricht der Befehl ab und zeigt, wie es installiert wird (`sudo pacman -S argvus-viewer`). Formen: `argvus viewer [--fullscreen] [--slideshow] [--page NUMBER] [PATH...]`. Alle Argumente werden unverändert weitergegeben. |
| `argvus files` | Private ausführbare Datei | ARGVUS Files, ein Dateimanager mit GTK-4-Fenster, aus dem unabhängigen Paket `argvus-files`, das `argvus` als Abhängigkeit installiert. Ist es nicht installiert, stoppt der Befehl und zeigt, wie man es installiert (`sudo pacman -S argvus-files`). Formen: `argvus files [--select] [--split] [PATH...]`. Alle Argumente werden unverändert weitergegeben. |
| `argvus wallpapers [--gui\|--tui]` | Dispatcher → GTK-Fenster oder Terminal-Galerie | ARGVUS Wallpapers, die Hintergrundbild-Galerie. Ohne Option öffnet sie die für ARGVUS Wallpapers in den Anwendungsoberflächen gewählte Oberfläche (standardmäßig die Terminal-Galerie); `--tui` öffnet die Terminal-Galerie und `--gui` das GTK-Fenster, jeweils nur für einen Aufruf. |
| `argvus firewall` | Private ausführbare Datei | ARGVUS Firewall, die Firewall dieses Computers, mit GTK-Fenster und TUI, aus dem Paket `argvus-firewall`. Ohne Befehl öffnet sie die für ARGVUS Firewall gewählte Oberfläche. Formen: `argvus firewall [--gui\|--tui]`, `on [--yes]`, `off`, `status [--json]`, `rules`, `apply FILE [--yes]`, `export`. |
| `argvus control-center [page]` | Helfer (Terminalanwendung) | Öffnet das Kontrollzentrum oder fokussiert das Fenster, das bereits geöffnet ist. |
| `argvus welcome [--if-needed]` | Dispatcher → Kontrollzentrum | Öffnet die integrierte Willkommensseite im Kontrollzentrum. `--if-needed` öffnet sich einmal, es sei denn, die pro-Benutzer-Fortschrittsaufzeichnungen zeigen, dass die Willkommensseite bereits angezeigt, abgeschlossen oder geschlossen wurde. |
| `argvus taskbar-calendar [args]` | GTK 4-Anwendung | Standardmäßig `toggle`. |
| `argvus removable-devices [args]` | GTK 4-Anwendung | Standardmäßig `menu`. |
| `argvus focus [--toggle] [--start\|--pause] [--x X --y Y] [--bar-bottom PX --bar-right PX]` | GTK 4-Anwendung | ARGVUS Fokus-Popup. Eine Instanz pro Sitzung. |
| `argvus focus status --taskbar [--follow]` | In Bearbeitung | Gibt den Fokus-Taskleistenindikator als Taskbar-JSON aus; `--follow` überträgt Änderungen, ohne GTK zu laden. |
| `argvus capture ...` | Private Programme | Bildschirmfotos, Bildschirmaufnahme, Textlesen und Aufnahmeverlauf. Siehe [ARGVUS Capture](#argvus-capture). |
| `argvus clock [--toggle] [--background] [--page PAGE] [--x X --y Y] [--bar-bottom PX --bar-right PX]` | GTK 4 Anwendung | ARGVUS Clock Popup. Eine Instanz pro Sitzung; `--background` hält Alarme aktiv, ohne ein Popup anzuzeigen. |
| `argvus loading-theme ...` | Verpackt `splash` bei `/usr/lib/argvus/loading-theme/splash` | Die Overlay-Funktion für direkte Sitzungsneuläufe; ein Themenwechsel verwendet sie nicht. |
| `argvus session`, `start`, `tty`, `sessionctl` | Private ausführbare Dateien | Sitzungs-Einstiegspunkte und der Sitzungscontroller. |
| `argvus greeter`, `greeter-session`, `greeter-tui`, `greeter-setup` | Private ausführbare Dateien | Greeter-Einstiegspunkte. |
| `argvus accounts` | Private ausführbare Dateien | Konten-Tools. |
| `argvus launcher`, `snippets`, `git` | Private ausführbare Dateien | Launch- und Auswahlwerkzeuge. |
| `argvus tui-terminal` | Im Prozess | Terminal-Wrapper für TUI-Anwendungen. |
| `argvus sensors` | Im Prozess | Live-Temperaturübersicht von `sensors -j`. |
| `argvus virtualization [environment]` | Im Prozess | Zeigt den Hypervisor dieses Rechners oder `none` auf physischer Hardware. `environment` gibt die Sitzungsvariablen für virtuelle Maschinen aus (`ARGVUS_VIRTUALIZATION`, `ARGVUS_VM_RENDERER`, `AQ_NO_MODIFIERS` und mit Software-Rendering `LIBGL_ALWAYS_SOFTWARE` und `ARGVUS_LOW_POWER`). Siehe [Virtuelle Maschinen](/docs/user-guide/virtual-machines/). |
| `app-profiles-yazi-keymap` | Private ausführbare Datei | Keymap-Helfer. |
| `argvus notifications`, `displayctl`, `taskbar-actions` | Private ausführbare Dateien | Benachrichtigungen, Anzeige- und Taskleistenaktionen. |
| `argvus setup [options]` | Im Prozess | Kopiert verpackte Standardwerte in die Benutzerkonfiguration. Siehe unten. |

Die Benachrichtigungsanzeige verfolgt den Nicht-stören-Modus von Dunst mit `argvus notifications taskbar --follow`. Ist die ereignisbasierte Überwachung nicht verfügbar, fragt die Taskleiste den Status alle zwei Sekunden mit dem bisherigen Befehl ab.

Die Aufnahmeanzeige erhält ihren Status über `argvus capture video status --taskbar --follow`, eine JSON-Zeile bei jeder Änderung. Ist die Ereignisüberwachung nicht verfügbar, führt die Taskleiste `argvus capture video status` jede Sekunde aus.

Argumente werden unverändert weitergegeben, einschließlich Leerzeichen und leerer Werte. Standard-Eingabe, Ausgabe, Fehler, Signale und der Exit-Status gehören dem Befehl, der ausgeführt wird. Ein unbekannter Name schlägt mit einem Hinweis auf, `argvus --help` auszuführen. Ein Befehl, der im Prozess ausgeführt wird, verweigert ein Argument, das kein gültiges UTF-8 ist (Exit-Status 2), anstatt einen veränderten Wert weiterzugeben; Befehle, die ein separates Programm ausführen, erhalten die Bytes unverändert.

## Flags und Aliase

Diese Namen existieren, damit Tastenkombinationen, Desktop-Einträge und ältere Skripte weiterhin funktionieren. Verwenden Sie in neuem Code vorzugsweise die Unterbefehl-Form.

| Flag oder Alias | Entsprechung |
| --- | --- |
| `--control-center`, `--about`, `--default-apps` | `control-center` (mit `about` und `apps` Seiten) |
| `--printers` / `argvus printers` | `control-center printers` |
| `--displays`, `--monitors` Seite | `control-center displays` |
| `--network-interfaces` | `control-center network interfaces` |
| `--system-monitor`, `--terminal`, `--game-snake` | `system-monitor`, `terminal`, `game-snake` |
| `--calendar`, `--removable-devices`, `--storage` | `taskbar-calendar`, `removable-devices` |
| `--focus`, `--clock` | `focus`, `clock` |
| `--spf`, `--superfile` | der Dateimanager (`spf`) |
| `--yazi`, `--yazy` | der Dateibrowser (`yazi`) |
| `--setup` | `setup` |
| `--start-desktop` | startet `tty` (es werden keine Argumente weitergeleitet) |
| `--version`, `-V`, `version` | druckt `ARGVUS <version>` |
| `help`, `--help`, `-h` | druckt die Verwendung |
| `networkctl`, `bluetoothctl` | `network`, `bluetooth` |
| `widget-telemetry-toggle`, `widget-telemetry-block` | `widget-telemetry toggle`, `widget-telemetry block` |
| `theme-switch` | `config theme-apply` |
| `effects-toggle` | `config effects` |

Das Kontrollzentrum akzeptiert Legacy-Seitenflags als erstes Argument und ordnet sie Seitennamen zu. Beispiele: `--apps` wird zu `apps`, `--keyboard-layout` wird zu `locale` und `--hostname` wird zu `system`.

## Hyprland-Skriptbefehle

Diese führen verpackte Skripte aus und werden von der Hyprland-Konfiguration verwendet:

`scratchpad`, `spaces-switch`, `toggle-sidebar`, `brightness-switch`, `toggle-mode`, `keep-awake [status|status-json|on|off|toggle]`, `hypr-power-menu`.

`argvus hypr-screenshot` ist der frühere Name von `argvus capture`, und seine Optionen werden in `argvus capture` übersetzt. Eine Benutzerkopie von `hypr-screenshot.sh` ersetzt nur diesen Aufrufweg. Siehe [ARGVUS Capture](#argvus-capture).

Ein Skript in der Benutzerkonfiguration überschreibt das verpackte Skript. Suchreihenfolge: die Kopie der Benutzerkonfiguration, dann die ARGVUS-Datenkopie, dann die Statuskopie, dann die generierte Kopie, und erst danach die verpackte Datei unter `/usr/share/argvus`.

## ARGVUS Emoji

`.desktop`: `/usr/share/applications/argvus-emoji.desktop` · `Exec=argvus emoji-picker` · `Icon=argvus-emoji`.

`argvus emoji-picker` (`Super + .`). ←↑↓→  Tab   / Nach Name oder Stichwort suchen   Enter Einfügen   Ctrl+C Kopieren   Ctrl+D Favoriten   Esc.

Beim Öffnen ist „Alle“ ausgewählt. Die Pfeiltasten links und rechts wechseln die Kategorie. Im Terminal-Modus (`--tui`) wechselt Tab den Fokus zwischen Liste, Einfügen, Kopieren und Favorit; Shift+Tab geht rückwärts. Enter führt die fokussierte Schaltfläche aus; aus der Liste fügt es das Emoji ein. Ist eine Schaltfläche fokussiert, wählen die Pfeiltasten links und rechts den Hautton. Die Pfeiltasten nach oben und unten bewegen die Auswahl in der Liste.

## Beispiele

```sh
argvus control-center displays
argvus taskbar-calendar toggle
argvus widget-telemetry block header system
argvus widget-telemetry toggle status
argvus i18n get widget-telemetry label.device
argvus config get /appearance/theme
argvus network status
argvus bluetooth status
argvus gpg list
```
## Einrichtung

`argvus setup` kopiert die vorgefertigten Standardwerte von `/usr/share/argvus/<app>` in `~/.config/argvus/data/<app>`, sodass Sie sie anpassen können. Es bearbeitet niemals die vorgefertigten Dateien.

```sh
argvus setup --copy <app>          # copy one packaged app
argvus setup --copy-all            # copy every packaged app directory
argvus setup --copy <app> --force  # back up the existing destination first
argvus setup --copy <app> --dry-run
```
Ein Ziel, das bereits existiert, wird gemeldet und unangetastet gelassen, es sei denn, `--force` wird angegeben. Mit `--force` wird das bestehende Verzeichnis vor dem Kopieren in `<name>.bak-<timestamp>` umbenannt.

Die `argvus`-App ist speziell: Sie kopiert den Inhalt ihres gepackten Verzeichnisses in das Konfigurationsstammverzeichnis. Da das Konfigurationsstammverzeichnis bereits existiert, wenn das Setup ausgeführt wird, benötigt `--copy argvus` im aktuellen Code `--force`.

Das Setup überprüft jede Option, bevor es irgendetwas ändert. Ungültige App-Namen (leer, beginnend mit `.` oder enthaltend `/`) werden abgelehnt.

## Sitzung und Neustart

`SUPER + SHIFT + R` führt `argvus sessionctl reload` aus. Der Sitzungscontroller wendet die generierte Konfiguration an und startet nur die Komponenten neu, die er besitzt. Er kopiert `/usr/share/argvus` nicht in das Home-Verzeichnis und ersetzt auch keine fehlerhafte JSON-Datei.

## Nachtlicht

Öffnen Sie **Desktop & Eingabe > Anzeigen > Nachtlicht** oder führen Sie `argvus control-center displays night-light` aus. Konfigurieren Sie Temperatur, manuelle Aktivierung und feste lokale Zeitpläne über `argvus config display night-light`. Siehe [Nachtlicht](/docs/user-guide/night-light/) für Befehle, Status und Laufzeitanforderungen.

`argvus tui-terminal --frame TITLE FOOTER COMMAND [ARG...]` führt einen interaktiven Befehl innerhalb des gemeinsamen ARGVUS-Terminalrahmens aus. Strg+E schließt den Rahmen; der Aufrufer liefert die lokalisierte Fußzeile. Verwenden Sie dies innerhalb eines Terminals oder als Befehl, der an `argvus tui-terminal --term kitty -- ...` übergeben wird. Der Rahmen erfasst die Maus immer und behält 10.000 Zeilen Verlauf. Fordert der Befehl Mausereignisse an, leitet der Rahmen Klicks, Ziehbewegungen und Mausradereignisse an ihn weiter. Andernfalls scrollt das Mausrad den Verlauf des Rahmens für einen Befehl im Hauptbildschirm (die Kopfzeile zeigt „↑ N“, die Anzahl der zurückgeblätterten Zeilen), und es sendet Pfeiltasten an einen Befehl im Vollbildmodus. Ein Ziehen mit der linken Maustaste markiert Text im Inhaltsbereich und kopiert ihn beim Loslassen in die Zwischenablage. Eine Tasteneingabe oder Einfügen kehrt zur Live-Ansicht zurück.

`argvus tui-terminal --term kitty --profile ai-agents` verwendet eine dedizierte Kitty-Konfiguration mit versteckten Tabs und nur Zwischenablagenkürzeln. Der Aufrufer liefert den Befehl und den Titel; die Fensterplatzierung wird durch die Hyprland-Regel für die Klasse `argvus-ai` gehandhabt.

## Starter und Suche

`argvus control-center launcher` · `argvus launcher`

`argvus config get /launcher --effective`

Suche konfigurieren: Favoriten, Zuletzt verwendete Dateien anzeigen, Dateinamen indizieren, Indizierter Ordner, Ausgeschlossener Ordner, Indizierung pausieren, Versteckte Dateien einschließen, Animationen reduzieren.

`argvus launcher-engine serve`: JSON Lines. `argvus control-center --search-catalog`: JSON. `argvus control-center --search-id ID`. `argvus projects list --resolved`.

Über den Anwendungsstarter öffnen: **ARGVUS Theme Selector** · **ARGVUS Layout Mode**.

**ARGVUS Layout Mode** (`argvus layout-mode-menu`) (SUPER + Shift + M). Wählen Sie Layoutmodus, Fensteranordnung und Position der Taskleiste. **Tab**: Sticky / Spaced ⇄ Tile / Floating · Top / Bottom. **↑ / ↓ / ← / →**: Auswählen. **Enter**: Anwenden. **Esc**: Schließen. Beim Anwenden eines Layouts bleibt das aktuelle Hintergrundbild erhalten.

Nicht ausgewählte Karten haben 40 % Deckkraft; Untermodusvorschauen sind 75 % so groß wie die Hauptvorschauen.

Die Auswahlfenster zeigen den Fortschritt ohne Ladebildschirm der Sitzung. Moduswechsel bereiten die endgültige Taskleistenposition vor dem Neuladen vor; notwendige Neustarts werden in einer systemd-Transaktion gebündelt.

`argvus-lifecycle` · `SUPER + Esc`

`argvus lock` · Hyprlock

ARGVUS Lifecycle übernimmt den wirksamen Eckenradius und die globale Unschärfe von Hyprland. Bei aktivierten Animationen verwendet es immer eine Überblendung.

Solange Lifecycle geöffnet ist, blockiert es Klicks und Scrollen auf allen Monitoren sowie normale Hyprland-Tastenkürzel.

## ARGVUS Keybindings

`argvus keybindings` · `SUPER + Shift + ?`

`↑ / ↓` Navigieren · `Tab` Bereich wechseln · `/` Suchen · `Esc` Schließen

Die Ecken übernehmen die Rundung aus dem Control Center oder der Modusauswahl.

**ARGVUS Zwischenablage** · `argvus clipboard` · `Super + H` · `↑` `↓` (Navigieren) · `/` (Suchen) · `Enter` (Kopieren) · `Delete` (Verlauf löschen) · `Esc` (Schließen)

**ARGVUS Zwischenablage (TUI)** · `argvus clipboard --tui` · `↑` `↓` (Navigieren) · Tippen (Suchen) · `Enter` (Kopieren) · `Ctrl+D` (Verlauf löschen) · `Esc` (Schließen)

**ARGVUS Sperrzeit** · `argvus idle-timeout` · `Super + Shift + L` · `↑` `↓` (Navigieren) · `Enter` (Auswählen) · `Esc` (Schließen)

**ARGVUS Wetter** · `argvus weather` · `Super + Shift + W` · Jetzt · Nächste 24 Stunden · 7 Tage

- `argvus weather --gui` · Stündlich / Täglich · Tab Tabs · ←/→ Navigieren · R Neu laden · L Ort · U Temperatureinheit · Esc Schließen
- `argvus weather --tui` · Jetzt / Nächste 24 Stunden / 7 Tage · `Tab` / `← →` Tabs · `↑ ↓` Scrollen · `R` Aktualisieren · `L` Ort · `Esc` Schließen

Ort · `argvus weather-location`

**Aktionen** → **Temperatureinheit** · `Enter` · °C ↔ °F

## ARGVUS Passwortgenerator

**ARGVUS Passwortgenerator** · `argvus password-generator` · `Super + Shift + P` · Launcher → **ARGVUS Password Generator**

Control Center → Erscheinungsbild → Anwendungsstil → Anwendungsoberflächen → ARGVUS Password Generator · TUI (Standard) / GTK

- **Zufällig** · 8–100 zeichen · Ziffern · Sonderzeichen
- **Wörter** · 3–20 teile · Mit einem Großbuchstaben beginnen · Ganze Wörter verwenden
- **PIN** · 3–12

`↑` `↓` / `Tab` Navigieren · `←` `→` Passworttyp wählen / Zeichen / Teile · `Enter` / `Space` Umschalten

`C` **Passwort kopieren** · `R` **Neues Passwort generieren** · `Esc` Schließen

### ARGVUS Emoji / ARGVUS Clipboard

```sh
argvus emoji-picker --tui
argvus emoji-picker --gui
argvus clipboard --tui
argvus clipboard --gui
```

### ARGVUS Launcher (TUI)

```sh
argvus launcher --tui
argvus launcher --gui
```

### ARGVUS AI Agents / ARGVUS Removable Devices (TUI)

```sh
argvus ai-agents --tui
argvus-ai uninstall --tui
argvus removable-devices --tui
argvus removable-devices --tui devices
```

Enter öffnet den Agenten in einem eigenen Fenster und schließt die Auswahl.

### ARGVUS Calculator (TUI)

```sh
argvus calculator --tui
argvus calculator --gui
```

- `F2` · ⚙
- `F3` · Verlauf

### ARGVUS Snippets (TUI)

```sh
argvus snippets --tui
argvus snippets --gui
```

### ARGVUS Wallpapers (TUI)

```sh
argvus wallpapers --tui
argvus wallpapers --gui
```

Die Pfeiltasten bewegen die Auswahl; `/` oder Tippen startet die Suche; `Enter` wählt aus; `Tab` wechselt zwischen Suche und Raster; `Esc` leert die Suche, geht zurück und schließt dann.

### ARGVUS TUI

Die ARGVUS-TUI-Anwendungen öffnen sich in zentrierten, schwebenden Fenstern ohne Tabs. Bei aktivierter Transparenz und Unschärfe wird der Hintergrund des Launchers unscharf dargestellt.

**ARGVUS Emoji (TUI)** · 110 × 28 Zellen

`Enter` Einfügen · `Ctrl+C` Kopieren

Mit der Maus können Sie eine Kategorie, ein Emoji, dessen Stern oder eine Schaltfläche anklicken; das Mausrad scrollt die Liste.

## ARGVUS Capture

```text
argvus capture
argvus capture image [region|window|monitor|all] [--delay SECONDS] [--cursor] [--copy|--save|--annotate]
argvus capture video [toggle|stop|status] [region|window|monitor]
argvus capture text [region|window|monitor] [--lang LANGUAGE] [--stdout]
argvus capture history [--gui|--tui]
argvus capture video status --taskbar --follow
```

`argvus capture` öffnet die Überlagerung. Eine `region` öffnet die Überlagerung im passenden Modus. `window`, `monitor` und `all` wirken sofort: `image` nimmt das Bild auf, `video toggle` startet oder pausiert die Aufnahme, und `text` liest den Text. `video stop` speichert die Aufnahme. `video status` gibt eine Statuszeile aus, und `video status --taskbar --follow` überträgt den Status an die Taskleiste. `history` öffnet den Aufnahmeverlauf in der unter Erscheinungsbild gewählten Oberfläche, sofern nicht `--gui` oder `--tui` angegeben ist.

`--delay` akzeptiert `0`, `3`, `5` oder `10` Sekunden. `argvus capture --help` zeigt die Verwendung an. Tasten, Einstellungen und Dateien sind in [ARGVUS Capture](/docs/components/argvus-capture/) beschrieben.

## OCR · Tesseract

```text
argvus ocr
argvus ocr --active-window --stdout
argvus ocr --lang por
argvus ocr --region '0,0 800x600' --stdout
argvus ocr languages
argvus ocr languages --json
argvus ocr language por
```

Mit `--lang` und dem Modellcode wählen Sie die Sprache für eine einzelne Aufnahme. Die gespeicherte Auswahl bleibt erhalten.

`tesseract` · `tesseract-data-eng` · `tesseract-data-por` · `grim`

`argvus ocr` ohne `--active-window` oder `--region` fragt ARGVUS Capture nach dem Bereich. Der Bereich wird in ARGVUS Capture im Textmodus gewählt. `slurp` wird nicht verwendet.

## Orca · AT-SPI

```text
argvus accessibility reader
argvus accessibility reader start
argvus accessibility scale
argvus accessibility scale MONITOR VALUE
argvus accessibility contrast on
argvus accessibility contrast off
argvus accessibility motion on
argvus accessibility motion off
argvus accessibility motion
```

## Diktat · whisper.cpp


```text
argvus dictation language pt
argvus dictation toggle
argvus dictation stop
argvus dictation cancel
argvus dictation status
```

`auto` · `en` · `pt`

`argvus dictation model import FILE`

**Spracherkennung** · GTK / TUI. Die Ansicht für das Transkript lässt sich unter den Anwendungsschnittstellen auswählen. Die Aufnahmeanzeige bleibt in GTK.

- GTK · `Enter` Stoppen · `Esc` Abbrechen
- GTK / TUI · `Enter` Kopieren · `Esc` Schließen
  > Sie haben das Transkript noch nicht kopiert. Möchten Sie das Fenster wirklich schließen?

Das Mikrofon ist stummgeschaltet. Heben Sie die Stummschaltung auf, um das Diktat zu verwenden.

### Bedienungshilfen · `argvus-assistive-tools`

- Bildschirmleser (Orca) · `Super+Ctrl+S` · `argvus screen-reader toggle`
- Spracherkennung (Whisper) · `Super+Ctrl+D` · `argvus dictation toggle`

Wenn Orca läuft, wird es beim Wechsel der ARGVUS-Oberflächensprache automatisch neu gestartet.
