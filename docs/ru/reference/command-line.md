---
title: Командная строка
description: Команда argvus, её подкоманды, флаги, используемые для привязки клавиш, и где выполняется каждая из них.
---
`/usr/bin/argvus` является публичной точкой входа ARGVUS. Это одна программа на Rust, собранная из crates `argvus-cli`. Каждая подкоманда либо выполняется внутри этой программы, либо запускает вспомогательный исполняемый файл из директории команд, либо запускает упакованный скрипт.

Запустите `argvus --help` для списка, установленного с вашей версией. Подкоманды записываются без ведущего `--`. Формы `--` сохраняются только там, где они используются в привязке клавиш или записи на рабочем столе.

## Где выполняется каждая команда

- **В процессе:** команда является библиотекой рабочего пространства и выполняется внутри `argvus`. Отдельного исполняемого файла не существует. Это `config`, `theme`, `i18n`, `keys`, `gpg`, `projects`, `ssh`, `terminal`, `system-monitor`, `network`, `bluetooth`, `focus status`, `widget-telemetry`, `tui-terminal`, `sensors` и `setup`.
- **Помощник:** отдельный исполняемый файл в `/usr/lib/argvus/commands/`, устанавливаемый пакетом `argvus`. Это `control-center` (терминальное приложение), `argvus-du` (запущено с помощью `argvus du`) и приложения GTK 4 `taskbar-calendar`, `removable-devices`, `focus` и `clock`.
- **Частный исполняемый файл:** исполняемый файл, который устанавливается другим пакетом в `/usr/lib/argvus/commands/`. `argvus` только запускает его. К ним относятся `session`, `start`, `tty`, `sessionctl`, `launcher`, `snippets`, `git`, `app-profiles-yazi-keymap`, `notifications`, `displayctl`, `firewall`, `accounts`, `taskbar-actions` и `greeter-*` точки входа.
- **Скрипт:** упакованный сценарий оболочки, запускаемый с помощью `/bin/sh`. Это команды сценария Hyprland, перечисленные ниже.

`ARGVUS_COMMANDS_DIR` изменяет каталог команд для тестов и проверок `DESTDIR`. Частный исполняемый файл, которого там нет, ищется на `PATH`.

## Одно окно на приложение

Большинство приложений ARGVUS держит одно окно. Повторный запуск не открывает второе окно. Если окно уже открыто, Hyprland переводит на него фокус (и переключается на его рабочее пространство, если оно на другом) и новая команда завершается, ничего не открывая. Это относится к:

- терминальным выборщикам, запускаемым командами `argvus launcher`, `clipboard`, `snippets`, `calculator`, `wallpapers`, `ai-agents` и `weather --tui`;
- GTK-оверлеям `argvus clipboard --gui` и `argvus weather --gui`. Это layer-shell оверлеи без собственного рабочего пространства, поэтому повторный вызов ничего не делает: он не открывает копию и не закрывает первое окно. У `argvus weather-location` собственная блокировка;
- `argvus control-center` и `argvus game-snake`;
- независимые пакеты `argvus-connect`, `argvus-todo`, `argvus-backup` и `argvus-wellness`, которые применяют то же правило в своих репозиториях.

Вне Hyprland окно найти нельзя, поэтому решает файл блокировки `argvus-<name>.lock` в `$XDG_RUNTIME_DIR` (или `/tmp`, если переменная не задана).

Исключения: `argvus ferret` может открывать несколько окон. `argvus terminal`, `argvus spf` и `argvus yazi` не ограничены одним окном. `argvus viewer` не ограничен одним окном: каждый запуск открывает новое окно. `argvus files` также открывает новое окно при каждом запуске.

## Подкоманды

