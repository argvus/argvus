# ARGVUS Ferret

Wenn ARGVUS Ferret in `argvus-ai` verfügbar ist, steht es im KI-Agentenmenü an erster Stelle.

ARGVUS Ferret ist eine Chat-Anwendung im Terminal für lokale Sprachmodelle. Sie führt GGUF-Modelle mit llama.cpp und in Ollama installierte Modelle aus. Die Inferenz bleibt auf Ihrem Rechner: Ferret spricht mit den Laufzeiten nur über die Loopback-Schnittstelle und lehnt Cloud-Modelle von Ollama ab.

```bash
argvus ferret
argvus ferret --workspace /path/to/project
argvus ferret --help
argvus ferret -p "Prüfe die nicht committeten Änderungen" --agent reviewer --permission read-only
```

`--workspace` öffnet Ferret mit einem Projektverzeichnis, das Plan und Build lesen und ändern können. Wird Ferret außerhalb eines Terminals gestartet, etwa aus dem Launcher, öffnet es sich in einem Terminalfenster.

## Pakete

| Paket | Erforderlich | Liefert |
|---|---|---|
| `argvus` | Ja | Den Befehl `argvus ferret`. Hängt von `llama-cpp`, `ollama` ab Version 0.40 und `bubblewrap` ab. |
| `argvus-ai` | Ja | Schaltet Ferret frei und fügt es dem Launcher und dem KI-Menü hinzu. Ohne das Paket bricht `argvus ferret` ab und zeigt, wie es installiert wird. |
| `llama-cpp` | Ja | `llama-server`, der GGUF-Modelle ausführt, und `llama-cli`. |
| `ggml` | Ja | Die Tensorbibliothek von llama.cpp mit dem CPU-Backend. Wird mit `llama-cpp` installiert. |
| `ollama` | Ja | Die Ollama-Laufzeit und den Befehl `ollama`. |
| `bubblewrap` | Ja | Die Sandbox für Befehle, die Build ausführt. |

```bash
sudo pacman -S --needed argvus-ai llama-cpp ollama
```

Ohne GPU-Backend laufen beide Laufzeiten auf der CPU. Beim Entfernen von `argvus-ai` bleiben Unterhaltungen und Modelle erhalten.

## GPU-Beschleunigung

### llama.cpp mit Vulkan

Vulkan funktioniert mit GPUs von AMD, Intel und NVIDIA. Installieren Sie das Vulkan-Backend von llama.cpp, den Vulkan-Loader und den Treiber Ihrer GPU.

| Paket | Zweck |
|---|---|
| `ggml-vulkan` | Vulkan-Backend von llama.cpp. Hängt von `ggml` und `vulkan-icd-loader` ab. |
| `vulkan-icd-loader` | Vulkan-Loader. Findet die installierten Vulkan-Treiber. |
| `vulkan-radeon` | Vulkan-Treiber für AMD-GPUs. |
| `vulkan-intel` | Vulkan-Treiber für Intel-GPUs. |
| `nvidia-utils` | Vulkan-Treiber für NVIDIA-GPUs mit dem proprietären Treiber. |
| `vulkan-nouveau` | Vulkan-Treiber für NVIDIA-GPUs mit dem freien Nouveau-Treiber. |
| `vulkan-tools` | Optional. Liefert `vulkaninfo` zum Prüfen des Treibers. |

```bash
sudo pacman -S --needed ggml-vulkan vulkan-icd-loader vulkan-radeon   # AMD
sudo pacman -S --needed ggml-vulkan vulkan-icd-loader vulkan-intel    # Intel
sudo pacman -S --needed ggml-vulkan vulkan-icd-loader nvidia-utils    # NVIDIA
```

Prüfen Sie, ob die GPU erkannt wird:

```bash
vulkaninfo --summary
llama-server --list-devices
```

```text
Available devices:
  Vulkan0: NVIDIA GeForce GTX 750 Ti (2294 MiB, 1030 MiB free)
```

In Ferret zeigt `/devices` dieselbe Liste, die Versionen von llama.cpp und Ollama und den Arbeitsspeicher. Wählen Sie das Gerät und die Anzahl der Modellschichten darauf:

```text
/set --device=Vulkan0 -ngl=all
```

Passt das Modell nicht in den Grafikspeicher, verwenden Sie weniger Schichten, etwa `-ngl=20`. Die übrigen Schichten laufen auf der CPU. `--device=none` nutzt nur die CPU. Ist kein Gerät gesetzt, wählt llama.cpp selbst eines; startet `llama-server` dann nicht, schlägt Ferret `--device=none` oder ein bestimmtes Gerät vor.

`ggml` nennt weitere optionale Backends: `ggml-cuda` (NVIDIA CUDA), `ggml-hip` (AMD ROCm), `ggml-blas` (BLAS auf der CPU) und `ggml-openvino` (OpenVINO).

### Ollama

`ollama-vulkan` ergänzt Ollama um Vulkan-Beschleunigung. Es hängt von `ollama` und `vulkan-icd-loader` ab und nutzt dieselben Treiber wie oben. Arch Linux bietet außerdem `ollama-cuda` für NVIDIA CUDA und `ollama-rocm` für AMD ROCm.

```bash
sudo pacman -S --needed ollama-vulkan
```

Ferret verwendet den Ollama-Dienst unter `127.0.0.1:11434`. Läuft er nicht, startet Ferret `ollama serve` mit deaktivierten Cloud-Modellen und jeweils einem geladenen Modell und beendet ihn beim Schließen. Damit Ollama dauerhaft läuft, aktivieren Sie den Dienst mit `sudo systemctl enable --now ollama`. Ollama entscheidet selbst, wie viele Schichten auf die GPU kommen; `/set -ngl=N` setzt `num_gpu` für Ollama-Modelle.

### Beispiel: GTX 750 Ti

Mit einer GTX 750 Ti (2 GiB) und Qwen2.5 3B Q4_K_M verwenden Sie `Vulkan0`, 3 GPU-Schichten, 4 Threads, einen Kontext von 2048 und eine Temperatur von 0,7:

