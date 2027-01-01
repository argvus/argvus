---
title: 命令行
description: argvus 命令、它的子命令、为键绑定保留的标志，以及每个命令的运行位置。
---
`/usr/bin/argvus` 是 ARGVUS 的公共入口点。它是一个 Rust 程序，由 `argvus-cli` crate 构建。每个子命令要么在该程序内运行，要么从 commands 目录运行辅助可执行文件，或者运行打包的脚本。

运行 `argvus --help` 查看与你的版本一起安装的列表。子命令在书写时不带前导 `--`。`--` 形式只在使用快捷键或桌面条目时保留。

## 每个命令的运行位置

- **进程内运行：** 该命令是工作区的库，并在 `argvus` 内运行。没有单独的可执行文件。这些命令包括 `config`、`theme`、`i18n`、`keys`、`gpg`、`projects`、`ssh`、`terminal`、`system-monitor`、`network`、`bluetooth`、`focus status`、`widget-telemetry`、`tui-terminal`、`sensors` 和 `setup`。
- **帮助程序：** `/usr/lib/argvus/commands/` 中的单独可执行文件，由 `argvus` 软件包安装。它们是 `control-center`（终端应用程序）、`argvus-du`（与 `argvus du` 一起启动）和 GTK 4 应用程序 `taskbar-calendar`、`removable-devices`、`focus` 和 `clock`。
- **私有可执行文件：**另一个包安装在 `/usr/lib/argvus/commands/` 中的可执行文件。 `argvus` 只启动它。其中包括 `session`、`start`、`tty`、`sessionctl`、`launcher`、`snippets`、`git`、 `app-profiles-yazi-keymap`、`notifications`、`displayctl`、`firewall`、`accounts`、`taskbar-actions` 和 `greeter-*` 入口点。
- **脚本：** 使用 `/bin/sh` 运行的打包 shell 脚本。这些是下面列出的 Hyprland 脚本命令。

`ARGVUS_COMMANDS_DIR` 更改命令目录，用于测试和 `DESTDIR` 检查。在 `PATH` 上查找未找到的私有可执行文件。

## 每个应用一个窗口

大多数 ARGVUS 应用只保留一个窗口。再次启动不会打开第二个窗口。如果窗口已经打开，Hyprland 会将焦点切换到它（如果它位于其他工作区，则切换到该工作区），新命令不打开任何内容即结束。适用于：

- 通过 `argvus launcher`、`clipboard`、`snippets`、`calculator`、`wallpapers`, `ai-agents` 和 `weather --tui` 启动的终端选择器；
- GTK 覆盖层 `argvus clipboard --gui` 和 `argvus weather --gui`。它们是没有自有工作区的 layer-shell 覆盖层，因此第二次调用不会做任何事：既不打开副本，也不关闭第一个窗口。`argvus weather-location` 有自己的锁；
- `argvus control-center` 和 `argvus game-snake`；
- 独立软件包 `argvus-connect`、`argvus-todo`、`argvus-backup` 和 `argvus-wellness`，它们在各自的仓库中采用相同规则。

`argvus viewer` 不在此列表中：每次调用都会启动新进程并打开新窗口。 `argvus files` 同样每次调用都会打开新窗口。

在 Hyprland 之外无法找到窗口，因此由 `$XDG_RUNTIME_DIR` 中的锁文件 `argvus-<name>.lock`（未设置时为 `/tmp`）决定。

例外：`argvus ferret` 可以打开多个窗口。`argvus terminal`、`argvus spf` 和 `argvus yazi` 不受一个窗口的限制。

## 子命令