| Команда | Бежит | Заметки |
| --- | --- | --- |
| `argvus config ...` | В процессе | Модель конфигурации и инструменты. Также доступно через `theme-switch` и `effects-toggle`. |
| `argvus theme ...` | В процессе | `apply ID` — это переключатель темы (такой же, как `theme-switch`). Сборки тем: `list` установленные темы, `check DIRECTORY` тема для установленных шаблонов, `render ID [--variant sticky\|spaced] [--accent #RRGGBB] [--output DIRECTORY]`. См. [Внешний вид и темы](/docs/developer-guide/subsystems/appearance-and-themes/). |
| `argvus i18n ...` | В процессе | Переводы: `get DOMAIN KEY [name=value...]`, `locale`, `list`, `validate [LOCALE]`. |
| `argvus keys ...` | В процессе | Менеджер SSH-ключей. `gpg` — это псевдоним для подкоманд GPG. |
| `argvus gpg ...` | В процессе | GPG-ключи: `list`, `status`, `generate`, `export-public`, `export-private`, `import`, `import-private`, `delete`, `edit`, `keyserver`. |
| `argvus projects ...` | В процессе | Выбор проекта, в интерфейсе, выбранном для ARGVUS Projects (`--gui` или `--tui` для одного запуска). |
| `argvus ssh ...` | В процессе | Выбор SSH-хоста, в интерфейсе, выбранном для ARGVUS SSH: `[--gui\|--tui]`, `open HOST`, `list`. Кроме `list`, требует запущенной службы SSH (`sshd.service` или `sshd.socket`). |
| `argvus terminal ...` | В процессе | Профиль терминала ARGVUS. |
| `argvus system-monitor ...` | В процессе | Системный монитор btop; `--gpu` выбирает только GPU-боксы, а `--panel [--cpu|--mem|--gpu]` внедряет его в оболочку ARGVUS TUI. |
| `argvus du` | Помощник (терминальное приложение) | Открывает ARGVUS Disk Usage Analyzer в отдельном окне Kitty и запускает ncdu. |
| `argvus network ...` | В процессе | Статус и управление NetworkManager (`networkctl` сохранён как псевдоним). |
| `argvus bluetooth ...` | В процессе | Статус и управление Bluetooth (`bluetoothctl` сохранён как псевдоним). |
| `argvus widget-telemetry block ...` | В процессе | Блок телеметрии Taskbar. Это горячая зона панели. |
| `argvus widget-telemetry toggle ...` | В процессе | Переключает блоки телеметрии и их порядок. |
| `argvus game-snake` | Частное исполняемое | Игра «Змейка» в терминале из независимого проекта `argvus-game-snake`, опциональный пакет. За пределами терминала она открывает один. |
| `argvus connect` | Частное исполняемое | ARGVUS Connect, Google Диск как папка с правами чтения и записи, из независимого пакета `argvus-connect`, опциональный пакет. Если он не установлен, команда останавливается и показывает, как его установить (`sudo pacman -S argvus-connect`). Формы: `argvus connect [--gui\|--tui\|status\|login\|logout\|mount\|unmount\|sync]`. |
| `argvus todo` | Частное исполняемое | ARGVUS TODO, локальный менеджер задач (проекты, разделы и задачи) с окном GTK и TUI, из независимого пакета `argvus-todo`, опциональный пакет. Если он не установлен, команда останавливается и показывает, как его установить (`sudo pacman -S argvus-todo`). Формы: `argvus todo [--gui\|--tui\|quick-add\|backup\|backups\|verify\|restore\|export-json\|import-json]`. Все аргументы передаются без изменений. |
| `argvus backup` | Частное исполняемое | ARGVUS Backup, инструмент резервного копирования на основе restic с окном GTK и TUI, из независимого пакета `argvus-backup`, опциональный пакет. Если он не установлен, команда останавливается и показывает, как его установить (`sudo pacman -S argvus-backup`). Формы: `argvus backup [--gui\|--tui\|quick\|presets\|run\|snapshots\|restore\|status]`. Все аргументы передаются без изменений. |
| `argvus wellness` | Частное исполняемое | ARGVUS Wellness, напоминания о перерывах для глаз, питье воды и движении, с окном GTK и TUI, из независимого пакета `argvus-wellness`, опциональный пакет. Если он не установлен, команда останавливается и показывает, как его установить (`sudo pacman -S argvus-wellness`). Формы: `argvus wellness [--gui\|--tui\|status\|hydration\|break\|done\|snooze\|skip\|pause\|resume\|stats]`. Все аргументы передаются без изменений. |
| `argvus viewer` | Частное исполняемое | ARGVUS Viewer, просмотрщик изображений и PDF с окном GTK, из независимого пакета `argvus-viewer`, который `argvus` устанавливает как зависимость. Если он не установлен, команда останавливается и показывает, как его установить (`sudo pacman -S argvus-viewer`). Формы: `argvus viewer [--fullscreen] [--slideshow] [--page NUMBER] [PATH...]`. Все аргументы передаются без изменений. |
| `argvus files` | Частное исполняемое | ARGVUS Files, файловый менеджер с окном GTK 4, из независимого пакета `argvus-files`, который `argvus` устанавливает как зависимость. Если пакет не установлен, команда останавливается и показывает, как его установить (`sudo pacman -S argvus-files`). Формы: `argvus files [--select] [--split] [PATH...]`. Все аргументы передаются без изменений. |
| `argvus wallpapers [--gui\|--tui]` | Диспетчер → окно GTK или галерея терминала | ARGVUS Wallpapers, галерея обоев. Без флага открывает интерфейс, выбранный для ARGVUS Wallpapers в интерфейсах приложений (по умолчанию галерея терминала); `--tui` открывает галерею терминала, а `--gui` — окно GTK, только для одного запуска. |
| `argvus firewall` | Частное исполняемое | ARGVUS Firewall, брандмауэр этого компьютера, с окном GTK и TUI, из пакета `argvus-firewall`. Без команды открывает интерфейс, выбранный для ARGVUS Firewall. Формы: `argvus firewall [--gui\|--tui]`, `on [--yes]`, `off`, `status [--json]`, `rules`, `apply FILE [--yes]`, `export`. |
| `argvus control-center [page]` | Помощник (терминальное приложение) | Открывает Центр управления или фокусирует окно, которое уже открыто. |
| `argvus welcome [--if-needed]` | Диспетчер → Центр управления | Открывает встроенную страницу приветствия в Центре управления. `--if-needed` открывается один раз, если записи о прогрессе пользователя не показывают, что страница приветствия уже была показана, завершена или пропущена. |
| `argvus taskbar-calendar [args]` | Приложение GTK 4 | По умолчанию `toggle`. |
| `argvus removable-devices [args]` | Приложение GTK 4 | По умолчанию `menu`. |
| `argvus focus [--toggle] [--start\|--pause] [--x X --y Y] [--bar-bottom PX --bar-right PX]` | Приложение GTK 4 | Всплывающее окно фокуса ARGVUS. Один экземпляр за сессию. |
| `argvus focus status --taskbar [--follow]` | В процессе | Отправляет индикатор панели задач Focus в формате Taskbar JSON; `--follow` транслирует изменения без загрузки GTK. |
| `argvus capture ...` | Приватный исполняемый файл | Снимки экрана, запись экрана, чтение текста и история снимков. См. раздел «ARGVUS Capture» ниже. |
| `argvus clock [--toggle] [--background] [--page PAGE] [--x X --y Y] [--bar-bottom PX --bar-right PX]` | Приложение GTK 4 | Всплывающее окно часов ARGVUS. Один экземпляр на сессию; `--background` сохраняет активность будильников без всплывающего окна. |
| `argvus loading-theme ...` | Упакованный `splash` в `/usr/lib/argvus/loading-theme/splash` | Наложение прямых перезагрузок сессии; смена темы его не использует. |
| `argvus session`, `start`, `tty`, `sessionctl` | Частные исполняемые файлы | Точки входа сессии и контроллер сессии. |
| `argvus greeter`, `greeter-session`, `greeter-tui`, `greeter-setup` | Частные исполняемые файлы | Точки входа приветственного экрана. |
| `argvus accounts` | Частные исполняемые файлы | Инструменты для управления учетными записями. |
| `argvus launcher`, `snippets`, `git` | Приватные исполняемые файлы | Инструменты запуска и выбора. |
| `argvus tui-terminal` | В процессе | Терминальная оболочка для TUI-приложений. |
| `argvus sensors` | В процессе | Обзор текущей температуры из `sensors -j`. |
| `argvus virtualization [environment]` | В процессе | Выводит гипервизор этой машины или `none` на физическом оборудовании. `environment` выводит переменные сессии для виртуальных машин (`ARGVUS_VIRTUALIZATION`, `ARGVUS_VM_RENDERER`, `AQ_NO_MODIFIERS`, а при программном рендеринге `LIBGL_ALWAYS_SOFTWARE` и `ARGVUS_LOW_POWER`). См. [Виртуальные машины](/docs/user-guide/virtual-machines/). |
| `app-profiles-yazi-keymap` | Приватный исполняемый файл | Помощник по раскладке клавиш. |
| `argvus notifications`, `displayctl`, `taskbar-actions` | Приватные исполняемые файлы | Уведомления, действия с дисплеем и панелью задач. |
| `argvus setup [options]` | В процессе | Копирует упакованные настройки по умолчанию в конфигурацию пользователя. См. ниже. |

