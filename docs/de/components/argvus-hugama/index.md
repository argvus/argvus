# ARGVUS Hugama

ARGVUS Hugama bietet lokalen Chat mit GGUF- und Ollama-Modellen. Das optionale Paket `argvus-ai` schaltet die Anwendung im Launcher und KI-Menü frei.

```bash
argvus hugama
argvus hugama --workspace /path/to/project
```

```text
/models
```

`Enter` senden · `Shift+Enter` Zeilenumbruch · `F2` Befehle und Warnungen · `?` Tastenkürzel · `← / /resume` Unterhaltungen.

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