|命令|运行|笔记|
| --- | --- | --- |
| `argvus config ...` | 处理中 | 配置模型和工具。也可通过 `theme-switch` 和 `effects-toggle` 访问。 |
| `argvus theme ...` | 处理中 | `apply ID` 是主题切换（与 `theme-switch` 相同）。主题构建：`list` 已安装的主题，`check DIRECTORY` 针对已安装模板的主题，`render ID [--variant sticky\|spaced] [--accent #RRGGBB] [--output DIRECTORY]`。请参见 [外观和主题](/docs/developer-guide/subsystems/appearance-and-themes/)。 |
| `argvus i18n ...` | 处理中 | 翻译：`get DOMAIN KEY [name=value...]`、`locale`、`list`、`validate [LOCALE]`。 |
| `argvus keys ...` | 处理中 | SSH 密钥管理器。`gpg` 是 GPG 子命令的别名。 |
| `argvus gpg ...` | 处理中 | GPG 密钥：`list`、`status`、`generate`、`export-public`、`export-private`、`import`、`import-private`、`delete`、`edit`、`keyserver`。 |
| `argvus projects ...` | 进行中 | 项目选择器，使用为 ARGVUS Projects 所选的界面（`--gui` 或 `--tui` 仅用于单次运行）。 |
| `argvus ssh ...` | 进行中 | SSH 主机选择器，使用为 ARGVUS SSH 所选的界面：`[--gui\|--tui]`、`open HOST`、`list`。除 `list` 外，需要 SSH 服务（`sshd.service` 或 `sshd.socket`）正在运行。 |
| `argvus terminal ...` | 进行中 | ARGVUS 终端配置文件。|
| `argvus system-monitor ...` | 进行中 | btop 系统监视器；`--gpu` 选择仅 GPU 的框，`--panel [--cpu|--mem|--gpu]` 将其嵌入 ARGVUS TUI shell。|
| `argvus du` | 辅助（终端应用程序） | 在独立的 Kitty 窗口中打开 ARGVUS 磁盘使用分析器并运行 ncdu。|
| `argvus network ...` | 进行中 | NetworkManager 状态和控制（`networkctl` 保留为别名）。|
| `argvus bluetooth ...` | 进行中 | 蓝牙状态和控制（`bluetoothctl` 保留为别名）。|
| `argvus widget-telemetry block ...` | 进行中 | Taskbar 遥测模块。这是状态栏的关键路径。|
| `argvus widget-telemetry toggle ...` | 进行中 | 切换遥测模块的开关及其顺序。|
| `argvus game-snake` | 私有可执行文件 | 终端贪吃蛇游戏，来自独立的 `argvus-game-snake` 项目，可选安装包。在终端外运行时会打开一个终端。 |
| `argvus connect` | 私有可执行文件 | ARGVUS Connect，以可读写文件夹形式提供的 Google 云端硬盘，来自独立的 `argvus-connect` 软件包，可选安装。未安装时，命令会停止并显示安装方法（`sudo pacman -S argvus-connect`）。形式：`argvus connect [--gui\|--tui\|status\|login\|logout\|mount\|unmount\|sync]`。 |
| `argvus todo` | 私有可执行文件 | ARGVUS TODO，本地优先的任务管理器（项目、分区和任务），提供 GTK 窗口和 TUI，来自独立的 `argvus-todo` 软件包，可选安装。未安装时，命令会停止并显示安装方法（`sudo pacman -S argvus-todo`）。形式：`argvus todo [--gui\|--tui\|quick-add\|backup\|backups\|verify\|restore\|export-json\|import-json]`。所有参数都会原样转发。 |
| `argvus backup` | 私有可执行文件 | ARGVUS Backup，基于 restic 的备份工具，提供 GTK 窗口和 TUI，来自独立的 `argvus-backup` 软件包，可选安装。未安装时，命令会停止并显示安装方法（`sudo pacman -S argvus-backup`）。形式：`argvus backup [--gui\|--tui\|quick\|presets\|run\|snapshots\|restore\|status]`。所有参数都会原样转发。 |
| `argvus wellness` | 私有可执行文件 | ARGVUS Wellness，提供用眼休息、饮水和活动提醒，提供 GTK 窗口和 TUI，来自独立的 `argvus-wellness` 软件包，可选安装。未安装时，命令会停止并显示安装方法（`sudo pacman -S argvus-wellness`）。形式：`argvus wellness [--gui\|--tui\|status\|hydration\|break\|done\|snooze\|skip\|pause\|resume\|stats]`。所有参数都会原样转发。 |
| `argvus viewer` | 私有可执行文件 | ARGVUS Viewer，带 GTK 窗口的图像和 PDF 查看器，来自独立软件包 `argvus-viewer`，由 `argvus` 作为依赖一并安装。未安装时，命令会停止并显示安装方法（`sudo pacman -S argvus-viewer`）。形式：`argvus viewer [--fullscreen] [--slideshow] [--page NUMBER] [PATH...]`。所有参数原样转发。 |
| `argvus files` | 私有可执行文件 | ARGVUS Files，带 GTK 4 窗口的文件管理器，来自独立软件包 `argvus-files`，由 `argvus` 作为依赖一并安装。未安装时，命令会停止并显示安装方法（`sudo pacman -S argvus-files`）。形式：`argvus files [--select] [--split] [PATH...]`。所有参数原样传递。 |
| `argvus wallpapers [--gui\|--tui]` | 调度器 → GTK 窗口或终端图库 | ARGVUS Wallpapers，壁纸图库。不带参数时打开在应用程序界面中为 ARGVUS Wallpapers 选择的界面（默认为终端图库）；`--tui` 打开终端图库，`--gui` 打开 GTK 窗口，仅本次运行生效。 |
| `argvus firewall` | 私有可执行文件 | ARGVUS Firewall，本机的防火墙，提供 GTK 窗口和 TUI，来自 `argvus-firewall` 软件包。不带命令时，会打开为 ARGVUS Firewall 选定的界面。形式：`argvus firewall [--gui\|--tui]`、`on [--yes]`、`off`、`status [--json]`、`rules`、`apply FILE [--yes]`、`export`。 |
| `argvus control-center [page]` | 辅助程序（终端应用） | 打开控制中心，或聚焦已打开的窗口。 |
| `argvus welcome [--if-needed]` | 调度器 → 控制中心 | 打开控制中心的集成欢迎页面。`--if-needed` 只会打开一次，除非每个用户的记录显示欢迎页面已显示、已完成或已关闭。 |
| `argvus taskbar-calendar [args]` | GTK 4 应用 | 默认使用 `toggle`。 |
| `argvus removable-devices [args]` | GTK 4 应用 | 默认使用 `menu`。 |
| `argvus focus [--toggle] [--start\|--pause] [--x X --y Y] [--bar-bottom PX --bar-right PX]` | GTK 4 应用 | ARGVUS 聚焦弹出窗口。每个会话仅允许一个实例。 |
| `argvus focus status --taskbar [--follow]` | 处理中 | 以 Taskbar JSON 的形式发出焦点任务栏指示器；`--follow` 在不加载 GTK 的情况下流式传输更改。 |
| `argvus capture ...` | 私有可执行文件 | 截图、屏幕录制、文字读取和截图历史。参见 [ARGVUS Capture](#argvus-capture)。 |
| `argvus clock [--toggle] [--background] [--page PAGE] [--x X --y Y] [--bar-bottom PX --bar-right PX]` | GTK 4 应用程序 | ARGVUS 时钟弹出窗口。每个会话一个实例；`--background` 在没有弹出窗口的情况下保持闹钟活动。 |
| `argvus loading-theme ...` | 打包的 `splash` 在 `/usr/lib/argvus/loading-theme/splash` | 直接会话重载的覆盖；主题切换不使用它。 |
| `argvus session`, `start`, `tty`, `sessionctl` | 私有可执行文件 | 会话入口点和会话控制器。 |
| `argvus greeter`, `greeter-session`, `greeter-tui`, `greeter-setup` | 私有可执行文件 | 欢迎界面入口点。 |
| `argvus accounts` | 私有可执行文件 | 帐户工具。 |
| `argvus launcher`, `snippets`, `git` | 私有可执行文件 | 启动器和选择器工具。|
| `argvus tui-terminal` | 进程内 | TUI 应用程序的终端包装器。|
| `argvus sensors` | 进程内 | 来自 `sensors -j` 的实时温度概览。|
| `argvus virtualization [environment]` | 进程内 | 显示本机的虚拟化平台，物理硬件上显示 `none`。`environment` 显示虚拟机的会话变量（`ARGVUS_VIRTUALIZATION`、`ARGVUS_VM_RENDERER`、`AQ_NO_MODIFIERS`，以及软件渲染时的 `LIBGL_ALWAYS_SOFTWARE` 和 `ARGVUS_LOW_POWER`）。请参阅[虚拟机](/docs/user-guide/virtual-machines/)。|
| `app-profiles-yazi-keymap` | 私有可执行文件 | 键位映射助手。|
| `argvus notifications`, `displayctl`, `taskbar-actions` | 私有可执行文件 | 通知、显示和任务栏操作。|
| `argvus setup [options]` | 进程内 | 将打包的默认值复制到用户配置中。见下文。|

通知指示器通过 `argvus notifications taskbar --follow` 跟踪 Dunst 的勿扰模式。无法监听事件时，任务栏每两秒运行一次原有的状态查询命令。

录制指示器通过 `argvus capture video status --taskbar --follow` 获取状态，每次状态变化输出一行 JSON。无法监控事件时，任务栏每秒运行一次 `argvus capture video status`。

参数将原样转发，包括空格和空值。标准输入、输出、错误、信号和退出状态属于运行的命令。未知名称会提示运行 `argvus --help`。进程内运行的命令会拒绝非有效 UTF-8 的参数（退出状态为 2），而不会传递修改过的值；运行单独程序的命令会接收未经更改的字节。

## 标志和别名

这些名称存在是为了让按键绑定、桌面条目和旧脚本继续工作。在新代码中，建议优先使用子命令形式。

| 标志或别名 | 等效 |
| --- | --- |
| `--control-center`, `--about`, `--default-apps` | `control-center`（包括 `about` 和 `apps` 页面） |
| `--printers`, `argvus printers` | `control-center printers` |
| `--displays`, `--monitors` 页面 | `control-center displays` |
| `--network-interfaces` | `control-center network interfaces` |
| `--system-monitor`, `--terminal`, `--game-snake` | `system-monitor`, `terminal`, `game-snake` |
| `--calendar`、`--removable-devices`、`--storage` | `taskbar-calendar`，`removable-devices` |
| `--focus`，`--clock` | `focus`，`clock` |
| `--spf`，`--superfile` |文件管理器(`spf`) |
| `--yazi`，`--yazy` |文件浏览器(`yazi`) |
| `--setup` | `setup` |
| `--start-desktop` |开始 `tty`（不转发任何参数）|
| `--version`，`-V`，`version` |打印 `ARGVUS <version>` |
| `help`、`--help`、`-h` |打印用法 |
| `networkctl`，`bluetoothctl` | `network`，`bluetooth` |
| `widget-telemetry-toggle`，`widget-telemetry-block` | `widget-telemetry toggle`，`widget-telemetry block` |
| `theme-switch` | `config theme-apply` |
| `effects-toggle` | `config effects` |

控制中心接受旧版页面标志作为其第一个参数，并将它们映射到页面名称。示例：`--apps` 变为 `apps`、`--keyboard-layout` 变为 `locale`、`--hostname` 变为 `system`。

## Hyprland 脚本命令

这些运行打包脚本，并被 Hyprland 配置使用：

`scratchpad`, `spaces-switch`, `toggle-sidebar`, `brightness-switch`, `toggle-mode`, `keep-awake [status|status-json|on|off|toggle]`, `hypr-power-menu`。

`argvus hypr-screenshot` 是 `argvus capture` 的旧名称，其选项会转换为 `argvus capture` 的选项。你的用户副本 `hypr-screenshot.sh` 只会替代这一路由。参见 [ARGVUS Capture](#argvus-capture)。

用户配置中的脚本会覆盖打包脚本。查找顺序与 hyprland. 查找顺序:先是用户的配置副本，然后是 ARGVUS 数据副本，再是状态副本，然后是生成的副本，最后才是  `hyprland.lua` `/usr/share/argvus` 下的打包文件。

## ARGVUS Emoji

`.desktop`: `/usr/share/applications/argvus-emoji.desktop` · `Exec=argvus emoji-picker` · `Icon=argvus-emoji`.

`argvus emoji-picker` (`Super + .`). ←↑↓→  Tab   / 按名称或关键词搜索   Enter 插入   Ctrl+C 复制   Ctrl+D 收藏   Esc.

选择器默认打开“全部”标签页。左右方向键切换类别。终端版（`--tui`）中，Tab 依次在列表、插入、复制、收藏之间循环切换焦点，Shift+Tab 反向切换。Enter 执行焦点所在的按钮；在列表中则插入表情。焦点在按钮上时，左右方向键选择肤色。上下方向键在表情列表中移动。

## 示例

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
## 设置

`argvus setup` 将 `/usr/share/argvus/<app>` 中的打包默认值复制到 `~/.config/argvus/data/<app>` 中，以便您可以自定义它们。它从不编辑打包的文件。

```sh
argvus setup --copy <app>          # copy one packaged app
argvus setup --copy-all            # copy every packaged app directory
argvus setup --copy <app> --force  # back up the existing destination first
argvus setup --copy <app> --dry-run
```
已存在的目标会被报告并保持不动，除非提供 `--force`。使用 `--force` 时，现有目录会在复制前重命名为 `<name>.bak-<timestamp>`。

`argvus` 应用程序是特殊的：它会将其打包目录的内容复制到配置根目录。因为在设置运行时配置根目录已存在，`--copy argvus` 在当前代码中需要 `--force`。

设置在更改任何内容之前会验证每个选项。无效的应用程序名称（为空、以 `.` 开头或包含 `/`）将被拒绝。

## 会话和重新加载

`SUPER + SHIFT + R` 运行 `argvus sessionctl reload`。会话控制器应用生成的配置并仅重启其拥有的组件。它不会将 `/usr/share/argvus` 复制到主目录，也不会替换格式错误的 JSON 文件。

## 夜灯

打开 **桌面与输入 > 显示 > 夜间模式** 或运行 `argvus control-center displays night-light`。通过 `argvus config display night-light` 配置色温、手动激活和固定本地计划。有关命令、状态和运行时要求，请参见 [夜间模式](/docs/user-guide/night-light/)。

`argvus tui-terminal --frame TITLE FOOTER COMMAND [ARG...]` 在共享的 ARGVUS 终端框架中运行交互式命令。Ctrl+E 关闭该框架；调用者提供本地化页脚。在终端中使用此命令，或将其作为传递给 `argvus tui-terminal --term kitty -- ...` 的命令。 框架始终捕获鼠标并保留 10,000 行历史。命令请求鼠标报告时，框架会把点击、拖动和滚轮事件转发给它。否则，滚轮会滚动主屏幕上命令的框架历史（标题栏显示 “↑ N”，即向上回滚的行数），并把方向键发送给全屏命令。左键拖动会选择内容区域中的文本，松开按键时复制到剪贴板。键入按键或粘贴会返回实时屏幕。

`argvus tui-terminal --term kitty --profile ai-agents` 使用专用的 Kitty 配置，带隐藏标签页，仅有剪贴板快捷键。调用者提供命令和标题；窗口位置由 `argvus-ai` 类的 Hyprland 规则处理。

## 启动器与搜索

`argvus control-center launcher` · `argvus launcher`

`argvus config get /launcher --effective`

配置搜索: 收藏, 显示最近文件, 索引文件名, 索引文件夹, 排除文件夹, 暂停索引, 包含隐藏文件, 减少动画.

`argvus launcher-engine serve`: JSON Lines. `argvus control-center --search-catalog`: JSON. `argvus control-center --search-id ID`. `argvus projects list --resolved`.

从应用启动器打开： **ARGVUS Theme Selector** · **ARGVUS Layout Mode**.

**ARGVUS Layout Mode** (`argvus layout-mode-menu`) (SUPER + Shift + M). 选择布局模式、窗口排列方式和任务栏位置。 **Tab**: Sticky / Spaced ⇄ Tile / Floating · Top / Bottom. **↑ / ↓ / ← / →**: 选择. **Enter**: 应用. **Esc**: 关闭. 应用布局时会保留当前壁纸。

主题和模式选择器在自身窗口中显示应用进度，不显示会话加载画面。重新加载前先准备任务栏的最终位置；必要的重启合并为一次systemd事务。

`argvus-lifecycle` · `SUPER + Esc`

`argvus lock` · Hyprlock

ARGVUS Lifecycle 遵循窗口实际的圆角半径和 Hyprland 的全局模糊设置。启用动画时始终使用淡入淡出。

Lifecycle 打开时，会阻止所有显示器上的桌面点击和滚动，并暂停 Hyprland 的常规快捷键。

## ARGVUS Keybindings

`argvus keybindings` · `SUPER + Shift + ?`

`↑ / ↓` 导航 · `Tab` 切换面板 · `/` 搜索 · `Esc` 关闭

面板圆角遵循控制中心或模式选择器中设置的圆角大小。

**ARGVUS 剪贴板** · `argvus clipboard` · `Super + H` · `↑` `↓` (导航) · `/` (搜索) · `Enter` (复制) · `Delete` (清除历史记录) · `Esc` (关闭)

**ARGVUS 剪贴板 (TUI)** · `argvus clipboard --tui` · `↑` `↓` (导航) · 直接输入 (搜索) · `Enter` (复制) · `Ctrl+D` (清除历史记录) · `Esc` (关闭)

**ARGVUS 锁屏等待时间** · `argvus idle-timeout` · `Super + Shift + L` · `↑` `↓` (导航) · `Enter` (选择) · `Esc` (关闭)

**ARGVUS 天气** · `argvus weather` · `Super + Shift + W` · 当前 · 未来24小时 · 7天

- `argvus weather --gui` · 逐小时 / 逐日 · Tab 选项卡 · ←/→ 导航 · R 刷新 · L 位置 · U 温度单位 · Esc 关闭
- `argvus weather --tui` · 当前 / 未来24小时 / 7天 · `Tab` / `← →` 标签页 · `↑ ↓` 滚动 · `R` 刷新 · `L` 位置 · `Esc` 关闭

位置 · `argvus weather-location`

**操作** → **温度单位** · `Enter` · °C ↔ °F

## ARGVUS 密码生成器

**ARGVUS 密码生成器** · `argvus password-generator` · `Super + Shift + P` · 启动器 → **ARGVUS Password Generator**

Control Center → 外观 → 应用风格 → 应用程序界面 → ARGVUS Password Generator · TUI (默认) / GTK

- **随机** · 8–100 字符数 · 数字 · 符号
- **单词** · 3–20 段数 · 首字母大写 · 使用完整单词
- **PIN** · 3–12

`↑` `↓` / `Tab` 导航 · `←` `→` 选择密码类型 / 字符数 / 段数 · `Enter` / `Space` 切换

`C` **复制密码** · `R` **重新生成密码** · `Esc` 关闭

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

按 Enter 在独立窗口中打开代理并关闭选择器。

### ARGVUS Calculator (TUI)

```sh
argvus calculator --tui
argvus calculator --gui
```

- `F2` · ⚙
- `F3` · 历史记录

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

方向键移动选择；`/` 或直接输入开始搜索；`Enter` 选择；`Tab` 在搜索和网格之间切换；`Esc` 先清除搜索，再返回，最后关闭。

### ARGVUS TUI

ARGVUS TUI 应用在居中的无标签页浮动窗口中打开。启用透明和模糊效果时，启动器的背景会模糊。

**ARGVUS Emoji (TUI)** · 110 × 28 单元格

`Enter` 插入 · `Ctrl+C` 复制

可点击分类、表情、收藏星标或按钮；鼠标滚轮可滚动列表。

## ARGVUS Capture

```text
argvus capture
argvus capture image [region|window|monitor|all] [--delay SECONDS] [--cursor] [--copy|--save|--annotate]
argvus capture video [toggle|stop|status] [region|window|monitor]
argvus capture text [region|window|monitor] [--lang LANGUAGE] [--stdout]
argvus capture history [--gui|--tui]
argvus capture video status --taskbar --follow
```

`argvus capture` 打开覆盖层。`region` 会以对应模式打开覆盖层。`window`、`monitor` 和 `all` 会立即执行：`image` 截取图片，`video toggle` 开始或暂停录制，`text` 读取文字。`video stop` 保存录制。`video status` 输出一行状态，`video status --taskbar --follow` 输出任务栏状态流。除非给出 `--gui` 或 `--tui`，否则 `history` 会使用外观中选择的界面打开截图历史。

`--delay` 接受 `0`、`3`、`5` 或 `10` 秒。`argvus capture --help` 输出用法说明。按键、偏好设置和文件见 [ARGVUS Capture](/docs/components/argvus-capture/)。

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

通过 `--lang` 指定模型代码只影响本次捕获，已保存的设置保持不变。

`tesseract` · `tesseract-data-eng` · `tesseract-data-por` · `grim`

不带 `--active-window` 或 `--region` 运行 `argvus ocr` 时，它会向 ARGVUS Capture 请求区域。该区域在 ARGVUS Capture 的文字模式中选择。不使用 `slurp`。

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

## 听写 · whisper.cpp


```text
argvus dictation language pt
argvus dictation toggle
argvus dictation stop
argvus dictation cancel
argvus dictation status
```

`auto` · `en` · `pt`

`argvus dictation model import FILE`

**语音识别** · GTK / TUI. 在应用程序界面设置中选择转写查看器。录音指示器始终使用 GTK。

- GTK · `Enter` 停止 · `Esc` 取消
- GTK / TUI · `Enter` 复制 · `Esc` 关闭
  > 你还没有复制转写文本。确定要关闭窗口吗？

麦克风已静音。请取消静音后再使用听写。

### 辅助工具 · `argvus-assistive-tools`

- 屏幕阅读器 (Orca) · `Super+Ctrl+S` · `argvus screen-reader toggle`
- 语音识别 (Whisper) · `Super+Ctrl+D` · `argvus dictation toggle`

如果 Orca 正在运行，更改 ARGVUS 界面语言时它会自动重启。