Индикатор уведомлений отслеживает режим «Не беспокоить» в Dunst через `argvus notifications taskbar --follow`. Если отслеживание событий недоступно, панель задач каждые две секунды запускает прежнюю команду проверки состояния.

Индикатор записи получает состояние через `argvus capture video status --taskbar --follow`, одна строка JSON при каждом изменении. Если отслеживание событий недоступно, панель задач запускает `argvus capture video status` раз в секунду.

Аргументы передаются без изменений, включая пробелы и пустые значения. Стандартный ввод, вывод, ошибки, сигналы и статус выхода относятся к выполняемой команде. Неизвестное имя вызывает ошибку с подсказкой выполнить `argvus --help`. Команда, выполняющаяся в процессе, отвергает аргумент, который не является допустимым UTF-8 (статус выхода 2), вместо того чтобы передавать изменённое значение; команды, запускающие отдельную программу, получают байты без изменений.

## Флаги и псевдонимы

Эти имена существуют для того, чтобы сочетания клавиш, записи в рабочем столе и старые сценарии продолжали работать. В новом коде предпочтительнее использовать форму с подкомандой.

| Флаг или псевдоним | Эквивалент |
| --- | --- |
| `--control-center`, `--about`, `--default-apps` | `control-center` (с страницами `about` и `apps`) |
| `--printers` / `argvus printers` | `control-center printers` |
| `--displays`, страница `--monitors` | `control-center displays` |
| `--network-interfaces` | `control-center network interfaces` |
| `--system-monitor`, `--terminal`, `--game-snake` | `system-monitor`, `terminal`, `game-snake` |
| `--calendar`, `--removable-devices`, `--storage` | `taskbar-calendar`, `removable-devices` |
| `--focus`, `--clock` | `focus`, `clock` |
| `--spf`, `--superfile` | файловый менеджер (`spf`) |
| `--yazi`, `--yazy` | файловый браузер (`yazi`) |
| `--setup` | `setup` |
| `--start-desktop` | запускается `tty` (аргументы не пересылаются) |
| `--version`, `-V`, `version` | принты `ARGVUS <version>` |
| `help`, `--help`, `-h` | печатает использование |
| `networkctl`, `bluetoothctl` | `network`, `bluetooth` |
| `widget-telemetry-toggle`, `widget-telemetry-block` | `widget-telemetry toggle`, `widget-telemetry block` |
| `theme-switch` | `config theme-apply` |
| `effects-toggle` | `config effects` |

