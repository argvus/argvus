# ARGVUS Web Apps

Откройте Web Apps через меню приложений или одной из команд ниже. Укажите имя и URL с HTTP или HTTPS. Сохранённые приложения можно искать, запускать, изменять и удалять.

Следующая команда открывает в Центре управления выбор GTK или TUI для Web Apps.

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

Автовыбор предпочитает совместимый браузер по умолчанию и при необходимости использует другой установленный. Значок можно взять с сайта, из файла, по URL изображения или из темы. Общий профиль использует текущий сеанс, а изолированный хранит отдельные cookies и настройки. Удаление его данных требует отдельного подтверждения.

[English reference](../../../en/components/argvus-web-apps/index.md)
