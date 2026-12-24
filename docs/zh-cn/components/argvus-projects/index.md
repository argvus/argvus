---
title: 项目
description: 通过 argvus 项目，项目选择器和项目配置。
---
`argvus projects` 列出并打开你的项目。它是 `argvus` 包的一个正在进行中的命令，而 `SUPER + O` 打开选择器。

## 命令

```text
argvus projects [--gui|--tui]      选择项目 (SUPER + O)，使用所选界面
argvus projects open SELECTOR      open a project by position, full path or unique name
argvus projects add [--root] DIR   add a project, or a root holding projects
argvus projects remove DIR         remove a project or root
argvus projects list               print configured roots and paths
argvus projects pick [PROMPT]      print the path picked from the list, for other tools
```
## 界面

`argvus projects` 会在 Control Center → 外观 → 应用风格 → 应用程序界面 → **ARGVUS Projects** 中所选的界面打开列表（默认为 TUI）。`--gui` 和 `--tui` 可为单次运行选择界面。`argvus projects pick` 也遵循同一设置。

TUI 在 1060×700 的浮动窗口中打开。输入可筛选；↑ 和 ↓ 选择；Tab 和 Shift+Tab 在列表与按钮之间切换；← 和 → 在按钮间移动；Enter 运行焦点按钮；Esc 关闭。鼠标点击和滚轮同样可用。详情面板显示路径、Git 分支和快捷键。按钮为**打开**和**复制路径**。

## 什么是项目

项目是配置（`/projects/paths`）中列出的目录，或`/projects/roots`中列出的根目录的子目录。最多列出九个项目：`SUPER + CTRL + N`快捷方式的数量。打开一个项目会聚焦其Hyprland工作区。第一次打开项目时，ARGVUS会启动一个终端，并在其中启动`/projects/editor`中设置的编辑器。

配置通过`argvus config`进行读取和写入，因此控制中心和终端看到的是相同的列表。

## 项目工作区与任务栏

Open project workspaces appear in the workspace row. The active project shows its friendly label, path and shortcut in the tooltip. Inactive project workspaces stay hidden; the suitcase icon continues to list open projects across monitors.

将鼠标悬停在实用工具中 AI 代理旁边的「项目」文件夹上，即可查看所有显示器上打开的项目。点击项目即可切换到对应的工作区。

规范目录路径决定稳定的工作区身份；更改列表顺序会更改快捷方式，而不是工作区。具有相同目录名称的项目保持独立，对指向同一目录的符号链接会去重。终端和编辑器的启动明确针对项目的工作区。重复使用现有进程/窗口的编辑器可能会保留该应用程序自身的工作区行为。

更新前打开的工作区会保留其现有的窗口和本地名称。更新后打开项目将使用其新的基于路径的身份；在方便的时候关闭旧项目窗口。不会尝试自动关联或移动，因为旧名称不能可靠地识别目录。对于重复的目录名称，请使用选择器、编号或完整的规范路径，而不是模糊的名称。

打开项目会根据配置的项目列表和翻译原子性地重新生成 `$XDG_RUNTIME_DIR/argvus/project-workspaces.json`。这是用于工作区标签和工具提示的会话元数据，而不是配置；请勿编辑。更改列表或语言后重新打开项目以刷新其标签。请同时更新 `argvus` 和 `argvus-shell`，以及 `argvus-shell` 配置，以进行此集成。

## 项目

`argvus projects list --resolved` → `argvus launcher`

主启动器采用 Quickshell/QML 和本地 Rust 搜索引擎，可查找应用、窗口、设置、操作、项目、SSH 主机、文件和快捷键。文件索引默认关闭，需明确选择文件夹。仅索引名称和路径，不读取文档内容。最近文件来自 XDG 记录。默认排除隐藏文件，不跟随目录符号链接。

`Super + O` 在所选界面（默认为 TUI）中打开选择器。 **按名称或路径搜索**. `↑` / `↓` · `Enter` · `Esc`