Центр управления принимает флаги устаревших страниц в качестве первого аргумента и сопоставляет их с именами страниц. Примеры: `--apps` становится `apps`, `--keyboard-layout` становится `locale`, а `--hostname` становится `system`.

## Команды сценария Hyprland

Эти упакованные скрипты запускаются и используются конфигурацией Hyprland:

`scratchpad`, `spaces-switch`, `toggle-sidebar`, `brightness-switch`, `toggle-mode`, `keep-awake [status|status-json|on|off|toggle]`, `hypr-power-menu`.

`argvus hypr-screenshot` — прежнее имя `argvus capture`, его параметры переводятся в `argvus capture`. Копия `hypr-screenshot.sh` в пользовательской конфигурации по-прежнему заменяет только этот маршрут. См. раздел «ARGVUS Capture» ниже.

Скрипт в конфигурации пользователя переопределяет упакованный. Порядок поиска: копия конфигурации пользователя, затем копия данных ARGVUS, затем копия состояния, затем сгенерированная копия, и только потом упакованный файл под `/usr/share/argvus`.

## ARGVUS Emoji

`.desktop`: `/usr/share/applications/argvus-emoji.desktop` · `Exec=argvus emoji-picker` · `Icon=argvus-emoji`.

`argvus emoji-picker` (`Super + .`). ←↑↓→  Tab   / Поиск по названию или ключевому слову   Enter Вставить   Ctrl+C Копировать   Ctrl+D Избранное   Esc.

