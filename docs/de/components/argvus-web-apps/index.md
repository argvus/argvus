# ARGVUS Web Apps

Öffnen Sie Web Apps über den Launcher oder mit einem der folgenden Befehle. Geben Sie einen Namen und eine HTTP- oder HTTPS-Adresse ein. Gespeicherte Apps können gesucht, geöffnet, bearbeitet und entfernt werden.

Wählen Sie im Control Center über den folgenden Befehl GTK oder TUI für Web Apps.

```sh
argvus control-center appearance web-apps
argvus web-apps --gui
argvus web-apps --tui
argvus web-apps list
argvus web-apps create --name Example --url https://example.org
argvus web-apps edit <id> --profile isolated
argvus web-apps launch <id>
argvus web-apps remove <id> --yes
```

Im TUI besteht das Fenster aus einem Suchfeld, einer Liste der Web Apps und einem Detailbereich. Der Detailbereich zeigt Name, URL, Browser, Profil und Symbolquelle sowie die Schaltflächen Öffnen, Neu, Bearbeiten und Entfernen. Tab und Umschalt+Tab wechseln den Fokus zwischen Liste und Schaltflächen. Enter führt die fokussierte Schaltfläche aus; in der Liste öffnet Enter die gewählte Web App, und ohne Web Apps erstellt Enter eine neue. Die Pfeiltasten nach oben und unten wählen eine Web App aus, und das Mausrad scrollt die Liste. In Formularen bewegen Tab sowie die Pfeiltasten nach oben und unten den Fokus zwischen Feldern, Speichern und Abbrechen. Enter bearbeitet ein Textfeld oder wählt die nächste Option eines Feldes mit Auswahl. Links und Rechts ändern ein Feld mit Optionen. In der Liste erstellt Ctrl+N, bearbeitet Ctrl+E und entfernt Ctrl+Delete. Im Formular speichert Ctrl+S. Esc schließt die Anwendung oder verlässt das Formular. Die Maus kann Zeilen, Felder und Schaltflächen anklicken.

Die automatische Auswahl bevorzugt den kompatiblen Standardbrowser und greift bei Bedarf auf einen verfügbaren Browser zurück. Das Symbol kann von der Website, aus einer Datei, von einer Bild-URL oder aus dem Thema stammen. Gemeinsame Profile verwenden die bestehende Sitzung. Isolierte Profile trennen Cookies und Einstellungen. Das Löschen der Profildaten erfordert eine separate Bestätigung.

[English reference](../../../en/components/argvus-web-apps/index.md)