```text
/set --device=Vulkan0 -ngl=3 -t=4 -c=2048 --temp=0.7
```

Dieselben Werte in llama.cpp lauten `llama-cli -m model.gguf --device Vulkan0 -ngl 3 -t 4 -c 2048 --temp 0.7`. Mit denselben Werten entspricht die von Ferret gemeldete Geschwindigkeit der von `llama-cli`.

## Modelle beziehen

Laden Sie ein GGUF-Modell mit llama.cpp von Hugging Face herunter. Die Option `-hf` lädt Repository und Quantisierung beim ersten Aufruf in den Cache von llama.cpp:

```bash
llama-cli -hf bartowski/Qwen2.5-1.5B-Instruct-GGUF:Q4_K_M
```

Ein Ollama-Modell herunterladen:

```bash
ollama pull qwen2.5-coder:1.5b
```

`/model` oder `Alt+M` öffnet die Modellauswahl. Sie zeigt:

- GGUF-Dateien im Modellverzeichnis, standardmäßig `$XDG_DATA_HOME/argvus/ferret/models/` (änderbar mit `/storage`);
- GGUF-Dateien in `~/.cache/huggingface/hub`, `~/.cache/llama.cpp` und `$HF_HUB_CACHE` oder `$HF_HOME/hub`;
- mit `/import` hinzugefügte GGUF-Dateien;
- die Modelle eines laufenden Ollama.

Ein geteiltes GGUF-Modell erscheint einmal, über seinen ersten Teil, und nur wenn alle Teile vorhanden sind. Ein Punkt kennzeichnet das aktuelle Modell. Die zweite Spalte zeigt die GGUF-Beschreibung oder die Ollama-Details. Tippen filtert, Enter wählt aus, Esc schließt. Sie können auch einen absoluten GGUF-Pfad oder einen Ollama-Modellnamen eingeben. Ferret verwendet nur lokale Ollama-Modelle: Namen mit der Endung `:cloud` oder `-cloud` werden abgelehnt.

## Modi

| Modus | Verhalten |
|---|---|
| Chat | Standard. Sendet nur Ihre Nachrichten und die von Ihnen gesetzten Werte, wie `llama-cli` und `ollama run`: ohne Werkzeuge und ohne Anweisungen von Ferret. |
| Plan | Listet, durchsucht und liest Projektdateien und antwortet mit einem Markdown-Plan. `!`-Befehle sind gesperrt. |
| Build | Erstellt und ändert Dateien und führt Befehle gemäß der Berechtigungsstufe aus. |

Die Fußzeile zeigt den aktuellen Modus. Umschalt+Tab wechselt reihum, `/chat`, `/plan` und `/build` wählen einen Modus direkt. Jede Unterhaltung behält ihren Modus; ältere Unterhaltungen öffnen in Chat. Nach einem Plan setzt F6 ihn in Build um, F7 plant weiter. In Plan und Build antwortet ein Agent, beschrieben unter Agenten.

Beim ersten Plan- oder Build-Durchgang mit einem Modell in einer Sitzung prüft Ferret die Größe des Modells: die Parameteranzahl in den GGUF-Metadaten (`general.parameter_count` oder `general.size_label`), die Parametergröße, die Ollama meldet, oder eine Größe im Modellnamen wie `3B`. Ein Modell mit weniger als 7 Milliarden Parametern zeigt einmal pro Modell und Sitzung eine Warnung, dass es mit den Dateiwerkzeugen von Plan und Build scheitern kann und dass der Chat-Modus (Shift+Tab oder `/chat`) am besten passt. Plan und Build bleiben verfügbar. Im Headless-Modus geht die Warnung wie andere Warnungen auf die Standardfehlerausgabe.

### Werkzeuge

Das Modell arbeitet mit diesen Werkzeugen am Projekt. Plan hat die ersten vier und `delegate`.

| Werkzeug | Aufgabe |
|---|---|
| `read` | Liest eine Textdatei als nummerierte Zeilen, 400 auf einmal; weitere Zeilen fordert das Modell mit `offset` und `limit` an. |
| `grep` | Sucht einen regulären Ausdruck im Projekt, in einem Verzeichnis oder einer Datei und liefert `Pfad:Zeile: Text`, bis zu 200 Treffer. |
| `glob` | Findet Dateien über ein Pfadmuster wie `src/**/*.rs`. |
| `list` | Zeigt ein Verzeichnis als Baum, bis zu drei Ebenen. |
| `edit` | Ersetzt exakten Text in einer Datei. Das Modell muss die Datei nicht vorher lesen. Der Text muss genau einmal vorkommen, außer das Modell verlangt, alle Vorkommen zu ersetzen. Eine Datei, die sich seit dem Lesen durch das Modell geändert hat, wird abgelehnt. Eine leere Datei wird gefüllt, wenn das Modell ein leeres `old_string` übergibt. |
| `write` | Legt eine Datei samt fehlender Verzeichnisse an oder ersetzt eine Datei vollständig, die das Modell gelesen oder geschrieben hat. Eine vorhandene leere Datei wird direkt beschrieben. Eine vorhandene Datei, die das Modell nicht gelesen hat, wird abgelehnt: Ist sie bis zu 2 KiB groß, wird ihr Inhalt an das Modell zurückgegeben, und ein Wiederholen des Aufrufs ersetzt sie; eine längere Datei muss vorher gelesen werden. |
| `delete` | Löscht eine Datei. |
| `shell` | Führt einen Befehl aus, wie unter Berechtigungen beschrieben. |
| `delegate` | Übergibt eine Aufgabe an einen anderen Agenten, wie unter Agenten beschrieben. |

Dateien, die Ferret in früheren Durchgängen derselben Unterhaltung mit `write` oder `edit` angelegt oder geändert hat, gelten als gelesen, solange ihr Inhalt auf der Festplatte unverändert ist. Das Modell kann sie daher ohne erneutes Lesen ändern. Ein `edit` an einer Datei, die das Modell nicht gelesen hat, macht die ganze Datei nicht zu einer gelesenen Datei.