При открытии выбрана вкладка «Все». Стрелки влево и вправо переключают категорию. В терминальной версии (`--tui`) Tab переводит фокус по кругу: список, «Вставить», «Копировать», «Избранное»; Shift+Tab идёт в обратном порядке. Enter выполняет кнопку в фокусе; из списка вставляет эмодзи. Когда фокус на кнопке, стрелки влево и вправо выбирают тон кожи. Стрелки вверх и вниз перемещают выбор по списку эмодзи.

## Примеры

```sh
argvus control-center displays
argvus taskbar-calendar toggle
argvus widget-telemetry block header system
argvus widget-telemetry toggle status
argvus i18n get widget-telemetry label.device
argvus config get /appearance/theme
argvus network status
argvus bluetooth status
argvus gpg list
```
## Настройка

`argvus setup` копирует упакованные настройки из `/usr/share/argvus/<app>` в `~/.config/argvus/data/<app>`, чтобы вы могли их настроить. Он никогда не редактирует упакованные файлы.

```sh
argvus setup --copy <app>          # copy one packaged app
argvus setup --copy-all            # copy every packaged app directory
argvus setup --copy <app> --force  # back up the existing destination first
argvus setup --copy <app> --dry-run
```
Уже существующее место назначения сообщается и остаётся без изменений, если не задан `--force`. При использовании `--force` существующий каталог переименовывается в `<name>.bak-<timestamp>` перед копированием.

Приложение `argvus` особое: оно копирует содержимое своего упакованного каталога в корень конфигурации. Поскольку корень конфигурации уже существует во время запуска установки, `--copy argvus` в текущем коде требует `--force`.

Установка проверяет каждый параметр перед тем, как что-либо изменить. Недопустимые имена приложений (пустые, начинающиеся с `.` или содержащие `/`) отклоняются.

## Сессия и перезагрузка

`SUPER + SHIFT + R` запускает `argvus sessionctl reload`. Контроллер сессии применяет созданную конфигурацию и перезапускает только те компоненты, которыми он управляет. Он не копирует `/usr/share/argvus` в домашний каталог и не заменяет некорректный JSON-файл.

## Ночной свет

Откройте **Рабочий стол и ввод > Дисплеи > Ночной свет** или выполните `argvus control-center displays night-light`. Настройте температуру, ручное включение и фиксированные локальные расписания через `argvus config display night-light`. См. [Ночной свет](/docs/user-guide/night-light/) для команд, состояния и требований к выполнению.

`argvus tui-terminal --frame TITLE FOOTER COMMAND [ARG...]` запускает интерактивную команду внутри общего терминального фрейма ARGVUS. Ctrl+E закрывает фрейм; его вызывающий элемент предоставляет локализованный нижний колонтитул. Используйте это внутри терминала или как команду, переданную в `argvus tui-terminal --term kitty -- ...`. Фрейм всегда захватывает мышь и хранит 10 000 строк истории. Когда команда запрашивает события мыши, фрейм передаёт ей клики, перетаскивания и события колеса. В остальных случаях колесо прокручивает историю фрейма для команды на основном экране (в заголовке показано «↑ N», число строк, на которое прокручено назад), а команде в полноэкранном режиме отправляет клавиши стрелок. Перетаскивание левой кнопкой выделяет текст в области содержимого и копирует его в буфер обмена при отпускании кнопки. Ввод клавиши или вставка возвращает к живому экрану.

`argvus tui-terminal --term kitty --profile ai-agents` использует специальную конфигурацию Kitty с скрытыми вкладками и только комбинациями для буфера обмена. Вызывающий элемент задает команду и заголовок; размещение окна обрабатывается правилом Hyprland для класса `argvus-ai`.

## Запуск и поиск

`argvus control-center launcher` · `argvus launcher`

`argvus config get /launcher --effective`

Настроить поиск: Избранное, Показывать недавние файлы, Индексировать имена файлов, Индексируемая папка, Исключённая папка, Приостановить индексацию, Включать скрытые файлы, Уменьшить анимацию.

