---
title: Erscheinung
description: Konfigurieren Sie die visuelle Sprache, die von ARGVUS-Komponenten geteilt wird.
---
Das Erscheinungssystem wendet einen Themenzustand auf Hyprland, GTK, Qt, Taskbar, Quickshell, Dunst, Hyprlock und ARGVUS-Anwendungen an.

## Themenfamilien

Die unten aufgeführten dreiundzwanzig Familien werden durch die aktuelle Themenlast definiert. Die Farbspalte ist die Standardfarbe für den aktiven Rand/die Akzentfarbe der Familie; Benutzer können eine andere gültige RGB-Akzentfarbe wählen.

| Familie | Standard-Hervorhebungsfarbe zurücksetzen | Basis-Hintergrund | Modi |
| --- | --- | --- | --- |
| Ein Dunkler | `#61AFEF` | `#282C34` | Klebrig, beabstandet |
| Dracula | `#BD93F9` | `#282A36` | Klebrig, beabstandet |
| ARGVUS Dunkel | `#3590bd` | `#111316` | Klebrig, beabstandet |
| Dunkles Silber | `#595959` | `#111316` | Klebrig, beabstandet |
| Dunkler Schiefer | `#7391a5` | `#2f3541` | Klebrig, beabstandet |
| Dunkles Universum | `#eeeeee` | `#000000` | Klebrig, beabstandet |
| ARGVUS Dark Gruvbox High | `#D79921` | `#282828` | Klebrig, beabstandet |
| ARGVUS Dunkle Gruvbox | `#D4BE98` | `#282828` | Klebrig, beabstandet |
| ARGVUS Licht | `#181818` | `#f7f7f7` | Klebrig, beabstandet |
| GitHub Light | `#0969DA` | `#FFFFFF` | Klebrig, beabstandet |
| Catppuccin Latte | `#1E66F5` | `#EFF1F5` | Klebrig, beabstandet |
| ARGVUS Light Gruvbox | `#458588` | `#FBF1C7` | Klebrig, beabstandet |
| Rosé-Kiefer | `#C4A7E7` | `#191724` | Klebrig, beabstandet |
| Tokio-Nacht | `#7AA2F7` | `#1A1B26` | Klebrig, beabstandet |
| Einsamkeit | `#798186` | `#101315` | Klebrig, beabstandet |
| Sonnenuntergang | `#E2BE8A` | `#0F0F0F` | Klebrig, beabstandet |
| Matrix | `#82FB9C` | `#0B0C16` | Klebrig, beabstandet |
| Monokai Dark | `#78DCE8` | `#2D2A2E` | Klebrig, beabstandet |
| Lady Mist | `#354B78` | `#131313` | Klebrig, beabstandet |
| Ein Licht | `#4078F2` | `#FAFAFA` | Klebrig, beabstandet |
| Everforest Licht | `#3A94C5` | `#FDF6E3` | Klebrig, beabstandet |
| Solarisiertes Licht | `#268BD2` | `#FDF6E3` | Klebrig, beabstandet |
| Nordlicht | `#5E81AC` | `#ECEFF4` | Klebrig, beabstandet |
| Aquarell | `#1A639C` | `#E9E3D3` | Klebrig, beabstandet |

Die im Tisch dargestellte Farbe ist der Wert, der in `config.json` geschrieben wird, wenn diese Familie ausgewählt wird oder wenn **Auf Standardthema zurücksetzen** verwendet wird. Ein manuell gewählter sechsstelliger RGB-Akzent gilt bis zum nächsten Themenwechsel, der ihn durch das Standardthema des gewählten Designs ersetzt.

**Sticky** ist das kompakte Layout: Kachel-Fenster verwenden kleine interne Abstände, die äußeren Abstände sind null und die Taskleiste sitzt nah am Bildschirmrand. **Spaced** fügt größere Abstände, abgerundete Ecken, Schatten und Ränder um die Taskleiste und die Shell-Oberflächen hinzu.

Terminal-Anwendungen wie Launcher, Emoji und Clipboard folgen derselben Regel: In Sticky sind die Panelecken eckig, in Spaced abgerundet, sofern die Fensterabrundung im Control Center nicht ausgeschaltet oder auf null gesetzt ist.

Vorhandene `float`-Layout-Werte und `-float`-Themen-IDs werden als alte Bezeichnungen für Spaced erkannt. Neue Layout-Werte und aufgelöste Themen-IDs verwenden `spaced` und `-spaced`.

Der Modus ändert die Geometrie und Oberflächenbehandlung; er erstellt keine sechste Farbenfamilie. Siehe [Themes](/docs/user-guide/appearance/) für die Auswahl und [Desktop](/docs/user-guide/desktop/) für Taskleisten- und Fensterplatzierung.

- [Themen](/docs/user-guide/appearance/)
- [Hintergründe](/docs/argvus-appearance/wallpapers/)
- [Schriften und Symbole](/docs/argvus-appearance/fonts-and-icons/)
- [Effekte](/docs/argvus-appearance/effects/)

Das Kontrollzentrum zeigt die benutzerseitigen Einstellungen an. Die Implementierung wird von `argvus-appearance`, `argvus-session`, den Shell-Komponenten und den Asset-Paketen geteilt. Siehe [Darstellungsarchitektur](/docs/developer-guide/subsystems/appearance-and-themes/).