`grep` und `glob` überspringen Dateien, die `.gitignore` oder `.ignore` ausschließen, sowie Binärdateien. Kein Werkzeug folgt symbolischen Links oder betritt `.git`; `list`, `grep` und `glob` überspringen auch `target` und `node_modules`. Das Modell erhält höchstens 16 KiB jedes Ergebnisses.

### ARGVUS- und MCP-Werkzeuge

Wenn `/usr/bin/argvus` installiert ist, hat das Modell auch diese Werkzeuge:

| Werkzeug | Funktion | Plan |
|---|---|---|
| `argvus__theme_list` | Listet die installierten Desktop-Themes auf (`argvus theme list`). | Ja |
| `argvus__theme_check` | Prüft ein Theme-Verzeichnis des Projekts (`argvus theme check`). | Ja |
| `argvus__diagnostics` | Prüft Paketdateien, fehlgeschlagene Dienste, die Sitzung und Konfigurationsfehler von Hyprland (`argvus update verify`). | Ja |
| `argvus__theme_apply` | Wendet ein installiertes Theme an (`argvus theme apply`). | Nein |

Werkzeuge von MCP-Servern heißen `mcp__SERVER__WERKZEUG`. Server werden nur in Ihren ARGVUS-Einstellungen konfiguriert, unter `ferret.mcp` in `~/.config/argvus/config/extensions.json`; ein Projekt kann keine hinzufügen:

```json
{
  "ferret": {
    "mcp": {
      "files": { "command": "mcp-server-filesystem", "args": ["/home/me/notes"], "env": {}, "enabled": true }
    }
  }
}
```

Ferret startet die aktivierten Server mit dem ersten Plan- oder Build-Abschnitt und spricht über Standardein- und -ausgabe mit ihnen. Ein Servername darf Buchstaben, Ziffern und `-` enthalten. Ändert sich die Konfiguration, starten die Server neu; ein Server, der nicht startet, wird in einer Warnung gemeldet und ausgelassen. Werkzeuge, die der Server als schreibgeschützt kennzeichnet, laufen ohne Rückfrage, auch in Plan. Die übrigen MCP-Werkzeuge und `argvus__theme_apply` wirken außerhalb der Sandbox: Sie sind nur in Build verfügbar und fragen nach, außer die Berechtigung ist Vollzugriff.

Im Feld `tools` eines Projektagenten erlaubt ein Name, der auf `__` endet, etwa `mcp__files__` oder `argvus__`, alle Werkzeuge, die so beginnen.

### Projekt-Hooks

In einem Projekt mit `AGENTS.md` listet `.agents/hooks.json` Befehle auf, die rund um Werkzeugaufrufe laufen:

```json
{
  "post_edit": ["cargo fmt -- {path}"],
  "pre_shell": ["./scripts/check-command {command}"]
}
```

- Befehle in `post_edit` laufen, nachdem `edit`, `write` oder `delete` eine Projektdatei geändert hat; `{path}` ist die Datei. Das Modell liest, ob jeder Hook bestanden hat, und die Ausgabe eines fehlgeschlagenen Hooks.
- Befehle in `pre_shell` laufen vor jedem `shell`-Aufruf; `{command}` ist der Befehl. Ein fehlschlagender Hook blockiert den Aufruf, und das Modell liest seine Ausgabe.

Werte werden für die Shell in Anführungszeichen gesetzt. Hooks laufen wie `shell`-Aufrufe: in der Sandbox, mit derselben Berechtigung und denselben Freigaben; ihre Freigabe zeigt `hook`. Eine ungültige Datei wird mit einer Warnung ignoriert.

## Agenten

Ein Agent ist eine Anweisung mit eigenen Werkzeugen und Grenzen. Standardmäßig antwortet `planner` in Plan und `coder` in Build, und F6 setzt einen Plan immer mit `coder` um. Chat nutzt keinen Agenten.

| Agent | Modus | Werkzeuge | Zweck |
|---|---|---|---|
| `planner` | Plan | alle | Schreibt einen Umsetzungsplan in Schritten, mit den Dateien, die jeder Schritt ändert. |
| `coder` | Build | alle | Setzt Änderungen um und prüft sie mit den Tests des Projekts. |
| `explorer` | Plan | `read`, `grep`, `glob`, `list` | Beantwortet, wo und wie etwas im Code geschieht, mit Angabe von `Pfad:Zeile`. |
| `reviewer` | Build, Nur lesen | `read`, `grep`, `glob`, `list`, `shell` | Prüft die nicht committeten Git-Änderungen auf Fehler, Sicherheitsrisiken und Verstöße gegen `AGENTS.md`. |
| `packager` | Build | alle | Pflegt das Arch-Linux-Packaging: `PKGBUILD`, `.SRCINFO`, `makepkg` und `namcap`. |
| `committer` | Build, Nur lesen | `read`, `grep`, `glob`, `list`, `shell` | Schreibt eine Conventional-Commit-Nachricht für die vorgemerkten Änderungen, ohne zu committen. |

Nur `planner` antwortet mit einem Plan für F6 und F7. `reviewer` und `committer` fragen vor jedem Git-Befehl nach, der nicht in `shell_allow` steht, zum Beispiel `git diff` und `git status`.

- `/agent NAME` lässt den Agenten die folgenden Plan- und Build-Durchgänge beantworten und wählt seinen Modus. Die Unterhaltung behält ihn, und die Fußzeile zeigt ihn neben dem Modus. `/agent` ohne Namen kehrt zu `planner` und `coder` zurück.
- `/agents` listet die Agenten mit Herkunft und Beschreibung, markiert den aktuellen und zeigt Projektdateien, die nicht verwendbar sind.
- `#NAME Aufgabe` sendet eine Nachricht an einen Agenten. Das Modell erhält nur die Aufgabe, und der Durchgang nutzt den Modus des Agenten oder den der Unterhaltung (Plan in Chat). `#` am Anfang des Prompts schlägt die Agenten vor. Ist NAME kein Agent, geht die Nachricht unverändert hinaus.

### Projektagenten

