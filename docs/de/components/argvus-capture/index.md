---
title: ARGVUS Capture
description: Bildschirmfotos, Bildschirmaufnahmen, Textlesen und QR-Codes, angeheftete Bilder und der Aufnahmeverlauf, alles über Tastatur oder Maus.
---

ARGVUS Capture macht Bilder des Bildschirms und nimmt den Bildschirm auf. Außerdem liest es Text und QR-Codes aus einem Bild. Es ersetzt das frühere Skript `hyprshot`. Es funktioniert für einen Bereich, ein Fenster, einen Monitor oder alle Monitore.

Öffnen Sie es mit **Print**, oder führen Sie aus:

```sh
argvus capture                 # open the overlay in Image mode
argvus capture image window    # take the focused window now
argvus capture video toggle    # start or pause the recording of the focused monitor
argvus capture text region     # select a region and read its text
argvus capture history --gui   # open the history as a window
```

Die Überlagerung deckt den Bildschirm ab. Wählen Sie einen Modus und einen Umfang, und drücken Sie dann **Enter** oder doppelklicken Sie auf die Auswahl.

## Befehle

```text
argvus capture
argvus capture image [region|window|monitor|all] [--delay SECONDS] [--cursor] [--copy|--save|--annotate]
argvus capture video [toggle|stop|status] [region|window|monitor]
argvus capture text [region|window|monitor] [--lang LANGUAGE] [--stdout]
argvus capture history [--gui|--tui]
```