`argvus launcher-engine serve`: JSON Lines. `argvus control-center --search-catalog`: JSON. `argvus control-center --search-id ID`. `argvus projects list --resolved`.

Откройте через меню приложений: **ARGVUS Theme Selector** · **ARGVUS Layout Mode**.

**ARGVUS Layout Mode** (`argvus layout-mode-menu`) (SUPER + Shift + M). Выберите режим, расположение окон и положение панели задач. **Tab**: Sticky / Spaced ⇄ Tile / Floating · Top / Bottom. **↑ / ↓ / ← / →**: Выбрать. **Enter**: Применить. **Esc**: Закрыть. При применении режима сохраняются текущие обои.

Селекторы тем и режимов показывают ход применения в своём окне без заставки сеанса. Перед перезагрузкой подготавливается итоговое положение панели; необходимые перезапуски объединяются в одну транзакцию systemd.

`argvus-lifecycle` · `SUPER + Esc`

`argvus lock` · Hyprlock

ARGVUS Lifecycle использует действующий радиус скругления окон и глобальное размытие Hyprland. При включённых анимациях используется плавное появление и исчезновение.

Пока открыт Lifecycle, щелчки и прокрутка на всех мониторах блокируются, а обычные сочетания клавиш Hyprland приостанавливаются.

## ARGVUS Keybindings

`argvus keybindings` · `SUPER + Shift + ?`

`↑ / ↓` Навигация · `Tab` Сменить панель · `/` Поиск · `Esc` Закрыть

Углы панели используют скругление, заданное в Центре управления или в меню выбора режима.

**ARGVUS Буфер обмена** · `argvus clipboard` · `Super + H` · `↑` `↓` (Навигация) · `/` (Поиск) · `Enter` (Копировать) · `Delete` (Очистить историю) · `Esc` (Закрыть)

**ARGVUS Буфер обмена (TUI)** · `argvus clipboard --tui` · `↑` `↓` (Навигация) · Ввод (Поиск) · `Enter` (Копировать) · `Ctrl+D` (Очистить историю) · `Esc` (Закрыть)

**ARGVUS Время до блокировки** · `argvus idle-timeout` · `Super + Shift + L` · `↑` `↓` (Навигация) · `Enter` (Выбрать) · `Esc` (Закрыть)

**ARGVUS Погода** · `argvus weather` · `Super + Shift + W` · Сейчас · Следующие 24 часа · 7 дней

- `argvus weather --gui` · По часам / По дням · Tab Вкладки · ←/→ Навигация · R Обновить · L Место · U Единица измерения температуры · Esc Закрыть
- `argvus weather --tui` · Сейчас / Следующие 24 часа / 7 дней · `Tab` / `← →` Вкладки · `↑ ↓` Прокрутка · `R` Обновить · `L` Местоположение · `Esc` Закрыть

Место · `argvus weather-location`

**Действия** → **Единица измерения температуры** · `Enter` · °C ↔ °F

## ARGVUS Генератор паролей

**ARGVUS Генератор паролей** · `argvus password-generator` · `Super + Shift + P` · пусковая установка → **ARGVUS Password Generator**

Control Center → Внешний вид → Стиль приложения → Интерфейсы приложений → ARGVUS Password Generator · TUI (По умолчанию) / GTK

- **Случайный** · 8–100 символы · Цифры · Спецсимволы
- **Слова** · 3–20 части · Начать с заглавной буквы · Использовать целые слова
- **ПИН** · 3–12

`↑` `↓` / `Tab` Навигация · `←` `→` Выберите тип пароля / Символы / Части · `Enter` / `Space` Переключать

`C` **Копировать пароль** · `R` **Сгенерировать новый пароль** · `Esc` Закрыть

### ARGVUS Emoji / ARGVUS Clipboard

```sh
argvus emoji-picker --tui
argvus emoji-picker --gui
argvus clipboard --tui
argvus clipboard --gui
```

### ARGVUS Launcher (TUI)

```sh
argvus launcher --tui
argvus launcher --gui
```

### ARGVUS AI Agents / ARGVUS Removable Devices (TUI)