In einem Projekt mit `AGENTS.md` fügt die Datei `.agents/agents/NAME.md` einen Agenten hinzu oder ersetzt den integrierten Agenten gleichen Namens. Ferret liest sie nur innerhalb des Projekts, ohne symbolischen Links zu folgen, bis zu 32 KiB.

```markdown
---
name: docs
description: Updates the documentation of a change
tools: [read, grep, glob, list, edit, write]
mode: build
permission: ask
model: qwen2.5-coder:7b
max_steps: 24
temperature: 0.3
---
You update the Markdown pages under docs/.
```

| Feld | Werte |
|---|---|
| `name` | Pflicht. Der Dateiname ohne `.md`: Buchstaben, Ziffern, `-` und `_`, bis zu 64 Zeichen. |
| `description` | Pflicht. Eine Zeile; das Modell liest sie, um zu wählen, an wen es delegiert. |
| `tools` | Werkzeugnamen einschließlich `delegate`, als `[a, b]`, als Zeilen mit `- ` oder durch Kommas getrennt. Ohne das Feld alle Werkzeuge des Modus. |
| `mode` | `plan` oder `build`. |
| `permission` | `ask`, `auto`, `full` oder `read_only`. |
| `model` | Name eines Ollama-Modells oder absoluter Pfad einer GGUF-Datei. Ohne das Feld das Modell der Unterhaltung. |
| `max_steps` | 1 bis 1024. |
| `temperature` | 0 bis 5. |

Der Text nach dem Frontmatter ist die Anweisung des Agenten und darf nicht leer sein. Andere Felder werden ignoriert. Ein Agent erhält nie mehr, als die Sitzung erlaubt: Ein `plan`-Agent ändert nie Dateien, ein Plan-Durchgang bleibt schreibgeschützt, und `permission` kann die Stufe aus `/permissions` nur strenger machen. Nutzt ein Agent ein anderes Modell, zeigt Ferret eine Warnung und lädt dieses Modell für seinen Durchgang.

### Delegieren

Mit `delegate` übergibt ein Agent eine in sich geschlossene Aufgabe an einen anderen Agenten. Der beauftragte Agent beginnt ohne die Unterhaltung: Er erhält nur seine Anweisung und die Aufgabe. Er läuft innerhalb der Grenzen des aufrufenden Durchgangs und seiner eigenen Datei und kann nicht weiter delegieren. Seine Schritte erscheinen unter dem Aufruf, die letzten drei, sofern Ctrl+T sie nicht aufklappt, und seine Rückfragen beginnen mit seinem Namen. Der Aufrufer erhält die abschließende Antwort, bis zu 2 KiB, und die Dateien, die mit `edit`, `write` und `delete` geändert wurden; von Befehlen geänderte Dateien werden nicht aufgeführt.

## Tastatur

| Taste | Aktion |
|---|---|
| Enter | Senden |
| Umschalt+Enter, Alt+Enter, Ctrl+J | Zeilenumbruch |
| ↑ / ↓ | Von dir gesendete Prompts aus allen Unterhaltungen; ↓ nach dem neuesten stellt deinen Entwurf wieder her |
| Pos1 / Ctrl+A, Ende / Ctrl+E | Zeilenanfang oder -ende |
| Umschalt+Tab | Chat / Plan / Build |
| Alt+M | Modellauswahl |
| Alt+S | Inferenzeinstellungen |
| ← | Thread-Zentrale: mit Tab nach Status filtern, mit g nach Projekt gruppieren. Öffnen, Anlegen oder Löschen wartet auf eine laufende Antwort |
| F2 | Warnungen: k behalten · Esc verwerfen · Ctrl+O kopieren |
| F3 | Text suchen |
| Ctrl+T | Ausgabe von Befehlen, Werkzeugen und Überlegungen ausklappen |
| Bild↑ / Bild↓ | Unterhaltung blättern |
| Ctrl+O | Letzte Antwort als Markdown kopieren |
| y / n / a / s | Bei einer Werkzeugfreigabe: zulassen, mit optionalem Grund ablehnen, dieses Werkzeug immer zulassen, den Durchgang beenden |
| F6 / F7 | Plan oder Dateioperation zulassen oder ablehnen |
| Esc | Antwort oder Befehl abbrechen |
| Ctrl+C / Ctrl+C Ctrl+C | Eingabe leeren / beenden |
| Ctrl+D × 2 | Unterhaltung löschen |
| ? | Tastenkürzel |

Die Eingabe bricht um und wächst auf bis zu sechs Zeilen. Mit `/` lassen sich Befehle filtern und mit Tab vervollständigen. Der Chat zeigt formatiertes Markdown mit Syntaxhervorhebung; Blockbegrenzungen und Überschriftenzeichen bleiben sichtbar. Ctrl+O kopiert das ursprüngliche Markdown mit Blockbegrenzungen und Sprachangaben.

## Befehle