- `image` ohne Umfang oder mit `region` öffnet die Überlagerung. Mit `window`, `monitor` oder `all` wird sofort aufgenommen.
- `--delay` akzeptiert `0`, `3`, `5` oder `10` Sekunden. Vorher wird ein Countdown angezeigt.
- `--cursor` nimmt den Mauszeiger in das Bild auf.
- `--copy`, `--save` und `--annotate` wählen die Aktion nur für diese Aufnahme. Ohne sie wird eine sofortige Aufnahme (`window`, `monitor` oder `all`) gespeichert und kopiert. Ein Bereich in der Überlagerung verwendet die Aktion aus den Einstellungen.
- `video toggle` ohne Umfang nimmt den fokussierten Monitor auf. `video region` öffnet die Überlagerung im Videomodus. `video window` nimmt das fokussierte Fenster auf. `all` ist für Aufnahmen nicht verfügbar.
- `video stop` beendet die Aufnahme und speichert die Datei.
- `video status` gibt eine Statuszeile aus. `video status --taskbar --follow` gibt bei jeder Statusänderung eine JSON-Zeile aus. Die Taskleiste verwendet diese Form.
- `text` liest den Text des gewählten Bereichs. `--lang` akzeptiert einen Sprachcode, zum Beispiel `por`. `--stdout` gibt den Text aus, statt ihn anzuzeigen.
- `history` listet die Aufnahmen auf. Ihre Oberfläche folgt der Einstellung unter Erscheinungsbild. Siehe [Verlauf](#verlauf).

`argvus capture --help` zeigt die Verwendung an.

## Tastenkürzel

Die Standardkürzel sind unter [Tastenkürzel](/docs/argvus-hyprland/keyboard-shortcuts/) aufgeführt.

| Kürzel | Aktion |
| --- | --- |
| `Print` | ARGVUS Capture öffnen |
| `SHIFT + Print` | Den Aufnahmeverlauf öffnen (`argvus capture history`) |
| `SUPER + Print` | Das fokussierte Fenster aufnehmen (ohne Klick) |
| `SUPER + Shift + Print` | Den fokussierten Monitor aufnehmen |
| `SUPER + Ctrl + Print` | Text lesen (`argvus ocr`, siehe [Text und QR-Codes](#text-und-qr-codes)) |
| `SUPER + G` | Bildschirmaufnahme starten, pausieren oder fortsetzen |
| `SUPER + Shift + G` | Aufnahme beenden und speichern |

## Tasten in der Überlagerung

Jede Taste funktioniert in den angegebenen Modi. Eine Taste, die für einen Modus nicht aufgeführt ist, tut in diesem Modus nichts.

| Taste | Aktion | Modi |
| --- | --- | --- |
| `1` | Bildmodus | Alle |
| `2` | Videomodus | Alle |
| `3` | Textmodus | Alle |
| `R` | Bereich | Alle |
| `W` | Fenster | Alle |
| `M` | Monitor | Alle |
| `A` | Alle Monitore | Bild |
| `D` | Verzögerung: wechselt zwischen 0, 3, 5 und 10 Sekunden | Alle |
| `K` | Mauszeiger einschließen | Bild |
| `O` | Systemton in der Aufnahme | Video |
| `N` | Mikrofon in der Aufnahme | Video |
| `L` | Sprache für Text | Text |
| `C` | Bild kopieren | Bild |
| `S` | Bild speichern und kopieren | Bild |
| `E` | Mit Anmerkungen versehen | Bild |
| `T` | Text extrahieren | Bild |
| `Q` | QR-Code lesen | Bild, Text |
| `P` | Bild auf dem Bildschirm anheften | Bild |
| `H` | Verlauf öffnen | Alle |
| `?` oder `F1` | Hilfe anzeigen | Alle |
| `Esc` | Zurückgehen | Alle |
| `Enter` | Die Hauptaktion des Modus ausführen | Alle |
| Pfeiltasten | Fadenkreuz, Auswahl oder Ziel bewegen | Alle |
| `Strg` + Pfeiltasten | Um einen Pixel bewegen | Alle |
| `Umschalt` + Pfeiltasten | Auswahl in der Größe ändern | Alle |
| `Leertaste` | Erste Ecke setzen, dann die zweite | Alle |
| `Tab` | Nächstes Fenster, nächster Monitor oder nächstes Steuerelement | Alle |

Buchstaben funktionieren in Groß- oder Kleinschreibung. Ist **Nach der Auswahl eines Bereichs** auf **Auf eine Aktionstaste warten** gesetzt, drücken Sie nach der Auswahl eines Bereichs eine der Aktionstasten (`C`, `S`, `E`, `T`, `Q` oder `P`). Im Textmodus liest `Enter` den Text. Im Videomodus startet `Enter` die Aufnahme.

## Maus

Die Maus erledigt dieselbe Arbeit wie die Tastatur.

- Bewegen Sie den Mauszeiger, um ein Fenster oder einen Monitor hervorzuheben.
- Ziehen Sie, um einen Bereich auszuwählen. Ziehen Sie innerhalb einer Auswahl, um sie zu verschieben, oder ziehen Sie an ihren Rändern, um sie zu vergrößern oder zu verkleinern.
- Doppelklicken Sie, um den markierten Bereich zu bestätigen.
- Klicken Sie mit der rechten Maustaste, um zurückzugehen.

## Bilder

- **Kopieren** legt das Bild in die Zwischenablage.
- **Speichern und kopieren** speichert eine PNG-Datei und kopiert sie. Kann die Datei nicht gespeichert werden, bleibt das Bild in der Zwischenablage, und eine Meldung weist darauf hin.
- **Mit Anmerkungen versehen** speichert das Bild und öffnet es im Anmerkungseditor (`satty`). Die Originaldatei bleibt unverändert. Die annotierte Kopie wird daneben gespeichert, mit `- annotated` im Namen.
- **Text extrahieren** und **QR-Code lesen** werden weiter unten beschrieben.
- **Anheften** speichert das Bild und zeigt es in einem kleinen Fenster über den anderen Fenstern an. Siehe [Anheften](#anheften).
- **Verzögerung** wartet vor der Aufnahme mit einem Countdown. Wird ARGVUS Capture während des Countdowns erneut gestartet, wird er abgebrochen. Ein Klick auf den Countdown bricht ihn ebenfalls ab.

Auf jedes gespeicherte Bild folgt eine Benachrichtigung. Sie bietet **Öffnen**, **Ordner öffnen** und **Mit Anmerkungen versehen** an.

## Aufnahme

- Drücken Sie `2`, um den Videomodus zu öffnen. Wählen Sie einen Bereich und drücken Sie **Enter**. Ein dünner Rahmen markiert den aufgenommenen Bereich.
- **SUPER + G** nimmt den fokussierten Monitor auf. Drücken Sie erneut, um zu pausieren, und noch einmal, um fortzusetzen.
- **SUPER + Shift + G** beendet die Aufnahme und speichert die Datei. Danach erscheint eine Benachrichtigung mit **Öffnen** und **Ordner öffnen**.
- Aufnahmen werden mit `gpu-screen-recorder` geschrieben. Sie laufen weiter, wenn der Befehl, der sie gestartet hat, beendet wird.
- Systemton und Mikrofon werden in einer einzigen Audiospur gemischt. Schalten Sie sie mit `O` und `N` in der Überlagerung oder in den Einstellungen ein oder aus.

**Bekannte Einschränkung:** Eine Fensteraufnahme zeichnet den Ort auf, an dem sich das Fenster befindet. Sie folgt dem Fenster nicht, wenn es verschoben wird.

Die Anzeige in der Taskleiste zeigt den Aufnahmestatus. Ihr Tooltip zeigt außerdem an, wenn das Mikrofon aufgenommen wird.

## Text und QR-Codes

- **Text** benötigt das optionale Paket `argvus-assistive-tools` und mindestens eine Tesseract-Sprache. Ohne sie zeigt die Überlagerung an: „Install argvus-assistive-tools and a Tesseract language to extract text“.
- Ohne `--stdout` wird der Text von `argvus ocr` angezeigt. Mit `--stdout` wird er ausgegeben.
- Drücken Sie `L` im Textmodus oder verwenden Sie `--lang`, um für eine einzelne Aufnahme eine andere installierte Sprache zu wählen. Die gespeicherte Sprache ändert sich nicht.
- **SUPER + Ctrl + Print** führt `argvus ocr` aus. Die Bereichsauswahl öffnet ARGVUS Capture im Textmodus. Das Kürzel wird nur angelegt, wenn die Assistive-Tools installiert sind.
- **QR-Codes:** `Q` liest die Codes im Bild. Die Codes werden als Text in einem Fenster angezeigt. Sie werden nie geöffnet, weil ein Code jede beliebige Adresse enthalten kann. Wird kein Code gefunden, meldet eine Benachrichtigung dies.

## Anheften

Ein angeheftetes Bild ist ein normales Fenster mit eigener Klasse. Hyprland macht es schwebend und fixiert es, daher funktionieren die üblichen Fensterkürzel auch damit.

Im angehefteten Fenster:

| Taste | Aktion |
| --- | --- |
| Pfeiltasten | Bild verschieben |
| `+` oder `-` | Vergrößern oder verkleinern |
| `C` | Bild kopieren |
| `E` | Bild mit Anmerkungen versehen |
| `Esc` oder `Q` | Angeheftetes Fenster schließen |

## Verlauf

`argvus capture history` listet die Bilder und Aufnahmen aus den beiden Ordnern auf, neueste zuerst. Mit **SHIFT + Print** öffnen Sie den Verlauf direkt. Ihre Oberfläche legen Sie unter Control Center → Erscheinungsbild → Anwendungsstil → Anwendungsoberflächen → **ARGVUS Capture** fest.

- **Grafisch** öffnet ein Fenster.
- **Terminal** (Standard) öffnet ein Terminalfenster.

Der Verlauf zeigt nur Bilder und Aufnahmen, die direkt in den beiden Aufnahmeordnern liegen. Unterordner und andere Ordner werden nicht aufgelistet. Ändern Sie einen Ordner in den Einstellungen, bleiben ältere Aufnahmen auf dem Datenträger, werden aber nicht mehr aufgelistet.

Die Tasten sind in beiden Oberflächen gleich:

| Taste | Aktion | Gilt für |
| --- | --- | --- |
| `1` | Alle zeigen | Alle |
| `2` | Nur Bilder zeigen | Alle |
| `3` | Nur Aufnahmen zeigen | Alle |
| `/` | Suchen nach Name oder Datum (nur Tag, `JJJJ-MM-TT`) | Alle |
| `N` | Neue Aufnahme; der Verlauf schließt sich vorher | Alle |
| `Enter` | Datei in der Standardanwendung öffnen | Bilder und Aufnahmen |
| `F` | Ihren Ordner öffnen | Bilder und Aufnahmen |
| `C` | Bild kopieren | Nur Bilder |
| `E` | Bild mit Anmerkungen versehen | Nur Bilder |
| `P` | Bild auf dem Bildschirm anheften | Nur Bilder |
| `Entf` | Datei nach Bestätigung in den Papierkorb verschieben | Bilder und Aufnahmen |
| `Esc` | Suche leeren; ein zweites Mal Verlauf schließen | Alle |

- Die Suche verlangt, dass jedes Wort passt. Eine Pfeiltaste bringt Sie zurück zur Liste, und die Suche bleibt erhalten.
- `Enter` öffnet ein Bild in der Standardanwendung für Bilder und eine Aufnahme in der Standardanwendung für Videos. Diese Anwendungen legen Sie unter Control Center → Standard-Apps fest.
- Im Terminal bleibt der Verlauf nach `Enter` oder `F` geöffnet. Die Anwendung öffnet sich als schwebendes Fenster davor. Die grafische Oberfläche liegt über allen Fenstern und schließt sich, sobald eine Datei geöffnet wird.
- Mit der Maus lassen sich Filter, Suche und Tastenhinweise anklicken. Im Terminal wählt ein Klick eine Zeile aus, und ein Klick auf die gewählte Zeile öffnet sie. Das Mausrad bewegt die Auswahl. Grafisch öffnet ein Doppelklick die Datei.

`C`, `E` und `P` tun bei einer Aufnahme nichts, und der Verlauf zeigt eine Meldung. **Entf** fragt in beiden Oberflächen nach einer Bestätigung. Im Fenster bricht **Esc** zuerst die Bestätigung ab. Im Terminal bewegen die Pfeiltasten, `Bild auf`, `Bild ab`, `Pos1` und `Ende` die Liste.

## Einstellungen

Die Einstellungen finden Sie unter **Control Center → Tools und Diagnose → Capture**, oder führen Sie `argvus control-center capture` aus. Die Seite hat zwei Gruppen: **Bilder** und **Aufnahmen**. Jede Änderung wird sofort gespeichert. Sie werden in der Konfiguration unter `/extensions/capture` abgelegt.

| Bezeichnung auf der Seite | Gespeicherter Schlüssel | Standard | Auswahl (gespeicherter Wert) |
| --- | --- | --- | --- |
| Nach der Auswahl eines Bereichs | `region_action` | Mit Anmerkungen versehen | Mit Anmerkungen versehen (`annotate`), Speichern und kopieren (`save`), Kopieren (`copy`), Auf eine Aktionstaste warten (`ask`) |
| Mauszeiger in Bilder aufnehmen | `show_cursor` | Aus | Ein (`true`), Aus (`false`) |
| Verzögerung | `delay` | Keine Verzögerung | Keine Verzögerung (`0`), 3, 5 oder 10 Sekunden (`3`, `5`, `10`) |
| Ordner für Bilder | `image_directory` | Ordner Bilder → `Screenshots` | Absoluter Pfad oder `~/...` |
| Bildrate | `video_fps` | 60 | `30`, `60` |
| Dateiformat | `video_format` | MKV | `mkv`, `mp4` |
| Systemton aufnehmen | `system_audio` | Ein | `true`, `false` |
| Mikrofon aufnehmen | `microphone` | Wenn es nicht stummgeschaltet ist | Wenn es nicht stummgeschaltet ist (`auto`), Immer (`on`), Nie (`off`) |
| Ordner für Aufnahmen | `video_directory` | Ordner Videos → `Screen recordings` | Absoluter Pfad oder `~/...` |

- **Wenn es nicht stummgeschaltet ist** nimmt das Mikrofon auf, wenn ein Standardeingang vorhanden und nicht stummgeschaltet ist. **Immer** nimmt es auf, wenn ein Standardeingang vorhanden ist. **Nie** nimmt es nicht auf.
- Eine leere oder relative Ordnereinstellung wird ignoriert, und der Standardordner wird verwendet.
- Ein ungültiger Wert fällt auf seinen Standard zurück. Die übrigen Einstellungen bleiben wirksam.
- Eine Ordnereinstellung ändert nur, wohin neue Dateien geschrieben werden. Vorhandene Dateien werden nicht verschoben.

## Dateien und Ordner

Ohne gewählten Ordner landen die Dateien in den XDG-Benutzerordnern:

| Art | Ordner (englischer Name) | Dateiname |
| --- | --- | --- |
| Bild | `Pictures/Screenshots` | `Screenshot 2026-12-26_13-00-00.png` |
| Annotiertes Bild | Gleicher Ordner | `Screenshot 2026-12-26_13-00-00 - annotated.png` |
| Aufnahme | `Videos/Screen recordings` | `Screen recording 2026-12-26_13-00-00.mkv` (oder `.mp4`) |

- Die Ordnernamen stammen aus den Übersetzungen und werden hier auf Englisch angezeigt. Fehlt ein Ordner, wird er angelegt.
- Eine Datei wird nie ersetzt. Ein bereits verwendeter Name erhält eine Nummer, zum Beispiel `Screenshot 2026-12-26_13-00-00 (2).png`.
- Die Datei erscheint erst, wenn sie vollständig ist.
- Der Aufnahmestatus wird im Cache unter `$XDG_CACHE_HOME/argvus/hypr` (oder `~/.cache/argvus/hypr`) gespeichert. Die Taskleiste liest ihn. Bearbeiten Sie diese Dateien nicht.

## Kompatibilität mit hypr-screenshot

`argvus hypr-screenshot` funktioniert weiterhin. Es ruft `argvus capture` auf:

| Alte Option | Jetzt |
| --- | --- |
| `--image-region` | `argvus capture image region` |
| `--image-window` | `argvus capture image window` |
| `--image-full` | `argvus capture image monitor` |
| `--video-full` | `argvus capture video toggle` |
| `--video-full-stop` | `argvus capture video stop` |
| `--video-full-status` | `argvus capture video status` |
| `status --taskbar --follow` | `argvus capture video status --taskbar --follow` |

Eine Kopie von `hypr-screenshot.sh` in Ihrer Benutzerkonfiguration ersetzt nur diesen Aufrufweg. Die Standardkürzel und die Taskleiste verwenden diese Kopie nicht. Sie rufen `argvus capture` direkt auf.

## Pakete

ARGVUS Capture verwendet diese Programme:

- `grim` nimmt die Bilder auf.
- `satty` bearbeitet die Anmerkungen.
- `gpu-screen-recorder` nimmt den Bildschirm auf.
- `wl-clipboard` (`wl-copy`) füllt die Zwischenablage.
- `xdg-user-dirs` stellt die Ordner für Bilder und Aufnahmen bereit.
- `libnotify` (`notify-send`) zeigt die Benachrichtigungen an.
- `libpulse` (`pactl`) prüft das Mikrofon.

Das Paket `argvus` hängt von `grim`, `satty`, `gpu-screen-recorder`, `xdg-user-dirs`, `libnotify` und `libpulse` ab. Das Paket `argvus-desktop` hängt von `wl-clipboard` ab. `argvus-assistive-tools` ist optional und nur für das Textlesen erforderlich.

## Fehlerbehebung

- **Die Überlagerung öffnet sich nicht oder zeigt einen Fehler zum Layer-Shell an.** ARGVUS Capture benötigt einen Compositor mit Layer-Shell-Unterstützung. Hyprland bietet sie.
- **Es wird kein Bild aufgenommen.** Prüfen Sie, ob `grim` installiert ist und Hyprland läuft.
- **Mit Anmerkungen versehen tut nichts.** Prüfen Sie, ob `satty` installiert ist.
- **Das Textlesen verlangt, argvus-assistive-tools zu installieren.** Installieren Sie das optionale Paket und eine Tesseract-Sprache. Führen Sie danach `argvus ocr languages` aus, um die installierten Sprachen aufzulisten.
- **Eine Aufnahme startet nicht.** Der Recorder muss seine Datei innerhalb von 10 Sekunden öffnen. Wird der Bildschirm vom Prozessor gezeichnet (Software-Rendering, etwa `llvmpipe`), zeigt ARGVUS an, dass die Aufnahme eine GPU benötigt. Das ist typisch für eine virtuelle Maschine ohne 3D-Beschleunigung: Aktivieren Sie die 3D-Beschleunigung in den Einstellungen der virtuellen Maschine. Prüfen Sie, ob `gpu-screen-recorder` installiert ist, und führen Sie `argvus capture video status` aus, um den Status zu sehen.
- **Eine Aufnahme meldet, dass sie nicht gespeichert wurde.** Prüfen Sie den freien Speicherplatz des Ordners. Das Beenden einer langen Aufnahme kann bis zu zwei Minuten dauern.
- **Das Mikrofon wird nicht aufgenommen.** Prüfen Sie **Mikrofon aufnehmen** in den Einstellungen. Bei **Wenn es nicht stummgeschaltet ist** muss der Standardeingang vorhanden und darf nicht stummgeschaltet sein. Prüfen Sie den Tooltip der Taskleiste.
- **Ein angeheftetes Bild schließt sich nicht.** Klicken Sie auf das angeheftete Fenster und drücken Sie **Esc** oder **Q**.
- **Eine Einstellung wird nicht übernommen.** Der Wert ist möglicherweise ungültig. Ein ungültiger Wert fällt auf seinen Standard zurück. Setzen Sie die Einstellung im Control Center erneut.

## Siehe auch

- [Tastenkürzel](/docs/argvus-hyprland/keyboard-shortcuts/)
- [Taskleiste](/docs/argvus-shell/taskbar/)
- [Befehlszeile](/docs/reference/command-line/)
- [Control Center](/docs/components/argvus-control-center/)