## Fensterwackeln

Öffnen Sie **Desktop & Eingabe → Hyprland → Animationen → Fenster** und verwenden Sie die
**Wackeln**-Steuerelemente. Suchen Sie nach `wobble`, oder öffnen Sie die Seite direkt:

```sh
argvus control-center hyprland animations windows
```
Wackeln ist standardmäßig deaktiviert. Seine ARGVUS-Standardeinstellungen sind Steifigkeit `100`, Dämpfung `10`, Masse `1`, Intensität `1` und Mesh-Auflösung `8`. Steifigkeit und Masse akzeptieren `0.0001–1000`, Dämpfung `0–1000`, Intensität `0–2`, und Mesh eine Ganzzahl `2–32`. Eine höhere Mesh-Auflösung erhöht die Rendering-Kosten. Verwenden Sie die Pfeiltasten, um Werte anzupassen, oder Enter, um sie einzugeben. **Wackel-Standardeinstellungen wiederherstellen** ändert den Entwurf; **Anwenden** speichert alle ausstehenden Animationsbearbeitungen und lädt Hyprland einmal neu, ohne die Sitzung neu zu starten. Zurück innerhalb der Animationen zu gehen, behält den gemeinsamen Entwurf bei.

Der globale Animationsschalter unterdrückt das Wackeln, während die individuellen Einstellungen beibehalten werden. Die kanonischen Werte befinden sich unter `effects.wobble_*` im ARGVUS-Zustand; `hypr/state.lua` wird generiert und darf nicht manuell bearbeitet werden.

Dies erfordert Hyprland **0.57.0 oder neuer**, vorgeschrieben durch die Paketabhängigkeit von `argvus-hyprland`. Version 0.56 wird für diese Konfiguration nicht unterstützt. Das Intensitätsmaximum folgt dem [veröffentlichten 0.57.0 Quellcode ](https://github.com/hyprwm/Hyprland/blob/v0.57.0/src/config/values/ConfigValues.cpp), der es auf `2` begrenzt, auch wenn neuere Dokumentationen möglicherweise `3` aufführen.

## Visuelle Theme-Auswahl

Öffne **ARGVUS Theme Selector** (`argvus theme-selector`), `argvus theme-switch` ohne Argumente oder `SUPER + Shift + T`. Das unabhängige GTK-Overlay zeigt auf dem aktiven Monitor das Suchfeld mit Fokus sowie eine große Vorschau und benachbarte Karten. Suche oder filtere Alle/Dunkel/Hell; navigiere mit Pfeilen, Mausrad oder Seitenkarten. Eingabe oder Theme anwenden bestätigt; Escape oder Schließen bricht ab. Das Durchblättern verändert den Desktop nicht. System- und Benutzerthemes nutzen den vorhandenen Katalog. Ein gültiges `preview`-Bild hat Vorrang; sonst entsteht aus Hintergrundbild und Palette eine illustrative Vorschau ohne exakte Anwendungsanpassungen. Die bestehende Transaktion erhält Sticky/Spaced. Fehler erlauben einen neuen Versuch. JXL-Miniaturen benötigen `djxl` aus `libjxl`; der XDG-Cache enthält `argvus/theme-selector/v2`.

Das Suchfeld unterstützt Akzente der aktiven Tastaturbelegung. Bei fokussierter Suche blättern die linke und rechte Pfeiltaste durch die gefilterten Ergebnisse.

Beim Öffnen des Selektors liegt der anfängliche Fokus auf der Karussellnavigation. Mit `/` erhält oder verlässt die Suche den Fokus; bei fokussierter Suche filtert die Eingabe die Themes. **Benutzerdefiniert** zeigt vom Benutzer installierte Themes, **Dunkel** und **Hell** die Systemthemes der jeweiligen Kategorie. Die Suchzeile ist so breit wie die zentrale Vorschau. Sticky verwendet überall gerade Ecken, Spaced behält abgerundete Ecken. Die kompakte Monospace-Optik passt zu den ARGVUS-Desktopwerkzeugen.

Während der Anwendung wird die zentrale Vorschau abgedunkelt und zeigt einen Ladeindikator. Der Suchfokus verwendet die aktive Akzentfarbe; der Filter hat einen einzelnen Rahmen.

**ARGVUS Layout Mode** (`argvus layout-mode-menu`) (SUPER + Shift + M). Wählen Sie Layoutmodus, Fensteranordnung und Position der Taskleiste. **Tab**: Sticky / Spaced ⇄ Tile / Floating · Top / Bottom. **↑ / ↓ / ← / →**: Auswählen. **Enter**: Anwenden. **Esc**: Schließen. Beim Anwenden eines Layouts bleibt das aktuelle Hintergrundbild erhalten.

Nicht ausgewählte Karten haben 40 % Deckkraft; Untermodusvorschauen sind 75 % so groß wie die Hauptvorschauen.

Die Auswahlfenster zeigen den Fortschritt ohne Ladebildschirm der Sitzung. Moduswechsel bereiten die endgültige Taskleistenposition vor dem Neuladen vor; notwendige Neustarts werden in einer systemd-Transaktion gebündelt.