| Befehl | Aktion |
|---|---|
| `/chat`, `/plan`, `/build` | Modus wählen. |
| `/agent [NAME]`, `/agents` | Wählt oder listet die Agenten, wie unter Agenten beschrieben. |
| `/new`, `/clear` | Neue Unterhaltung in Chat beginnen. |
| `/sessions`, `/resume` | Öffnet die Thread-Zentrale: Tab/Shift+Tab filtern · g gruppieren · ↑/↓ · Enter · Esc · n neu · Ctrl+D ×2 löschen. |
| `/rename TITEL` | Unterhaltung umbenennen. |
| `/delete confirm` | Unterhaltung löschen. |
| `/export DATEI` | Unterhaltung als Markdown im Arbeitsverzeichnis speichern. Die Datei darf nicht existieren. |
| `/retry`, `/regen` | Letzte Antwort neu erzeugen. |
| `/edit TEXT` | Letzte eigene Nachricht ersetzen und neu erzeugen. |
| `/system TEXT` | Systemnachricht der Unterhaltung festlegen. |
| `/compact` | Ältere Abschnitte mit dem aktuellen Modell zusammenfassen, wie unter Geschwindigkeit und Kontext beschrieben. |
| `/undo` | Die vom letzten Build-Abschnitt geänderten Dateien wiederherstellen und den Abschnitt entfernen, wie unter Checkpoints beschrieben. |
| `/bench` | Die Geschwindigkeit des aktuellen Modells messen, wie unter Benchmark beschrieben. |
| `/model`, `/gguf` | Modellauswahl und Denkstufe öffnen; `/gguf` zeigt nur GGUF-Dateien. |
| `/default MODELL` | Standardmodell speichern. |
| `/import PFAD` | GGUF-Datei über ihren absoluten Pfad zur Auswahl hinzufügen. |
| `/forget PFAD` | Importiertes GGUF aus der Auswahl entfernen. Die Datei bleibt erhalten. |
| `/inspect PFAD` | Metadaten einer GGUF-Datei anzeigen. |
| `/storage VERZEICHNIS` | Modellverzeichnis ändern (absoluter Pfad). |
| `/devices` | Versionen der Laufzeiten, Geräte von llama.cpp und Arbeitsspeicher anzeigen. |
| `/set`, `/settings` | Inferenzeinstellungen, siehe unten. |
| `/permissions` | Berechtigungsstufe von Build wählen. |
| `/cd [VERZEICHNIS]` | Arbeitsverzeichnis anzeigen oder wechseln. |
| `/workspace VERZEICHNIS` | Projektverzeichnis in einer neuen Unterhaltung öffnen. |
| `/read PFAD` | Projektdatei anzeigen, bis zu 32 KiB. |

Weitere Eingaben:

- `!befehl` führt einen Shell-Befehl im Arbeitsverzeichnis aus, zum Beispiel `!pwd`. Die Ausgabe (bis zu 32 KiB) erscheint eingeklappt unter dem Befehl, wird im Chat gespeichert und mit der nächsten Nachricht gesendet. Esc bricht ab. In Plan nicht verfügbar.
- `@path/to/file` hängt eine Projektdatei an die Nachricht an.
- `#explorer Aufgabe` sendet die Nachricht an einen Agenten.
- `$example` verwendet den Skill `.agents/skills/example/SKILL.md`. Vorschläge stammen aus `AGENTS.md` und dem Skill-Verzeichnis des Projekts.

Jeder Start öffnet eine neue Unterhaltung. Beim Fortsetzen einer Unterhaltung aus einem anderen Verzeichnis wechselt Enter in dieses Verzeichnis, Esc bricht ab.

### Checkpoints

Vor jedem Build-Abschnitt hält Ferret die Projektdateien fest und nach dem Abschnitt noch einmal. `/undo` stellt die Dateien wieder her, die der jüngste Abschnitt mit Checkpoint geändert hat, und entfernt diesen Abschnitt und die folgenden Nachrichten aus der Unterhaltung. Wiederholtes `/undo` geht weiter zurück. Eine Datei, die nach dem Abschnitt geändert wurde, etwa in Ihrem Editor, bleibt erhalten und wird aufgelistet. Ferret behält die letzten 20 Checkpoints jeder Unterhaltung.

In einem Git-Repository sind Checkpoints Commits unter `refs/ferret/`, erstellt mit einem eigenen Index: Ihr Index, Ihre Branches und Ihr Stash bleiben unverändert. In anderen Verzeichnissen kopiert Ferret bis zu 2000 Dateien und 64 MiB nach `$XDG_STATE_HOME/argvus/ferret/checkpoints/` und überspringt `.git`, `target` und `node_modules`. Dateien, die Befehle außerhalb des Projekts geändert haben, werden nicht wiederhergestellt.

### Benchmark

`/bench` sendet denselben Prompt an das aktuelle Modell, erzeugt 128 Tokens mit Temperatur 0 und Seed 1 und zeigt die Geschwindigkeit von Prompt und Generierung. Jeder Lauf wird mit den Starteinstellungen des Modells gespeichert, und das Ergebnis zeigt die letzten fünf Läufe desselben Modells mit der Geschwindigkeitsänderung, sodass Sie `/set`-Werte vergleichen können.

## Headless-Modus

`-p AUFGABE` führt einen Abschnitt ohne Oberfläche aus, für Skripte und Makefiles:

```bash
argvus ferret -p "Prüfe die nicht committeten Änderungen" --agent reviewer --permission read-only
git diff | argvus ferret -p - --mode plan
```

| Option | Werte |
|---|---|
| `-p`, `--prompt` | Die Aufgabe. `-` liest sie von der Standardeingabe. |
| `--agent` | Der Name eines Agenten. |
| `--mode` | `chat`, `plan` oder `build`. Standard: `build`. |
| `--permission` | `ask`, `auto`, `full` oder `read-only`. Standard: `ask`. |
| `--model` | Ein Ollama-Modell oder ein absoluter GGUF-Pfad. Standard: das gespeicherte Standardmodell. |
| `--workspace` | Das Projektverzeichnis. Standard: das aktuelle Verzeichnis. |

Die Antwort geht auf die Standardausgabe; Werkzeugaufrufe, die Schritte delegierter Agenten und Warnungen gehen auf die Standardfehlerausgabe. Niemand kann einen Aufruf freigeben, daher werden Aufrufe, die nachfragen würden, abgelehnt und das Modell erfährt den Grund; wählen Sie mit `--permission`, was die Aufgabe braucht. Die Unterhaltung wird nicht gespeichert. Der Exit-Status ist 0, wenn der Abschnitt mit einer Antwort endet, 1, wenn er anhält oder fehlschlägt, und 2 bei ungültigen Optionen oder fehlendem Modell.

## Inferenzeinstellungen

Nicht gesetzte Werte verwenden die Vorgaben des Modells und der Laufzeit, wie bei `llama-cli` und `ollama run`, und werden nicht gesendet. Ferret setzt nur den Kontext: 4096 Token in Chat und 8192 in Plan und Build, sofern Sie keinen anderen Wert wählen.

### Der Befehl /set

```text
/set --temp=0.7 -c=4096            Werte mit llama.cpp-Flags setzen
/set temperature=0.7 context=4096  oder mit den Namen der Einstellungen
/set reset --temp                  einen Wert entfernen
/set reset all                     alle globalen Werte entfernen
/set                               Einstellungen öffnen
```

