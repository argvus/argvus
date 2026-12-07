---
title: Lokalisierung
description: Verwenden Sie ARGVUS auf Englisch oder Portugiesisch.
---

`argvus-i18n` stellt die freigegebenen Kataloge bereit, die `argvus i18n validate` Befehl und die QML Modul `org.argvus.i18n`. ARGVUS Schiffe 18 Schnittstellensprachen: Arabisch, Bengalisch, Deutsch, Englisch, Spanisch, Französisch, Hindi, Indonesisch, Italienisch, Japanisch, Koreanisch, Brasilianisches Portugiesisch, Europäisches Portugiesisch, Russisch, Türkisch, Urdu, Vietnamesisch und Vereinfachtes Chinesisch.

Eingeboren ARGVUS Anwendungen und Shell-Komponenten verbrauchen die freigegebenen Kataloge. Ein übersetzter String kann daher von mehr als einem Repository verwendet werden. Arabisch und Urdu verwenden rechts nach links Layout in der unterstützten GTK, Quickshell und Terminal-Schnittstellen.

Verwenden Sie ** Control Center → Präferenzen → Sprache & Region → Sprache**, um die ARGVUS Schnittstellensprache. Dies schreibt `ARGVUS_LANGUAGE` bis `$XDG_CONFIG_HOME/locale.conf` (normalerweise) `~/.config/locale.conf`. Zum Beispiel: `ARGVUS_LANGUAGE=pt-PT` Wählen Sie europäisches Portugiesisch. Brasilianisches Portugiesisch`pt-BR`) ist eine separate Option. Der Sprachkatalog wird installiert mit ARGVUSEs hängt also nicht von `locale-gen`.

Systemsteuerung, Taskleiste, Widget-Telemetrie und Dock wechseln sofort zur neuen Schnittstellensprache. Starten Sie eine neue Sitzung, um sie auf Sitzungskomponenten anzuwenden. Die separate **Regional Locale** Einstellung schreibt `LANG` und kontrolliert regionale Formate. Gettext-Anwendungen wie Nautilus beziehen ihre Sprache aus der ARGVUS-Sprache, nicht aus `LANG`. Es erfordert ein generiertes System locale; ermöglicht eine in `/etc/locale.gen` Läufe `locale-gen` mit Administratorautorisierung. Tastaturlayout, Variante und Konsolen-Keymap sind separate Einstellungen.

## Wenn Umgebungsvariablen die Änderung außer Kraft setzen

ARGVUS Anträge lesen `ARGVUS_LANGUAGE` vom Benutzer `locale.conf`Wenn sie fehlt, lösen sie die regionale `LANG` Wert für einen installierten Katalog. Vererbte Locale-Variablen überschreiben keine explizite `ARGVUS_LANGUAGE` Präferenz. Gettext-Anwendungen lesen `LANGUAGE`, das die Sitzung aus `ARGVUS_LANGUAGE` setzt (ein Bindestrich wird zu einem Unterstrich). Andere Anwendungen von Drittanbietern verwenden weiterhin das regionale System.

Prüfen Sie die effektiven Werte mit:

```sh
systemctl --user show-environment | rg '^(LANG|LC_|ARGVUS)='
locale
printf '%s\n' "$LANG"
localectl status
```

Prüfen Sie: `~/.config/locale.conf` enthält eine gültige `ARGVUS_LANGUAGE=<catalog>` Wert. Um die regionale Formatierung zu ändern, verwenden Sie **Regional Locale** und wählen Sie ein generiertes Locale aus. Nach einer dieser Einstellungen laden Systemsteuerung, Taskleiste, Widget-Telemetrie und Dock die Sprache sofort direkt neu. Ändert sich eine der beiden, aktualisiert das Control Center außerdem die Aktivierungsumgebung und beendet ein laufendes Nautilus, sodass dessen nächstes Fenster in der neuen Sprache öffnet (offene Nautilus-Fenster schließen sich; öffnen Sie es erneut). Auch das laufende Hyprland wird aktualisiert, sodass Anwendungen, die aus dem Launcher oder einem Tastenkürzel starten, die neue Sprache verwenden; andere benötigen eine neue Anmeldung. Fehler werden nur protokolliert. Andere laufende Anwendungen und Sitzungskomponenten zeigen die alte Sprache, bis Sie sich ab- und wieder anmelden. Siehe [Umweltvariablen](/docs/reference/environment-variables/) für die technischen Verträge und Vorrang.