```sh
argvus ai-agents --tui
argvus-ai uninstall --tui
argvus removable-devices --tui
argvus removable-devices --tui devices
```

Enter открывает агента в отдельном окне и закрывает окно выбора.

### ARGVUS Calculator (TUI)

```sh
argvus calculator --tui
argvus calculator --gui
```

- `F2` · ⚙
- `F3` · История

### ARGVUS Snippets (TUI)

```sh
argvus snippets --tui
argvus snippets --gui
```

### ARGVUS Wallpapers (TUI)

```sh
argvus wallpapers --tui
argvus wallpapers --gui
```

Стрелки перемещают выбор; `/` или ввод текста запускают поиск; `Enter` выбирает; `Tab` переключает между поиском и сеткой; `Esc` очищает поиск, возвращается назад и затем закрывает.

### ARGVUS TUI

Приложения ARGVUS TUI открываются в центрированных плавающих окнах без вкладок. При включённых прозрачности и размытии фон лаунчера размывается.

**ARGVUS Emoji (TUI)** · 110 × 28 ячеек

`Enter` Вставить · `Ctrl+C` Копировать

Нажмите на категорию, эмодзи, его звезду или кнопку; колёсико мыши прокручивает список.

## ARGVUS Capture

```text
argvus capture
argvus capture image [region|window|monitor|all] [--delay SECONDS] [--cursor] [--copy|--save|--annotate]
argvus capture video [toggle|stop|status] [region|window|monitor]
argvus capture text [region|window|monitor] [--lang LANGUAGE] [--stdout]
argvus capture history [--gui|--tui]
argvus capture video status --taskbar --follow
```

`argvus capture` открывает наложение. `region` открывает наложение в нужном режиме. `window`, `monitor` и `all` действуют сразу: `image` делает снимок, `video toggle` запускает или приостанавливает запись, `text` читает текст. `video stop` сохраняет запись. `video status` выводит одну строку состояния, а `video status --taskbar --follow` передаёт изменения для панели задач. `history` открывает историю в интерфейсе, выбранном в разделе «Внешний вид», если не указаны `--gui` или `--tui`.

`--delay` принимает `0`, `3`, `5` или `10` секунд. `argvus capture --help` выводит справку. Клавиши, настройки и файлы описаны на странице [ARGVUS Capture](/docs/components/argvus-capture/).

## OCR · Tesseract

```text
argvus ocr
argvus ocr --active-window --stdout
argvus ocr --lang por
argvus ocr --region '0,0 800x600' --stdout
argvus ocr languages
argvus ocr languages --json
argvus ocr language por
```

Передайте код модели через `--lang` для одного захвата. Сохранённый язык не изменится.

`tesseract` · `tesseract-data-eng` · `tesseract-data-por` · `grim`

`argvus ocr` без `--active-window` или `--region` запрашивает область у ARGVUS Capture. Область выбирается в ARGVUS Capture в режиме «Текст». `slurp` не используется.

## Orca · AT-SPI

```text
argvus accessibility reader
argvus accessibility reader start
argvus accessibility scale
argvus accessibility scale MONITOR VALUE
argvus accessibility contrast on
argvus accessibility contrast off
argvus accessibility motion on
argvus accessibility motion off
argvus accessibility motion
```

## Диктовка · whisper.cpp


```text
argvus dictation language pt
argvus dictation toggle
argvus dictation stop
argvus dictation cancel
argvus dictation status
```

`auto` · `en` · `pt`

`argvus dictation model import FILE`

**Распознавание речи** · GTK / TUI. Выберите интерфейс просмотра текста в разделе интерфейсов приложений. Индикатор записи использует GTK.

- GTK · `Enter` Остановить · `Esc` Отмена
- GTK / TUI · `Enter` Копировать · `Esc` Закрыть
  > Вы не скопировали распознанный текст. Закрыть окно?

Микрофон отключён. Включите его, чтобы воспользоваться диктовкой.

### Вспомогательные инструменты · `argvus-assistive-tools`

- Экранный диктор (Orca) · `Super+Ctrl+S` · `argvus screen-reader toggle`
- Распознавание речи (Whisper) · `Super+Ctrl+D` · `argvus dictation toggle`

Если Orca запущен, он автоматически перезапускается при смене языка интерфейса ARGVUS.