Jeder Wert braucht `=`, und eine Zeile kann mehrere Werte setzen. `/set` ändert die globalen Werte und zeigt danach den entsprechenden Befehl. Bei einem Ollama-Modell setzen `-c`, `-t`, `-ngl` und `-b` die Werte `num_ctx`, `num_thread`, `num_gpu` und `num_batch`. `extra_args` übernimmt den Rest der Zeile, zum Beispiel `/set extra_args=--no-warmup --mlock`.

Die positionsbasierte Form `/set Vulkan0 3 4 2048 0.7 512 0.95 40 1.1 -` funktioniert weiterhin, ist aber veraltet.

### Einstellungsansicht

`Alt+S`, `/settings` oder `/set` ohne Argumente öffnet die Einstellungen. Jede Zeile zeigt den Wert, sein Flag und seine Herkunft: Modellvorgabe, Ferret-Vorgabe, global oder dieses Modell. Zeilen, die die aktuelle Laufzeit nicht nutzt, sind abgeblendet. Unten steht der entsprechende Befehl.

| Taste | Aktion |
|---|---|
| ↑ / ↓, Bild↑ / Bild↓, Pos1 / Ende | Bewegen |
| Enter | Wert bearbeiten; Enter übernimmt, Esc bricht ab, ein leerer Wert entfernt ihn |
| ← / → | Zwischen erlaubten Werten oder erkannten Geräten wählen |
| Entf, Rücktaste | Wert entfernen |
| Tab | Zwischen globalen Werten und denen des aktuellen Modells wechseln |
| Ctrl+S | Speichern |
| Ctrl+O | Entsprechenden `llama-server`-Befehl oder die Ollama-Optionen kopieren |
| Esc | Schließen; bei ungespeicherten Änderungen verwirft Enter sie, jede andere Taste bearbeitet weiter |

Modellwerte ersetzen die globalen Werte nur für dieses Modell. GGUF-Modelle werden über ihren Pfad erkannt, Ollama-Modelle über ihren Namen.

### Starteinstellungen (llama.cpp)

Dies sind Optionen von `llama-server`. Eine Änderung startet `llama-server` mit der nächsten Nachricht neu.

| Einstellung | Flags | Werte | Bedeutung |
|---|---|---|---|
| `device` | `--device`, `-dev` | `none` oder durch Kommas getrennte Namen, etwa `Vulkan0` | Für die Inferenz verwendete Geräte. `none` nutzt nur die CPU. |
| `gpu_layers` | `-ngl`, `--gpu-layers`, `--n-gpu-layers` | Zahl, `auto`, `all` | Modellschichten auf der GPU. |
| `threads` | `-t`, `--threads` | 1 oder mehr | CPU-Threads für die Generierung. |
| `threads_batch` | `-tb`, `--threads-batch` | 1 oder mehr | CPU-Threads zum Einlesen des Prompts. |
| `context` | `-c`, `--ctx-size` | 256 bis 4194304 | Kontextgröße in Token. Standard: 4096 in Chat, 8192 in Plan und Build. |
| `batch` | `-b`, `--batch-size` | 1 oder mehr | Logische Batchgröße beim Einlesen des Prompts. |
| `ubatch` | `-ub`, `--ubatch-size` | 1 oder mehr | Physische Batchgröße. |
| `flash_attn` | `-fa`, `--flash-attn` | `on`, `off`, `auto` | Flash Attention. |
| `cache_type_k` | `-ctk`, `--cache-type-k` | `f32`, `f16`, `bf16`, `f8_e4m3`, `q8_0`, `q4_0`, `q4_1`, `iq4_nl`, `q5_0`, `q5_1` | Datentyp des K-Caches. Quantisierte Typen brauchen weniger Speicher. |
| `cache_type_v` | `-ctv`, `--cache-type-v` | wie `cache_type_k` | Datentyp des V-Caches. |
| `load_mode` | `-lm`, `--load-mode` | `auto`, `none`, `mmap`, `mlock`, `mmap+mlock`, `dio` | Wie die Modelldatei in den Speicher geladen wird. |
| `extra_args` | — | Argumente für `llama-server` | Weitere Optionen von `llama-server`. |

### Sampling-Einstellungen (llama.cpp und Ollama)

Diese Werte gehen mit jeder Anfrage mit und gelten ab der nächsten Nachricht ohne Neustart.

| Einstellung | Flags | Werte | Bedeutung |
|---|---|---|---|
| `temperature` | `--temp`, `--temperature` | 0 bis 5 | Zufälligkeit der Antwort. Kleinere Werte sind vorhersehbarer. |
| `top_k` | `--top-k` | 0 bis 100000 | Nur unter den k wahrscheinlichsten Token wählen. 0 schaltet es ab. |
| `top_p` | `--top-p` | 0 bis 1 | Unter den wahrscheinlichsten Token bis zu dieser Gesamtwahrscheinlichkeit wählen. |
| `min_p` | `--min-p` | 0 bis 1 | Token verwerfen, die unwahrscheinlicher sind als dieser Anteil des wahrscheinlichsten Tokens. |
| `typical_p` | `--typical`, `--typical-p` | 0 bis 1 | Lokal typisches Sampling. 1 schaltet es ab. |
| `repeat_penalty` | `--repeat-penalty` | 0 bis 5 | Strafe für wiederholte Token. 1 schaltet sie ab. |
| `repeat_last_n` | `--repeat-last-n` | -1 oder mehr | Zuletzt erzeugte Token, die auf Wiederholung geprüft werden. -1 nutzt den ganzen Kontext. |
| `presence_penalty` | `--presence-penalty` | -2 bis 2 | Strafe für bereits vorgekommene Token. |
| `frequency_penalty` | `--frequency-penalty` | -2 bis 2 | Strafe, die mit der Häufigkeit eines Tokens wächst. |
| `seed` | `-s`, `--seed` | 0 bis 4294967295 | Zufalls-Seed. Gleicher Seed und gleiche Werte wiederholen die Antwort. |
| `max_tokens` | `-n`, `--n-predict`, `--predict` | 1 oder mehr, kleiner als der Kontext | Höchstlänge der Antwort. An Ollama als `num_predict` gesendet. |

