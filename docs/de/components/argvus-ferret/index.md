# ARGVUS Ferret

ARGVUS Ferret bietet lokalen Chat mit GGUF- und Ollama-Modellen. Das optionale Paket `argvus-ai` schaltet die Anwendung im Launcher und KI-Menü frei.

```bash
argvus ferret
argvus ferret --workspace /path/to/project
```

```text
/models
```

`Enter` senden · `Shift+Enter` Zeilenumbruch · `F2` Warnungen · `?` Tastenkürzel · `← / /resume` Unterhaltungen.

Jeder Start öffnet einen neuen Chat. Mit `/sessions` lässt sich ein Chat fortsetzen. Enter bestätigt den Verzeichniswechsel, Esc bricht ab.

- Arbeitsverzeichnis — `/cd ../` · `!pwd`
- Chat löschen — `/sessions` → `Ctrl+D` → `Ctrl+D`
- Eingabeverlauf — `↑` / `↓`
- Leeren / Beenden — `Ctrl+C` / `Ctrl+C Ctrl+C`
- `.agents/skills/example/SKILL.md` → `$example`

Mit `/` lassen sich Befehle filtern und mit Tab vervollständigen. Befehle wie `!pwd` laufen in der lokalen Shell. Die Ausgabe (bis zu 32 KiB) wird im Chat gespeichert und mit der nächsten Nachricht als Kontext gesendet. Esc bricht den Befehl ab.

Die Eingabe bricht automatisch um und wächst auf bis zu sechs sichtbare Zeilen. Neben den Warnungen steht der aktuelle Modus (Chat, Plan oder Build). Umschalt+Tab wechselt reihum, `/chat`, `/plan` und `/build` wählen einen Modus direkt.

`?` → `Ctrl+T` · `F3` · `PgUp` / `PgDn` · `@path/to/file` · `Alt+M` (`/models`)

Die Modellauswahl öffnet sich unten. Ein Punkt kennzeichnet das aktuelle Modell. Die zweite Spalte zeigt verfügbare GGUF-Metadaten oder Ollama-Details.

Die Shell-Ausgabe erscheint eingeklappt unter dem Befehl. Ctrl+T klappt sie aus. Skill-Vorschläge verwenden AGENTS.md und das Skill-Verzeichnis des Projekts.

Der Chat zeigt formatiertes Markdown mit Syntaxhervorhebung für erkannte Codeblöcke. Blockbegrenzungen und Überschriftenzeichen bleiben sichtbar. `Ctrl+O` kopiert das ursprüngliche Markdown einschließlich der Blockbegrenzungen und Sprachangaben.

Plan kann Projektdateien lesen. F6 setzt den Vorschlag in Build um und erlaubt das Erstellen und Bearbeiten von Dateien. Ctrl+T zeigt die Ergebnisse.

Datei löschen / Geänderte Datei überschreiben → `F6` Zulassen · `F7` Ablehnen.

`/sessions` · Sitzungsdetails · ↑/↓ · Enter · Esc · n · Ctrl+D ×2.

`F2` — Warnungen. k Behalten · Esc Verwerfen · Ctrl+O Kopieren.

`/permissions` — Berechtigungen

- **Nachfragen** — Netzwerk und externe Zugriffe bestätigen.
- **Automatisch** — Eine vordefinierte Netzabfrage zulassen.
- **Vollzugriff** — Build-Werkzeuge ohne Rückfrage ausführen.
- **Nur lesen** — Dateiänderungen bestätigen.

Bei Dateiänderungen erscheinen nur die Aktion und der Dateipfad.

## Sitzungen und Einstellungen

Neue Unterhaltungen starten in Chat. Chat sendet nur Ihre Nachrichten und die von Ihnen gesetzten Werte, wie `llama-cli` und `ollama run`: ohne Werkzeuge und ohne Anweisungen von Ferret. Plan liest Dateien und erstellt einen Markdown-Plan, Build kann Dateien ändern. Jede Unterhaltung behält ihren Modus; ältere Unterhaltungen öffnen in Chat. `/regen` wiederholt die letzte Antwort, `/clear` beginnt eine neue Unterhaltung.

- Sitzungen (SQLite) — `$XDG_DATA_HOME/argvus/ferret/history.sqlite3` (`~/.local/share/argvus/ferret/history.sqlite3`).
- Verwaltete Modelle — `$XDG_DATA_HOME/argvus/ferret/models/`.
- Gemeinsame ARGVUS-Konfiguration — `~/.config/argvus/config/extensions.json` → `ferret.default_model`, `ferret.model_directory`, `ferret.inference`, `ferret.models`.

`$XDG_DATA_HOME/argvus/prompt` → `$XDG_DATA_HOME/argvus/ferret`.

## Inferenzeinstellungen

`Alt+S`, `/settings` oder `/set` ohne Argumente öffnet die Einstellungen. Nicht gesetzte Werte verwenden die Vorgaben des Modells und der Laufzeit, wie bei `llama-cli` und `ollama run`. Ferret setzt nur den Kontext, standardmäßig 4096 Token.

- `/set -c=2048 -t=4 -ngl=4 --temp=0.7` setzt Werte mit llama.cpp-Flags oder langen Namen wie `context=2048`. `/set reset --temp` und `/set reset all` entfernen sie. Bei einem Ollama-Modell setzen `-c`, `-t` und `-ngl` die Werte `num_ctx`, `num_thread` und `num_gpu`.
- Die Ansicht zeigt jeden Wert mit Flag und Herkunft. `Tab` wechselt zwischen globalen Werten und den Werten des aktuellen Modells. `Ctrl+S` speichert, `Ctrl+O` kopiert den entsprechenden `llama-server`-Befehl oder die Ollama-Optionen.
- Eine geänderte Startoption startet `llama-server` mit der nächsten Nachricht neu. `extra_args` übergibt weitere `llama-server`-Flags, ausgenommen Flags, die das Netzwerk öffnen oder das Modell ersetzen.
- Nach jeder Antwort zeigt die Statuszeile `[ Prompt: … t/s | Generation: … t/s ]` und den belegten Kontext.
- Die positionsbasierte Form `/set Vulkan0 3 4 2048 0.7 512 0.95 40 1.1 -` funktioniert weiterhin, ist aber veraltet. Gespeicherte Einstellungen werden beim nächsten Start umgewandelt; Standardwerte werden nicht mehr gesendet.
