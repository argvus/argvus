---
title: 迎宾员
description: 在 argvus 包中提供的登录问候程序 greetd 启动。
---
`argvus-greeter` 是 greetd 的登录问候界面。它是一个键盘优先的终端前端，可以发现已安装的 Wayland 会话，显示带头像的帐户，并为所选帐户应用活动的 ARGVUS 主题。

它是 `argvus` 软件包的一部分，这是桌面环境的单个软件包。其源代码位于 `crates/argvus-greeter` 的 `argvus` 仓库中，作为根 Cargo 工作区的一部分，并且与 `argvus` 的其余部分一起构建。

问候界面本身不进行用户认证。greetd 通过 PAM 处理认证。启动器使用 `argvus tui-terminal` 打开问候界面，因此问候界面不需要单独的终端程序。

问候界面配置文件安装在 `/etc/argvus` 下。使用 `argvus greeter-setup --help` 查看软件包提供的设置选项。`--enable` 和 `--now` 会重新安装 `/etc/greetd/config.toml`，但保留现有的 `[initial_session]` 段（在 **System Administration > Users & Groups > Users** 中设置的自动登录），并输出 `Kept automatic login from the previous greetd config`。
有关登录流程，请参阅 [Sessions](/docs/user-guide/sessions/)。

会话从 `/usr/share/wayland-sessions` 和 `/usr/share/xsessions` 中发现。只有同时安装了 `startx`（软件包 `xorg-xinit`）和 `Xorg`（软件包 `xorg-server`）时才会显示 X11 会话，并通过 `startx` 启动。无法读取的会话目录和条目会被跳过并记录日志，因此一个损坏的 `.desktop` 文件不会隐藏其他会话。`XDG_CURRENT_DESKTOP` 接收会话的全部 `DesktopNames`（以 `:` 连接），`XDG_SESSION_DESKTOP` 接收第一个。

`greeter.toml` 中 `[session]` 部分的 `default` 值只会选中一个会话：先按 id（`.desktop` 文件名）匹配，然后按名称，最后按 `DesktopNames`。例如 `default = "hyprland"` 会选中普通的 Hyprland，而不是 ARGVUS。如果 `default` 为 `argvus` 但未安装 ARGVUS 会话，则会选中另一个 Hyprland 会话。

无效或无法读取的 `greeter.toml` 不会阻止登录：问候程序使用默认值启动，并在状态行显示警告。缺少的翻译目录会回退到内置的英文文本。如果登录界面意外关闭，会重新打开。连续五次失败后，问候程序的合成器会结束，greetd 会重新启动问候程序；至少运行过 60 秒的登录界面会重新开始计数。

登录交接套接字使用内核对等凭据授权每个客户端。只有 root、辅助程序所有者以及通过 greetd 认证的账户可以发送控制命令。即使套接字允许跨用户连接，其他本地账户也会被拒绝。准备好的 DRM 帧会与获取主控权的描述符共享；辅助程序会在获取到该描述符后才接管显示屏。所有活动显示器上都会显示旋转器。

当认证字段获得焦点时，可打印字符（包括 `j` 和 `k`）会输入到响应中。Tab 和 Shift-Tab 可切换焦点；Backspace 删除最后一个字符。这适用于秘密和非秘密提示。

按 Esc 会清除已输入的文本。若未输入任何内容，Esc 会取消正在进行的登录尝试（包括 PAM 仍在处理时），并把焦点移到账户列表。会话已开始启动后，该尝试无法再取消。在尝试进行中选择其他账户或其他会话，会取消该尝试，因此密码不会发送给之前选择的账户。

Ctrl+U 会清空认证字段；其他 Ctrl、Alt 或 Super 组合键不会输入任何字符。PAM 的消息（例如账户被锁定以及距离解锁还剩的分钟数）会与尝试结果一起保持可见。常见的 PAM 错误（账户锁定或过期、密码过期、尝试次数过多以及不允许登录）会被翻译。

启动时，登录界面会把系统中配置的键盘应用到其合成器上。键盘设置依次取自 `/etc/vconsole.conf` 中的 `XKB*` 值、`/etc/X11/xorg.conf.d/00-keyboard.conf`，最后取自 `/etc/vconsole.conf` 中的 `KEYMAP`（通过 `/usr/share/systemd/kbd-model-map` 转换）。仅当 `/etc/argvus/hyprland-argvus-greeter.lua` 中仍为 `kb_layout = "us"` 且没有变体时才会这样做。该文件中若设置了其他布局或变体，则保持不变。若系统中没有任何配置，或应用失败，布局保持原样，登录照常进行。要更改登录键盘，可运行例如 `localectl set-x11-keymap br abnt2`；新设置会在下次启动登录界面时生效。

密码输入框右下角会显示键盘图标和当前布局的名称，例如 `Portuguese (Brazil)`。开启大写锁定时，提示"大写锁定已开启"会取代图标旁的布局名称。提示大约在半秒内更新。如果合成器未报告任何键盘，则不显示任何内容。

账户列表会在你导航或调整终端大小时滚动，以保持所选账户可见。