### Ollama-Einstellungen

| Einstellung | Flags | Werte | Bedeutung |
|---|---|---|---|
| `num_ctx` | `-c` bei einem Ollama-Modell | 256 bis 4194304 | Kontextgröße. Standard: 4096 in Chat, 8192 in Plan und Build. |
| `num_gpu` | `-ngl` bei einem Ollama-Modell | -1 oder mehr | Schichten auf der GPU. |
| `num_thread` | `-t` bei einem Ollama-Modell | 1 oder mehr | CPU-Threads. |
| `num_batch` | `-b` bei einem Ollama-Modell | 1 oder mehr | Batchgröße beim Einlesen des Prompts. |
| `keep_alive` | — | Dauer wie `5m`, `1h`, `0` oder `-1` | Wie lange Ollama das Modell geladen hält. `-1` hält es dauerhaft geladen. |

### Agent-Einstellungen (Plan und Build)

| Einstellung | Flags | Werte | Bedeutung |
|---|---|---|---|
| `max_steps` | — | 1 bis 1024 | Modellschritte, die ein Plan- oder Build-Durchgang machen darf. Standard: 16. |

Ein Durchgang endet auch, wenn das Modell denselben Werkzeugaufruf mit denselben Argumenten zum dritten Mal anfordert.

### Shell-Einstellungen (Build)

Diese Werte sind global: Ein Modell kann sie nicht überschreiben.

| Einstellung | Flags | Werte | Bedeutung |
|---|---|---|---|
| `shell_allow` | — | durch Kommas getrennte Befehle, etwa `cargo check, cargo test, git status, git diff` | Befehle, die ohne Rückfrage in der Sandbox laufen: in Automatisch auch mit Netzwerk, in Nur lesen, obwohl Befehle sonst nachfragen. Ein Befehl passt, wenn seine ersten Wörter einen Eintrag bilden und er weder `;`, `&`, `\|`, `>`, `<`, einen Backtick noch `$(` enthält. Standardmäßig leer. |
| `ro_binds` | — | durch Kommas getrennte Verzeichnisse, etwa `~/.cargo/bin, ~/.rustup` | Verzeichnisse, die schreibgeschützt unter demselben Pfad in der Sandbox eingebunden werden. `~/` ist Ihr Home-Verzeichnis. Ihre `bin`-Verzeichnisse stehen in `PATH` vorne. |

In `/set` nimmt eine Liste die folgenden Wörter bis zur nächsten Einstellung auf, zum Beispiel `/set shell_allow=cargo check, cargo test`.

### Von Ferret verwaltete Argumente

Ferret startet `llama-server` immer mit dem Modell, `--host 127.0.0.1`, einem freien Port, einem zufälligen API-Schlüssel, `--offline`, `--no-webui`, `--jinja`, `--parallel 1` und `--no-context-shift`. `extra_args` lehnt Optionen ab, die den Server für das Netzwerk öffnen, seine Weboberfläche, Werkzeuge oder seinen Agenten aktivieren oder ein anderes Modell laden, etwa `--host`, `--port`, `--api-key`, `-m` und `-hf`. Eine Option mit eigener Einstellung, etwa `-c`, wird mit dem Namen dieser Einstellung abgelehnt.

### Überlegungen

| Einstellung | Flags | Werte | Bedeutung |
|---|---|---|---|
| `effort` | — | `off`, `on`, `low`, `medium`, `high` | Denkstufe für Ollama und llama.cpp. Einstellbar in der Gruppe „Nachdenken“ der Einstellungen oder mit `/set effort=high`; `reasoning` und `think` sind Aliase. |

Manche Modelle, etwa `qwen3`, überlegen vor der Antwort und streamen diese Überlegung zuerst. Ferret zeigt sie live in einem gedämpften Block „Denkt nach…“ mit den letzten sechs Zeilen. Sobald die Antwort beginnt, klappt der Block auf eine Zeile zusammen, „Überlegung · N Zeilen · Ctrl+T“, und Ctrl+T klappt ihn auf. Ferret speichert die Überlegung nicht und sendet sie nicht an das Modell zurück. Plan und Build zeigen sie für jeden Schritt; die Überlegungen delegierter Agenten bleiben verborgen. Für schnellere Antworten eines Ollama-Modells schalten Sie das Überlegen mit `/set effort=off` oder in den Einstellungen (Alt+S) aus. Im Headless-Modus schreibt Ferret, sobald das Modell zu überlegen beginnt, den Hinweis „Denkt nach…“ auf die Standardfehlerausgabe; die Überlegung selbst wird nicht ausgegeben.

Wer ein Modell wählt, das eine Denkstufe akzeptiert, öffnet das Panel „Denkstufe für <model> wählen“. Enter speichert die Stufe als Standard dieses Modells für alle Unterhaltungen und verwirft eine nur für diese Unterhaltung getroffene Wahl. `s` verwendet die Stufe nur in der aktuellen Unterhaltung; sie wird mit ihr gespeichert und bleibt beim Fortsetzen erhalten. Esc kehrt zur Modellliste zurück. „(Standard)“ kennzeichnet den eigenen Standard des Modells, „(aktuell)“ die verwendete Stufe. Modelle ohne Denksteuerung werden direkt gewählt. Die Stufen hängen vom Modell ab: gpt-oss akzeptiert Niedrig, Mittel (Standard) und Hoch; Denkmodelle wie qwen3 akzeptieren Aus und An (Standard An); andere Modelle erhalten keine Einstellung. Eine nicht akzeptierte Stufe wird angepasst: An wird zum Standard des Modells, Aus bei gpt-oss zu Niedrig (gpt-oss kann das Nachdenken nicht abschalten), und jede Stufe bei einem Aus/An-Modell zu An. Wirksam ist die Wahl der Unterhaltung, dann die Modelleinstellung, dann die globale Einstellung.

