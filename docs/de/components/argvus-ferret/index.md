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

Die Eingabe bricht automatisch um und wächst auf bis zu sechs sichtbare Zeilen. Bei aktiver Planung steht Plan mode neben den Warnungen. Umschalt+Tab wechselt den Modus.

`?` → `Ctrl+T` · `F3` · `PgUp` / `PgDn` · `@path/to/file` · `Alt+M` (`/models`)

Die Modellauswahl öffnet sich unten. Ein Punkt kennzeichnet das aktuelle Modell. Die zweite Spalte zeigt verfügbare GGUF-Metadaten oder Ollama-Details.

Die Shell-Ausgabe erscheint eingeklappt unter dem Befehl. Ctrl+T klappt sie aus. Skill-Vorschläge verwenden AGENTS.md und das Skill-Verzeichnis des Projekts.

Der Chat zeigt formatiertes Markdown mit Syntaxhervorhebung für erkannte Codeblöcke. `Ctrl+O` kopiert das ursprüngliche Markdown einschließlich der Blockbegrenzungen und Sprachangaben.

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

Neue Sitzungen starten in Build. Plan liest Dateien und erstellt einen Markdown-Plan.

- Sitzungen (SQLite) — `$XDG_DATA_HOME/argvus/ferret/history.sqlite3` (`~/.local/share/argvus/ferret/history.sqlite3`).
- Verwaltete Modelle — `$XDG_DATA_HOME/argvus/ferret/models/`.
- Gemeinsame ARGVUS-Konfiguration — `~/.config/argvus/config/extensions.json` → `ferret.default_model`, `ferret.model_directory`, `ferret.inference`.

`$XDG_DATA_HOME/argvus/prompt` → `$XDG_DATA_HOME/argvus/ferret`.
