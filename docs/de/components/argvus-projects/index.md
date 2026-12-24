---
title: Projekte
description: Der Projektwähler und die Projektkonfiguration über argvus Projekte.
---
`argvus projects` listet Ihre Projekte auf und öffnet sie. Es ist ein Befehl im Prozess des `argvus`-Pakets, und `SUPER + O` öffnet den Auswahlpicker.

## Befehle

```text
argvus projects [--gui|--tui]      wählt ein Projekt (SUPER + O), in der gewählten Oberfläche
argvus projects open SELECTOR      open a project by position, full path or unique name
argvus projects add [--root] DIR   add a project, or a root holding projects
argvus projects remove DIR         remove a project or root
argvus projects list               print configured roots and paths
argvus projects pick [PROMPT]      print the path picked from the list, for other tools
```
## Oberfläche

`argvus projects` öffnet die Liste in der Oberfläche, die unter Control Center → Erscheinungsbild → Anwendungsstil → Anwendungsoberflächen → **ARGVUS Projects** gewählt ist (standardmäßig TUI). `--gui` und `--tui` wählen eine Oberfläche für einen einzelnen Aufruf. `argvus projects pick` folgt derselben Einstellung.

Die TUI öffnet sich in einem schwebenden Fenster von 1060×700. Tippen filtert; ↑ und ↓ wählen aus; Tab und Shift+Tab wechseln zwischen Liste und Schaltflächen; ← und → bewegen sich zwischen den Schaltflächen; Enter führt die fokussierte Schaltfläche aus; Esc schließt. Mausklick und Scrollrad funktionieren ebenfalls. Der Detailbereich zeigt den Pfad, den Git-Branch und das Kürzel. Die Schaltflächen sind **Öffnen** und **Pfad kopieren**.

## Was ist ein Projekt

Ein Projekt ist ein Verzeichnis, das in der Konfiguration (`/projects/paths`) aufgeführt ist, oder ein Unterverzeichnis eines in `/projects/roots` aufgeführten Root-Verzeichnisses. Es werden höchstens neun Projekte aufgeführt: die Nummern der `SUPER + CTRL + N`-Verknüpfungen. Das Öffnen eines Projekts fokussiert seinen Hyprland-Arbeitsbereich. Beim ersten Öffnen eines Projekts startet ARGVUS ein Terminal und den in `/projects/editor` festgelegten Editor darin.

Die Konfiguration wird über `argvus config` gelesen und geschrieben, sodass das Kontrollzentrum und die Shell dieselbe Liste sehen.

## Projektarbeitsbereiche und die Taskleiste

Open project workspaces appear in the workspace row. The active project shows its friendly label, path and shortcut in the tooltip. Inactive project workspaces stay hidden; the suitcase icon continues to list open projects across monitors.

Zeigen Sie auf den Ordner Projekte neben KI-Agenten in den Dienstprogrammen, um offene Projekte aller Monitore zu sehen. Ein Klick fokussiert den Arbeitsbereich des Projekts.

Der kanonische Verzeichnispfad bestimmt eine stabile Arbeitsbereichsidentität; das Ändern der Listenreihenfolge ändert die Verknüpfung, nicht den Arbeitsbereich. Projekte mit demselben Verzeichnisnamen bleiben getrennt, und symbolische Links auf dasselbe Verzeichnis werden dedupliziert. Terminal- und Editor-Starts richten sich explizit nach dem Arbeitsbereich des Projekts. Editor-Anwendungen, die einen bestehenden Prozess/Fenster wiederverwenden, können das eigene Arbeitsbereichsverhalten dieser Anwendung beibehalten.

Arbeitsbereiche, die vor dem Update geöffnet wurden, behalten ihre vorhandenen Fenster und nativen Namen. Ein Projekt nach dem Update zu öffnen, verwendet dessen neue, pfadbasierte Identität; schließen Sie alte Projektfenster, wenn es Ihnen passt. Es wird keine automatische Zuordnung oder Verschiebung versucht, da ein alter Name das Verzeichnis nicht zuverlässig identifiziert. Bei doppelten Verzeichnisnamen verwenden Sie den Auswähler, eine Zahl oder den vollständigen kanonischen Pfad anstelle eines mehrdeutigen Namens.

Das Öffnen eines Projekts erzeugt `$XDG_RUNTIME_DIR/argvus/project-workspaces.json` atomar aus der konfigurierten Projektliste und den Übersetzungen neu. Dies ist Sitzungs-Metadaten für Arbeitsbereichsbezeichnungen und Tooltips, nicht für die Konfiguration; bearbeiten Sie es nicht. Öffnen Sie ein Projekt nach einer Änderung der Liste oder Sprache erneut, um dessen Bezeichnungen zu aktualisieren. Aktualisieren Sie sowohl `argvus` als auch `argvus-shell` sowie die `argvus-shell`-Konfiguration für diese Integration.

## Projekte

`argvus projects list --resolved` → `argvus launcher`

Der Hauptstarter verwendet Quickshell/QML mit einer lokalen Rust-Suche für Apps, Fenster, Einstellungen, Aktionen, Projekte, SSH-Ziele, Dateien und Tastenkürzel. Die Indizierung ist zunächst deaktiviert; Ordner müssen ausdrücklich ausgewählt werden. Nur Namen und Pfade werden indiziert, keine Dokumentinhalte. Zuletzt verwendete Dateien stammen aus dem XDG-Verzeichnis. Versteckte Dateien sind standardmäßig ausgeschlossen; Verzeichnis-Symlinks werden nicht verfolgt.

`Super + O` öffnet die Auswahl in der gewählten Oberfläche (standardmäßig TUI). **Nach Name oder Pfad suchen**. `↑` / `↓` · `Enter` · `Esc`