### Geschwindigkeit und Kontext

Nach jeder Antwort zeigt die Statuszeile `[ Prompt: … t/s | Generation: … t/s ]` wie `llama-cli` sowie den belegten Kontext. Passt eine Unterhaltung nicht mehr in den Kontext, lässt Ferret die ältesten Abschnitte in der Anfrage weg und zeigt eine Warnung. Sie bleiben in der gespeicherten Unterhaltung. Für die Antwort reserviert Ferret `max_tokens` oder ein Viertel des Kontexts.

In Plan und Build ersetzt Ferret zuerst die ältesten Werkzeugergebnisse durch einen kurzen Hinweis, wie das Modell sie erneut lesen kann, und behält das neueste Ergebnis vollständig; erst danach lässt es Abschnitte weg. Ohne eigenen Kontext verwenden Plan und Build 8192 Tokens. Ein von Ihnen gesetzter Wert unter 8192 zeigt in Plan und Build eine Warnung: Alt+S öffnet die Einstellungen, um ihn zu erhöhen.

`/compact` lässt das aktuelle Modell alle Abschnitte außer den letzten zwei zusammenfassen. Spätere Anfragen senden die Zusammenfassung anstelle dieser Abschnitte, und ein erneutes `/compact` erweitert sie. Die gespeicherte Unterhaltung behält alle Nachrichten; das Bearbeiten oder Neuerzeugen einer zusammengefassten Nachricht entfernt die Zusammenfassung.

## Berechtigungen

`/permissions` legt fest, was Build darf:

- **Nachfragen**: Netzwerkzugriffe und Zugriffe außerhalb des Projekts bestätigen. Befehle laufen in einer Bubblewrap-Sandbox ohne Netzwerk.
- **Automatisch**: wie Nachfragen, zusätzlich laufen die Befehle aus `shell_allow` mit Netzwerk ohne Rückfrage.
- **Vollzugriff**: Build-Werkzeuge ohne Rückfrage direkt unter Ihrem Konto ausführen, außer bei Dateien außerhalb des Arbeitsverzeichnisses.
- **Nur lesen**: Dateiänderungen und Befehle bestätigen. Befehle sehen das Projekt schreibgeschützt; die aus `shell_allow` laufen ohne Rückfrage.

Das Löschen einer Datei, das Überschreiben einer geänderten Datei und jede Datei außerhalb des Arbeitsverzeichnisses erfordern immer eine Bestätigung. Bei einer Freigabe lässt y oder F6 zu; n lehnt ab und lässt Sie einen Grund eingeben, den das Modell liest (Enter sendet ihn, F7 lehnt ohne Grund ab); a lässt dasselbe Werkzeug aus demselben Grund zu, bis Sie eine andere Unterhaltung beginnen oder öffnen oder das Arbeitsverzeichnis wechseln; s beendet den Durchgang. In der Sandbox ist das Home-Verzeichnis bis auf die Verzeichnisse aus `ro_binds` leer, Cargo nutzt ein temporäres `CARGO_HOME`, und `/etc/ssl` und `/etc/ld.so.cache` sind verfügbar. Die Freigabe einer Bearbeitung oder des Ersetzens einer Datei zeigt die Änderung als Diff, bis zu 40 Zeilen. In der Unterhaltung erscheinen bei Dateiänderungen nur die Aktion und der Dateipfad; Ctrl+T zeigt die Ergebnisse der Werkzeuge. Ein Wechsel des Arbeitsverzeichnisses setzt die Berechtigung auf Nachfragen zurück.

## Dateien und Konfiguration

- Unterhaltungen, Prompt-Verlauf (die neuesten 1000) und `/bench`-Ergebnisse (SQLite): `$XDG_DATA_HOME/argvus/ferret/history.sqlite3` (`~/.local/share/argvus/ferret/history.sqlite3`).
- Checkpoints außerhalb von Git: `$XDG_STATE_HOME/argvus/ferret/checkpoints/` (`~/.local/state/argvus/ferret/checkpoints/`).
- Projekt-Hooks: `.agents/hooks.json` in einem Projekt mit `AGENTS.md`.
- Verwaltete Modelle: `$XDG_DATA_HOME/argvus/ferret/models/`.
- ARGVUS-Konfiguration: `~/.config/argvus/config/extensions.json`, unter `ferret`:
  - `default_model`: das beim Start gewählte Modell;
  - `model_directory`: das Modellverzeichnis;
  - `inference`: die globalen Inferenzeinstellungen;
  - `models`: die Werte der einzelnen Modelle;
  - `shell`: `allow` und `ro_binds`, die Shell-Einstellungen;
  - `mcp`: die MCP-Server, jeweils mit `command`, `args`, `env` und `enabled`.

Von älteren Versionen gespeicherte Einstellungen werden beim nächsten Start umgewandelt. Werte, die den alten Vorgaben entsprechen, werden entfernt, sodass die Modellvorgaben gelten. Daten aus `$XDG_DATA_HOME/argvus/prompt` werden nach `$XDG_DATA_HOME/argvus/ferret` verschoben.

## Fehlerbehebung

- **Ferret meldet, dass `argvus-ai` fehlt**: installieren Sie es mit `sudo pacman -S argvus-ai`.
- **Keine GPU in `llama-server --list-devices`**: installieren Sie `ggml-vulkan` und den Vulkan-Treiber Ihrer GPU und prüfen Sie `vulkaninfo --summary`.
- **`llama-server` startet nicht oder hat zu wenig Speicher**: verringern Sie `-ngl` oder den Kontext (`-c`), oder verwenden Sie `-ctk=q8_0 -ctv=q8_0`. `--device=none` läuft auf der CPU.
- **Ein Ollama-Modell fehlt in der Auswahl**: laden Sie es mit `ollama pull` herunter und prüfen Sie mit `ollama --version`, ob Ollama mindestens Version 0.40 hat.
- **Ferret meldet, dass die letzte Nachricht den Kontext überschreitet**: vergrößern Sie den Kontext mit `-c` oder kürzen Sie die Nachricht.
