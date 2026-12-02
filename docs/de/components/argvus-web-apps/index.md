# ARGVUS Web Apps

Öffnen Sie Web Apps über den Launcher oder mit einem der folgenden Befehle. Geben Sie einen Namen und eine HTTP- oder HTTPS-Adresse ein. Gespeicherte Apps können gesucht, geöffnet, bearbeitet und entfernt werden.

Wählen Sie im Control Center über den folgenden Befehl GTK oder TUI für Web Apps.

```sh
argvus control-center appearance web-apps
argvus web-apps --gtk
argvus web-apps --tui
argvus web-apps list
argvus web-apps create --name Example --url https://example.org
argvus web-apps edit <id> --profile isolated
argvus web-apps launch <id>
argvus web-apps remove <id> --yes
```

Die automatische Auswahl bevorzugt den kompatiblen Standardbrowser und greift bei Bedarf auf einen verfügbaren Browser zurück. Das Symbol kann von der Website, aus einer Datei, von einer Bild-URL oder aus dem Thema stammen. Gemeinsame Profile verwenden die bestehende Sitzung. Isolierte Profile trennen Cookies und Einstellungen. Das Löschen der Profildaten erfordert eine separate Bestätigung.

[English reference](../../../en/components/argvus-web-apps/index.md)
