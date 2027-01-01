---
title: ARGVUS Capture
description: 截图、屏幕录制、文字和二维码识别、固定图片以及截图历史，全部可通过键盘或鼠标完成。
---

ARGVUS Capture 用于截取屏幕图片和录制屏幕。它还可以从图片中读取文字和二维码。它替代了旧的 `hyprshot` 脚本。它可以处理区域、窗口、显示器或所有显示器。

使用 **Print** 打开它，或运行：

```sh
argvus capture                 # 以图像模式打开覆盖层
argvus capture image window    # 立即截取当前聚焦的窗口
argvus capture video toggle    # 开始或暂停录制当前聚焦的显示器
argvus capture text region     # 选择一个区域并读取其文字
argvus capture history --gui   # 以窗口形式打开历史记录
```

覆盖层会覆盖整个屏幕。选择模式和范围，然后按 **Enter** 或双击选区。

## 命令

```text
argvus capture
argvus capture image [region|window|monitor|all] [--delay SECONDS] [--cursor] [--copy|--save|--annotate]
argvus capture video [toggle|stop|status] [region|window|monitor]
argvus capture text [region|window|monitor] [--lang LANGUAGE] [--stdout]
argvus capture history [--gui|--tui]
```

- 不带范围的 `image`，或带 `region` 的 `image`，会打开覆盖层。带 `window`、`monitor` 或 `all` 时，会立即截图。
- `--delay` 接受 `0`、`3`、`5` 或 `10` 秒。会先显示倒计时。
- `--cursor` 会把指针包含在图片中。
- `--copy`、`--save` 和 `--annotate` 仅对本次截图选择操作。不带这些选项时，立即截图（`window`、`monitor` 或 `all`）会被保存并复制。在覆盖层中选择区域时，使用偏好设置中设置的操作。
- 不带范围的 `video toggle` 录制当前聚焦的显示器。`video region` 以视频模式打开覆盖层。`video window` 录制当前聚焦的窗口。录屏不支持 `all`。
- `video stop` 停止录制并保存文件。
- `video status` 输出一行状态。`video status --taskbar --follow` 在状态每次变化时输出一行 JSON。任务栏使用这种形式。
- `text` 读取所选区域的文字。`--lang` 接受语言代码，例如 `por`。`--stdout` 会输出文字，而不是显示。
- `history` 列出截图。其界面遵循外观中的设置。参见[历史记录](#历史记录)。

`argvus capture --help` 会输出用法说明。

## 键盘快捷键

默认快捷键列在[键盘快捷键](/docs/argvus-hyprland/keyboard-shortcuts/)中。

| 快捷键 | 操作 |
| --- | --- |
| `Print` | 打开 ARGVUS Capture |
| `SHIFT + Print` | 打开截图历史记录 |
| `SUPER + Print` | 截取当前聚焦的窗口（无需点击） |
| `SUPER + Shift + Print` | 截取当前聚焦的显示器 |
| `SUPER + Ctrl + Print` | 读取文字（`argvus ocr`，参见[文字和二维码](#文字和二维码)） |
| `SUPER + G` | 开始、暂停或继续屏幕录制 |
| `SUPER + Shift + G` | 停止并保存录制 |

## 覆盖层中的按键

每个按键只在所示模式中生效。未列出某模式的按键在该模式中不起作用。

| 按键 | 操作 | 模式 |
| --- | --- | --- |
| `1` | 图像模式 | 全部 |
| `2` | 视频模式 | 全部 |
| `3` | 文字模式 | 全部 |
| `R` | 区域 | 全部 |
| `W` | 窗口 | 全部 |
| `M` | 显示器 | 全部 |
| `A` | 所有显示器 | 图像 |
| `D` | 延迟：在 0、3、5 和 10 秒之间循环 | 全部 |
| `K` | 包含指针 | 图像 |
| `O` | 录制中的系统声音 | 视频 |
| `N` | 录制中的麦克风 | 视频 |
| `L` | 文字语言 | 文字 |
| `C` | 复制图片 | 图像 |
| `S` | 保存并复制图片 | 图像 |
| `E` | 标注 | 图像 |
| `T` | 提取文字 | 图像 |
| `Q` | 读取二维码 | 图像、文字 |
| `P` | 将图片固定到屏幕 | 图像 |
| `H` | 打开历史记录 | 全部 |
| `?` 或 `F1` | 显示帮助 | 全部 |
| `Esc` | 返回 | 全部 |
| `Enter` | 执行该模式的主要操作 | 全部 |
| 方向键 | 移动十字线、选区或目标 | 全部 |
| `Ctrl` + 方向键 | 移动一个像素 | 全部 |
| `Shift` + 方向键 | 调整选区大小 | 全部 |
| `Space` | 设置第一个角，然后设置第二个角 | 全部 |
| `Tab` | 下一个窗口、显示器或控件 | 全部 |

字母键大小写均可。如果 **选择区域之后** 设置为 **等待操作键**，选择区域后请按其中一个操作键（`C`、`S`、`E`、`T`、`Q` 或 `P`）。在文字模式中，`Enter` 读取文字。在视频模式中，`Enter` 开始录制。

## 鼠标

鼠标的功能与键盘相同。

- 移动指针可高亮窗口或显示器。
- 拖动可选择区域。在选区内拖动可移动它，拖动其边缘可调整大小。
- 双击可确认高亮的区域。
- 右键单击可返回。

## 图像

- **复制** 将图片放入剪贴板。
- **保存并复制** 保存 PNG 文件并复制它。如果文件无法保存，图片仍会留在剪贴板中，并显示提示消息。
- **标注** 保存图片并在标注编辑器（`satty`）中打开。原始文件不会被修改。标注副本保存在其旁边，名称中包含 `- annotated`。
- **提取文字** 和 **读取二维码** 在下文说明。
- **固定** 保存图片，并在其他窗口上方的小窗口中显示。参见[固定](#固定)。
- **延迟** 在截图前等待，并显示倒计时。倒计时期间再次启动 ARGVUS Capture 会取消倒计时。点击倒计时也会取消它。

每次保存图片后都会显示一条通知。通知提供 **打开**、**打开文件夹** 和 **标注**。

## 录制

- 按 `2` 打开视频模式。选择区域并按 **Enter**。细边框会标出被录制的区域。
- **SUPER + G** 录制当前聚焦的显示器。再按一次暂停，再按一次继续。
- **SUPER + Shift + G** 停止录制并保存文件。随后会显示通知，提供 **打开** 和 **打开文件夹**。
- 录制使用 `gpu-screen-recorder` 写入。即使启动它的命令已结束，录制仍会继续。
- 声音和麦克风会混合为一条音轨。可在覆盖层中用 `O` 和 `N` 开关，也可在偏好设置中开关。

**已知限制：** 窗口录制会记录窗口所在的位置。窗口移动时，录制区域不会跟随它。

任务栏指示器显示录制状态。其工具提示还会说明何时正在录制麦克风。

## 文字和二维码

- **文字** 需要可选软件包 `argvus-assistive-tools` 以及至少一种 Tesseract 语言。缺少这些时，覆盖层会显示："Install argvus-assistive-tools and a Tesseract language to extract text"。
- 不带 `--stdout` 时，文字由 `argvus ocr` 显示。带 `--stdout` 时，文字会被输出。
- 在文字模式中按 `L`，或使用 `--lang`，可为一次截图选择其他已安装的语言。已保存的语言不会改变。
- **SUPER + Ctrl + Print** 运行 `argvus ocr`。选择区域时会以文字模式打开 ARGVUS Capture。仅当安装了辅助工具时才会创建该快捷键。
- **二维码：** `Q` 读取图片中的二维码。二维码内容会以文字形式显示在窗口中。它们从不会被自动打开，因为二维码可以包含任何地址。如果未找到二维码，通知会说明这一点。

## 固定

固定的图片是一个带有自身类名的普通窗口。Hyprland 会将其设为浮动并固定，因此常用的窗口快捷键也可用于它。

在固定的窗口中：

| 按键 | 操作 |
| --- | --- |
| 方向键 | 移动图片 |
| `+` 或 `-` | 放大或缩小 |
| `C` | 复制图片 |
| `E` | 标注图片 |
| `Esc` 或 `Q` | 关闭固定的窗口 |

## 历史记录

`argvus capture history` 按从新到旧的顺序列出两个文件夹中的图片和录制。其界面在 控制中心 → 外观 → 应用程序样式 → 应用程序界面 → **ARGVUS Capture** 中设置。

- **图形界面** 打开一个窗口。
- **终端**（默认）打开一个终端窗口。

两种界面中的按键相同：

| 按键 | 操作 | 适用于 |
| --- | --- | --- |
| `1` | 显示全部 | 图片和录制 |
| `2` | 只显示图片 | 图片 |
| `3` | 只显示录制 | 录制 |
| `/` | 按名称或日期搜索 | 图片和录制 |
| `N` | 开始新截图（历史记录会先关闭） | 全部 |
| `Enter` | 用默认应用打开文件 | 图片和录制 |
| `F` | 打开其所在文件夹 | 图片和录制 |
| `C` | 复制图片 | 仅图片 |
| `E` | 标注图片 | 仅图片 |
| `P` | 将图片固定到屏幕 | 仅图片 |
| `Delete` | 确认后将文件移到回收站 | 图片和录制 |
| `Esc` | 先清除搜索内容，再按一次关闭历史记录 | 全部 |

`1`、`2`、`3` 用于筛选列表，两种界面相同。按 `/` 开始搜索，可按名称或日期匹配。日期只按天输入，格式为 `YYYY-MM-DD`，不包含时间。输入多个词时，每个词都必须匹配。按方向键会回到列表，并保留搜索内容。

`Enter` 会使用控制中心 **默认应用程序** 页面中设置的图片查看器或视频播放器打开文件。在终端界面中，历史记录保持打开，应用程序会以浮动窗口显示在它前面。图形界面位于所有窗口之上，因此打开文件时会关闭。

鼠标：两种界面中，筛选、搜索和按键提示都可以点击。在终端中，单击可选择一行，再次单击已选中的行即可打开，滚轮移动选择。在图形界面中，双击可打开文件。

对录制使用 `C`、`E` 和 `P` 不会有任何效果，历史记录会显示一条消息。两种界面中，**Delete** 都会要求确认。在窗口中，**Esc** 会先取消确认。在终端中，方向键、`Page Up`、`Page Down`、`Home` 和 `End` 可在列表中移动。

历史记录只列出两个截图文件夹中直接包含的图片和录制，子文件夹及其他文件夹不会列出。更改文件夹设置后，旧的截图仍保留在磁盘上，但不会出现在列表中。

## 偏好设置

偏好设置位于 **控制中心 → 工具和诊断 → Capture**，或运行 `argvus control-center capture`。页面分为两组：**图像** 和 **录屏**。每次更改都会立即保存。它们存储在配置的 `/extensions/capture` 下。

| 页面上的标签 | 存储键 | 默认值 | 选项（存储值） |
| --- | --- | --- | --- |
| 选择区域之后 | `region_action` | 标注 | 标注（`annotate`）、保存并复制（`save`）、复制（`copy`）、等待操作键（`ask`） |
| 在图像中包含指针 | `show_cursor` | 关 | 开（`true`）、关（`false`） |
| 延迟 | `delay` | 无延迟 | 无延迟（`0`）、3、5 或 10 秒（`3`、`5`、`10`） |
| 图像文件夹 | `image_directory` | 图片文件夹 → `Screenshots` | 绝对路径或 `~/...` |
| 帧率 | `video_fps` | 60 | `30`、`60` |
| 文件格式 | `video_format` | MKV | `mkv`、`mp4` |
| 录制系统声音 | `system_audio` | 开 | `true`、`false` |
| 录制麦克风 | `microphone` | 未静音时 | 未静音时（`auto`）、始终（`on`）、从不（`off`） |
| 录屏文件夹 | `video_directory` | 视频文件夹 → `Screen recordings` | 绝对路径或 `~/...` |

- **未静音时** 在存在默认输入设备且未静音时录制麦克风。**始终** 在存在默认输入设备时录制。**从不** 不录制。
- 为空或为相对路径的文件夹偏好会被忽略，并使用默认文件夹。
- 无效的值会回退到默认值。其他偏好仍然生效。
- 文件夹偏好只改变新文件的保存位置。已有文件不会被移动。

## 文件和文件夹

未选择文件夹时，文件会保存到 XDG 用户文件夹中：

| 类型 | 文件夹（英文名） | 文件名 |
| --- | --- | --- |
| 图片 | `Pictures/Screenshots` | `Screenshot 2026-12-26_13-00-00.png` |
| 标注图片 | 同一文件夹 | `Screenshot 2026-12-26_13-00-00 - annotated.png` |
| 录制 | `Videos/Screen recordings` | `Screen recording 2026-12-26_13-00-00.mkv`（或 `.mp4`） |

- 文件夹名称来自翻译，此处以英文显示。文件夹不存在时会自动创建。
- 文件永远不会被替换。若名称已被使用，则会添加编号，例如 `Screenshot 2026-12-26_13-00-00 (2).png`。
- 文件只有在完整写入后才会出现。
- 录制状态保存在缓存 `$XDG_CACHE_HOME/argvus/hypr`（或 `~/.cache/argvus/hypr`）中。任务栏会读取它。请勿编辑这些文件。

## 与 hypr-screenshot 的兼容性

`argvus hypr-screenshot` 仍然可用。它会调用 `argvus capture`：

| 旧选项 | 现在 |
| --- | --- |
| `--image-region` | `argvus capture image region` |
| `--image-window` | `argvus capture image window` |
| `--image-full` | `argvus capture image monitor` |
| `--video-full` | `argvus capture video toggle` |
| `--video-full-stop` | `argvus capture video stop` |
| `--video-full-status` | `argvus capture video status` |
| `status --taskbar --follow` | `argvus capture video status --taskbar --follow` |

你的用户配置中的 `hypr-screenshot.sh` 副本只会替代此路径。默认快捷键和任务栏不会使用该副本，它们直接调用 `argvus capture`。

## 软件包

ARGVUS Capture 使用以下程序：

- `grim` 截取图片。
- `satty` 编辑标注。
- `gpu-screen-recorder` 录制屏幕。
- `wl-clipboard`（`wl-copy`）写入剪贴板。
- `xdg-user-dirs` 提供图片和录制的文件夹。
- `libnotify`（`notify-send`）显示通知。
- `libpulse`（`pactl`）检查麦克风。

`argvus` 软件包依赖 `grim`、`satty`、`gpu-screen-recorder`、`xdg-user-dirs`、`libnotify` 和 `libpulse`。`argvus-desktop` 软件包依赖 `wl-clipboard`。`argvus-assistive-tools` 是可选的，仅文字识别需要它。

## 故障排除

- **覆盖层无法打开，或显示 layer shell 错误。** ARGVUS Capture 需要支持 layer-shell 的合成器。Hyprland 提供该支持。
- **无法截取图片。** 检查是否安装了 `grim`，以及 Hyprland 是否正在运行。
- **标注无效。** 检查是否安装了 `satty`。
- **文字读取提示安装 argvus-assistive-tools。** 安装可选软件包和一种 Tesseract 语言。然后运行 `argvus ocr languages` 列出已安装的语言。
- **录制无法开始。** 录制程序必须在 10 秒内打开其文件。如果屏幕由处理器绘制（软件渲染，例如 `llvmpipe`），ARGVUS 会提示录制需要 GPU。这在没有 3D 加速的虚拟机中很常见：请在虚拟机设置中开启 3D 加速。检查是否安装了 `gpu-screen-recorder`，并运行 `argvus capture video status` 查看状态。
- **录制提示未保存。** 检查文件夹的剩余空间。停止较长的录制可能需要长达两分钟。
- **麦克风未被录制。** 在偏好设置中检查 **录制麦克风**。使用 **未静音时** 时，必须存在默认输入设备且其未静音。请检查任务栏工具提示。
- **固定的图片无法关闭。** 单击固定的窗口，然后按 **Esc** 或 **Q**。
- **偏好设置未生效。** 该值可能无效。无效值会回退到默认值。请在控制中心中重新设置该偏好。

## 相关

- [键盘快捷键](/docs/argvus-hyprland/keyboard-shortcuts/)
- [任务栏](/docs/argvus-shell/taskbar/)
- [命令行](/docs/reference/command-line/)
- [控制中心](/docs/components/argvus-control-center/)
