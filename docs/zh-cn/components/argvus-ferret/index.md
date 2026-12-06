# ARGVUS Ferret

如果 `argvus-ai` 中提供 ARGVUS Ferret，它会首先出现在 AI 代理菜单中。

ARGVUS Ferret 是一个在终端中与本地语言模型对话的应用。它用 llama.cpp 运行 GGUF 模型，也可以运行安装在 Ollama 中的模型。推理只在你的电脑上进行：Ferret 只通过回环接口与运行时通信，并拒绝 Ollama 的云端模型。

```bash
argvus ferret
argvus ferret --workspace /path/to/project
argvus ferret --help
argvus ferret -p "审查未提交的更改" --agent reviewer --permission read-only
```

`--workspace` 会打开一个项目目录，Plan 和 Build 可以读取和修改其中的文件。如果在终端之外启动 Ferret，例如从启动器启动，它会在终端窗口中打开。

## 软件包

| 软件包 | 必需 | 提供 |
|---|---|---|
| `argvus` | 是 | `argvus ferret` 命令。依赖 `llama-cpp`、`ollama` 0.40 或更高版本以及 `bubblewrap`。 |
| `argvus-ai` | 是 | 启用 Ferret，并将其加入启动器和 AI 菜单。缺少它时，`argvus ferret` 会停止并说明安装方法。 |
| `llama-cpp` | 是 | 运行 GGUF 模型的 `llama-server`，以及 `llama-cli`。 |
| `ggml` | 是 | llama.cpp 的张量库及其 CPU 后端。随 `llama-cpp` 一起安装。 |
| `ollama` | 是 | Ollama 运行时和 `ollama` 命令。 |
| `bubblewrap` | 是 | Build 所执行命令的沙盒。 |

```bash
sudo pacman -S --needed argvus-ai llama-cpp ollama
```

没有 GPU 后端时，两个运行时都在 CPU 上运行。卸载 `argvus-ai` 会保留会话和模型。

## GPU 加速

### 使用 Vulkan 的 llama.cpp

Vulkan 支持 AMD、Intel 和 NVIDIA GPU。请安装 llama.cpp 的 Vulkan 后端、Vulkan 加载器和你的 GPU 驱动。

| 软件包 | 用途 |
|---|---|
| `ggml-vulkan` | llama.cpp 的 Vulkan 后端。依赖 `ggml` 和 `vulkan-icd-loader`。 |
| `vulkan-icd-loader` | Vulkan 加载器，用于查找已安装的 Vulkan 驱动。 |
| `vulkan-radeon` | AMD GPU 的 Vulkan 驱动。 |
| `vulkan-intel` | Intel GPU 的 Vulkan 驱动。 |
| `nvidia-utils` | 使用专有驱动的 NVIDIA GPU 的 Vulkan 驱动。 |
| `vulkan-nouveau` | 使用开源 Nouveau 驱动的 NVIDIA GPU 的 Vulkan 驱动。 |
| `vulkan-tools` | 可选。提供用于检查驱动的 `vulkaninfo`。 |

```bash
sudo pacman -S --needed ggml-vulkan vulkan-icd-loader vulkan-radeon   # AMD
sudo pacman -S --needed ggml-vulkan vulkan-icd-loader vulkan-intel    # Intel
sudo pacman -S --needed ggml-vulkan vulkan-icd-loader nvidia-utils    # NVIDIA
```

检查 GPU 是否可见：

```bash
vulkaninfo --summary
llama-server --list-devices
```

```text
Available devices:
  Vulkan0: NVIDIA GeForce GTX 750 Ti (2294 MiB, 1030 MiB free)
```

在 Ferret 中，`/devices` 会显示同样的设备列表、llama.cpp 和 Ollama 的版本以及系统内存。选择设备以及放到该设备上的模型层数：

```text
/set --device=Vulkan0 -ngl=all
```

如果模型放不进显存，请减少层数，例如 `-ngl=20`。其余层在 CPU 上运行。`--device=none` 只使用 CPU。未设置设备时由 llama.cpp 自动选择；如果此时 `llama-server` 无法启动，Ferret 会建议使用 `--device=none` 或指定设备。

`ggml` 还列出了其他可选后端：`ggml-cuda`（NVIDIA CUDA）、`ggml-hip`（AMD ROCm）、`ggml-blas`（CPU 上的 BLAS）和 `ggml-openvino`（OpenVINO）。

### Ollama

`ollama-vulkan` 为 Ollama 增加 Vulkan 加速。它依赖 `ollama` 和 `vulkan-icd-loader`，使用上面列出的相同驱动。Arch Linux 还提供用于 NVIDIA CUDA 的 `ollama-cuda` 和用于 AMD ROCm 的 `ollama-rocm`。

```bash
sudo pacman -S --needed ollama-vulkan
```

Ferret 使用 `127.0.0.1:11434` 上的 Ollama 服务。如果服务未运行，Ferret 会启动 `ollama serve`，禁用云端模型并且一次只加载一个模型，退出时再将其停止。要让 Ollama 持续运行，请用 `sudo systemctl enable --now ollama` 启用其服务。放到 GPU 上的层数由 Ollama 决定；`/set -ngl=N` 可为 Ollama 模型设置 `num_gpu`。

### 示例：GTX 750 Ti

使用 GTX 750 Ti（2 GiB）和 Qwen2.5 3B Q4_K_M 时，设置 `Vulkan0`、3 个 GPU 层、4 个线程、2048 的上下文和 0.7 的温度：

```text
/set --device=Vulkan0 -ngl=3 -t=4 -c=2048 --temp=0.7
```

在 llama.cpp 中相同的设置为 `llama-cli -m model.gguf --device Vulkan0 -ngl 3 -t 4 -c 2048 --temp 0.7`。设置相同时，Ferret 显示的速度与 `llama-cli` 一致。

## 获取模型

用 llama.cpp 从 Hugging Face 下载 GGUF 模型。`-hf` 选项会在首次使用时把仓库和量化版本下载到 llama.cpp 的缓存中：

```bash
llama-cli -hf bartowski/Qwen2.5-1.5B-Instruct-GGUF:Q4_K_M
```

下载 Ollama 模型：

```bash
ollama pull qwen2.5-coder:1.5b
```

`/model` 或 `Alt+M` 打开模型选择器，其中列出：

- 模型目录中的 GGUF 文件，默认为 `$XDG_DATA_HOME/argvus/ferret/models/`（用 `/storage` 修改）；
- `~/.cache/huggingface/hub`、`~/.cache/llama.cpp` 以及 `$HF_HUB_CACHE` 或 `$HF_HOME/hub` 中的 GGUF 文件；
- 用 `/import` 添加的 GGUF 文件；
- 正在运行的 Ollama 中的模型。

分片的 GGUF 模型只在所有分片都存在时，以第一个分片显示一次。圆点标记当前模型。第二列显示 GGUF 描述或 Ollama 的详细信息。输入文字可筛选，Enter 选择，Esc 关闭。也可以直接输入 GGUF 的绝对路径或 Ollama 模型名称。Ferret 只使用本地 Ollama 模型：以 `:cloud` 或 `-cloud` 结尾的名称会被拒绝。

## 模式

| 模式 | 行为 |
|---|---|
| Chat | 默认模式。与 `llama-cli` 和 `ollama run` 一样，只发送你的消息和你设置的值，不附带工具，也不附带 Ferret 的指令。 |
| Plan | 列出、搜索和读取项目文件，并以 Markdown 计划作答。`!` 命令被禁用。 |
| Build | 按权限级别创建和修改文件并执行命令。 |

页脚显示当前模式。Shift+Tab 依次切换模式，`/chat`、`/plan` 和 `/build` 可直接选择模式。每个会话保留自己的模式；旧会话以 Chat 模式打开。给出计划后，F6 在 Build 中实施，F7 继续规划。在 Plan 和 Build 中由智能体回答，详见“智能体”。

在会话中首次用某个模型执行 Plan 或 Build 轮次时，Ferret 会检查模型大小：依据 GGUF 元数据中的参数量（`general.parameter_count` 或 `general.size_label`）、Ollama 报告的参数规模，或模型名称中的规模，如 `3B`。参数少于 70 亿的模型，会在每个会话中按模型显示一次警告，提示其可能无法胜任 Plan 和 Build 的文件工具，并建议使用 Chat 模式（Shift+Tab 或 `/chat`）。Plan 和 Build 仍可使用。无界面模式下，该警告与其他警告一样输出到标准错误。

### 工具

模型通过以下工具处理项目。Plan 可使用前四个和 `delegate`。

| 工具 | 作用 |
|---|---|
| `read` | 以带行号的形式读取文本文件，每次 400 行；模型用 `offset` 和 `limit` 请求后续行。 |
| `grep` | 在项目、目录或文件中搜索正则表达式，以 `路径:行: 文本` 形式返回，最多 200 条。 |
| `glob` | 按路径模式查找文件，例如 `src/**/*.rs`。 |
| `list` | 以树状显示目录，最多三层。 |
| `edit` | 在文件中替换一段精确文本。模型无需事先读取该文件。除非模型要求替换全部出现，否则该文本必须只出现一次。模型读取后已被改动的文件会被拒绝。模型传入空的 `old_string` 时，会填充空文件。 |
| `write` | 创建文件及缺少的目录，或整体替换模型已读取或写入过的文件。已存在的空文件会直接写入。模型未读取过的已有文件会被拒绝：文件不超过 2 KiB 时，其内容会返回给模型，重复调用即可替换；更长的文件须先读取。 |
| `delete` | 删除文件。 |
| `shell` | 按“权限”一节所述运行命令。 |
| `delegate` | 按“智能体”一节所述，把任务交给另一个智能体。 |

同一对话的前几轮中，Ferret 用 `write` 或 `edit` 创建或修改的文件，只要磁盘上的内容未变，就视为已读取，因此模型无需重新读取即可修改。对模型未读取过的文件执行 `edit`，不会使整个文件视为已读取。

`grep` 和 `glob` 会跳过被 `.gitignore` 和 `.ignore` 排除的文件以及二进制文件。所有工具都不跟随符号链接，也不进入 `.git`；`list`、`grep` 和 `glob` 还会跳过 `target` 和 `node_modules`。模型从每个结果中最多接收 16 KiB。

### ARGVUS 与 MCP 工具

安装了 `/usr/bin/argvus` 时，模型还有以下工具：

| 工具 | 作用 | Plan |
|---|---|---|
| `argvus__theme_list` | 列出已安装的桌面主题（`argvus theme list`）。 | 是 |
| `argvus__theme_check` | 检查项目中的主题目录（`argvus theme check`）。 | 是 |
| `argvus__diagnostics` | 检查软件包文件、失败的服务、会话和 Hyprland 配置错误（`argvus update verify`）。 | 是 |
| `argvus__theme_apply` | 应用已安装的主题（`argvus theme apply`）。 | 否 |

MCP 服务器的工具命名为 `mcp__服务器__工具`。服务器只能在你的 ARGVUS 设置中配置，位于 `~/.config/argvus/config/extensions.json` 的 `ferret.mcp` 下；项目不能添加服务器：

```json
{
  "ferret": {
    "mcp": {
      "files": { "command": "mcp-server-filesystem", "args": ["/home/me/notes"], "env": {}, "enabled": true }
    }
  }
}
```

Ferret 在第一个 Plan 或 Build 轮次启动已启用的服务器，并通过标准输入和输出与它们通信。服务器名称可以包含字母、数字和 `-`。配置更改后服务器会重启；无法启动的服务器会在警告中列出并被跳过。服务器标记为只读的工具无需确认即可运行，在 Plan 中也一样。其他 MCP 工具和 `argvus__theme_apply` 在沙盒之外执行：它们只在 Build 中可用，并且除非权限为完全访问，否则都会请求确认。

在项目智能体的 `tools` 字段中，以 `__` 结尾的名称（例如 `mcp__files__` 或 `argvus__`）允许所有以它开头的工具。

### 项目钩子

在包含 `AGENTS.md` 的项目中，`.agents/hooks.json` 列出在工具调用前后运行的命令：

```json
{
  "post_edit": ["cargo fmt -- {path}"],
  "pre_shell": ["./scripts/check-command {command}"]
}
```

- `post_edit` 命令在 `edit`、`write` 或 `delete` 更改项目文件后运行；`{path}` 是该文件。模型会读到每个钩子是否通过，以及失败钩子的输出。
- `pre_shell` 命令在每次 `shell` 调用之前运行；`{command}` 是该命令。失败的钩子会阻止这次调用，模型会读到它的输出。

值会为 shell 加上引号。钩子像 `shell` 调用一样运行：在沙盒中，使用相同的权限和批准；其批准显示为 `hook`。无效的文件会被忽略并显示警告。

## 智能体

智能体是一组带有自身工具和限制的指令。默认情况下，Plan 中由 `planner` 回答，Build 中由 `coder` 回答，F6 始终用 `coder` 实施计划。Chat 不使用智能体。

| 智能体 | 模式 | 工具 | 用途 |
|---|---|---|---|
| `planner` | Plan | 全部 | 分步骤编写实施计划，并列出每一步修改的文件。 |
| `coder` | Build | 全部 | 实施更改并用项目的测试进行检查。 |
| `explorer` | Plan | `read`、`grep`、`glob`、`list` | 回答代码中某件事在哪里、如何实现，并引用 `路径:行`。 |
| `reviewer` | Build，只读 | `read`、`grep`、`glob`、`list`、`shell` | 审查未提交的 Git 更改，查找缺陷、安全风险和违反 `AGENTS.md` 之处。 |
| `packager` | Build | 全部 | 维护 Arch Linux 打包：`PKGBUILD`、`.SRCINFO`、`makepkg` 和 `namcap`。 |
| `committer` | Build，只读 | `read`、`grep`、`glob`、`list`、`shell` | 为已暂存的更改编写 Conventional Commit 消息，但不提交。 |

只有 `planner` 会给出供 F6 和 F7 使用的计划。`reviewer` 和 `committer` 在每条不在 `shell_allow` 中的 Git 命令前都会请求确认，例如 `git diff` 和 `git status`。

- `/agent 名称` 让该智能体回答之后的 Plan 和 Build 回合，并切换到它的模式。会话会保存该智能体，页脚在模式旁显示它。不带名称的 `/agent` 恢复为 `planner` 和 `coder`。
- `/agents` 列出智能体及其来源和说明，标记当前智能体，并显示无法使用的项目文件。
- `#名称 任务` 向某个智能体发送一条消息。模型只收到任务，该回合使用智能体的模式，否则使用会话的模式（在 Chat 中为 Plan）。在提示开头输入 `#` 会提示可用的智能体。如果名称不是智能体，消息按原样发送。

### 项目智能体

在含有 `AGENTS.md` 的项目中，文件 `.agents/agents/名称.md` 会添加一个智能体，或替换同名的内置智能体。Ferret 只在项目内读取它，不跟随符号链接，最多 32 KiB。

```markdown
---
name: docs
description: Updates the documentation of a change
tools: [read, grep, glob, list, edit, write]
mode: build
permission: ask
model: qwen2.5-coder:7b
max_steps: 24
temperature: 0.3
---
You update the Markdown pages under docs/.
```

| 字段 | 取值 |
|---|---|
| `name` | 必填。不带 `.md` 的文件名：拉丁字母、数字、`-` 和 `_`，最多 64 个字符。 |
| `description` | 必填。一行；模型据此选择把任务交给谁。 |
| `tools` | 工具名称（包括 `delegate`），可写成 `[a, b]`、以 `- ` 开头的多行或逗号分隔。省略时为该模式的全部工具。 |
| `mode` | `plan` 或 `build`。 |
| `permission` | `ask`、`auto`、`full` 或 `read_only`。 |
| `model` | Ollama 模型名称或 GGUF 文件的绝对路径。省略时使用会话的模型。 |
| `max_steps` | 1 到 1024。 |
| `temperature` | 0 到 5。 |

frontmatter 之后的文本是智能体的指令，不能为空。其他字段会被忽略。智能体获得的权限永远不会超过会话允许的范围：`plan` 智能体从不修改文件，Plan 回合保持只读，`permission` 只能让 `/permissions` 的级别更严格。当智能体使用其他模型时，Ferret 会显示警告，并为它的回合加载该模型。

### 委派

通过 `delegate`，智能体可以把一个自成一体的任务交给另一个智能体。被委派的智能体不带会话开始：它只收到自己的指令和任务。它在调用回合和自身文件的限制内运行，不能再次委派。它的步骤显示在调用下方，除非用 Ctrl+T 展开，否则只显示最后三步；它的审批请求以它的名称开头。调用方会收到它的最终回答（最多 2 KiB）以及通过 `edit`、`write` 和 `delete` 更改的文件；命令更改的文件不会列出。

## 键盘

| 按键 | 操作 |
|---|---|
| Enter | 发送 |
| Shift+Enter、Alt+Enter、Ctrl+J | 换行 |
| ↑ / ↓ | 你发送过的提示词（所有会话）；在最新一条之后按 ↓ 恢复草稿 |
| Home / Ctrl+A、End / Ctrl+E | 行首 / 行尾 |
| Shift+Tab | Chat / Plan / Build |
| Alt+M | 模型选择器 |
| Alt+S | 推理设置 |
| ← | 会话中心：Tab 按状态筛选，g 按项目分组。打开、新建或删除需等待当前回复结束 |
| F2 | 警告：k 保留 · Esc 移除 · Ctrl+O 复制 |
| F3 | 查找文本 |
| Ctrl+T | 展开命令、工具的输出和思考内容 |
| PgUp / PgDn | 滚动对话 |
| Ctrl+O | 以 Markdown 复制最后一条回答 |
| y / n / a / s | 批准工具时：允许、拒绝并可附理由、始终允许此工具、停止本轮 |
| F6 / F7 | 批准或拒绝计划或文件操作 |
| Esc | 中断回答或命令 |
| Ctrl+C / Ctrl+C Ctrl+C | 清空输入 / 退出 |
| Ctrl+D × 2 | 删除会话 |
| ? | 键盘快捷键 |

输入框自动换行，最多显示六行。输入 `/` 筛选命令，按 Tab 补全。对话显示排版后的 Markdown 并带有语法高亮；代码围栏和标题标记保持可见。Ctrl+O 复制原始 Markdown，包括代码围栏和语言标记。

## 命令

| 命令 | 操作 |
|---|---|
| `/chat`、`/plan`、`/build` | 选择模式。 |
| `/agent [名称]`、`/agents` | 按“智能体”一节所述选择或列出智能体。 |
| `/new`、`/clear` | 以 Chat 模式开始新会话。 |
| `/sessions`、`/resume` | 打开会话中心：Tab/Shift+Tab 筛选 · g 分组 · ↑/↓ · Enter · Esc · n 新建 · Ctrl+D ×2 删除。 |
| `/rename 标题` | 重命名会话。 |
| `/delete confirm` | 删除会话。 |
| `/export 文件` | 将会话以 Markdown 保存到工作目录。文件不能已存在。 |
| `/retry`、`/regen` | 重新生成上一条回答。 |
| `/edit 文本` | 替换你的上一条消息并重新生成。 |
| `/system 文本` | 设置会话的系统消息。 |
| `/compact` | 用当前模型总结较早的轮次，详见“速度与上下文”。 |
| `/undo` | 恢复上一个 Build 轮次更改的文件并移除该轮次，详见“Checkpoints”。 |
| `/bench` | 测量当前模型的速度，详见“Benchmark”。 |
| `/model`, `/gguf` | 打开模型选择器和推理强度面板；`/gguf` 只列出 GGUF 文件。 |
| `/default 模型` | 保存默认模型。 |
| `/import 路径` | 按绝对路径把 GGUF 文件加入选择器。 |
| `/forget 路径` | 从选择器中移除导入的 GGUF。文件保留。 |
| `/inspect 路径` | 显示 GGUF 文件的元数据。 |
| `/storage 目录` | 更改模型目录（绝对路径）。 |
| `/devices` | 显示运行时版本、llama.cpp 设备和内存。 |
| `/set`、`/settings` | 推理设置，见下文。 |
| `/permissions` | 选择 Build 的权限级别。 |
| `/cd [目录]` | 显示或更改工作目录。 |
| `/workspace 目录` | 在新会话中打开项目目录。 |
| `/read 路径` | 显示项目文件，最多 32 KiB。 |

其他输入：

- `!命令` 在工作目录中执行 shell 命令，例如 `!pwd`。输出（最多 32 KiB）折叠显示在命令下方，保存在会话中，并随下一条消息发送。按 Esc 中断。Plan 模式下不可用。
- `@path/to/file` 把项目文件附加到消息中。
- `#explorer 任务` 把消息发送给某个智能体。
- `$example` 使用技能 `.agents/skills/example/SKILL.md`。建议来自 `AGENTS.md` 和项目的技能目录。

每次启动都会打开新会话。恢复其他目录的会话时，Enter 切换到该会话的目录，Esc 取消。

### Checkpoints

每个 Build 轮次之前，Ferret 会记录项目文件，轮次结束后再记录一次。`/undo` 会恢复仍有检查点的最近一个轮次所更改的文件，并从会话中移除该轮次及其后的消息。再次执行 `/undo` 会再退回一个轮次。轮次之后被更改的文件（例如在你的编辑器中）会被保留并列出。Ferret 为每个会话保留最近 20 个检查点。

在 Git 仓库中，检查点是 `refs/ferret/` 下用单独索引创建的提交：你的索引、分支和 stash 都不会改变。在其他目录中，Ferret 最多复制 2000 个文件、64 MiB 到 `$XDG_STATE_HOME/argvus/ferret/checkpoints/`，并跳过 `.git`、`target` 和 `node_modules`。命令在项目之外更改的文件不会被恢复。

### Benchmark

`/bench` 向当前模型发送相同的提示，以温度 0 和种子 1 生成 128 个 token，并显示提示处理速度和生成速度。每次运行都会连同模型的启动设置一起保存，结果会显示同一模型最近五次运行及速度变化，便于比较 `/set` 的取值。

## 无界面模式

`-p 任务` 在没有界面的情况下运行一个轮次，适用于脚本和 Makefile：

```bash
argvus ferret -p "审查未提交的更改" --agent reviewer --permission read-only
git diff | argvus ferret -p - --mode plan
```

| 选项 | 取值 |
|---|---|
| `-p`、`--prompt` | 任务。`-` 表示从标准输入读取。 |
| `--agent` | 智能体名称。 |
| `--mode` | `chat`、`plan` 或 `build`。默认：`build`。 |
| `--permission` | `ask`、`auto`、`full` 或 `read-only`。默认：`ask`。 |
| `--model` | Ollama 模型或 GGUF 绝对路径。默认：已保存的默认模型。 |
| `--workspace` | 项目目录。默认：当前目录。 |

回答写到标准输出；工具调用、委派智能体的步骤和警告写到标准错误。没有人能批准调用，因此需要确认的调用会被拒绝，模型会得知原因；请用 `--permission` 选择任务所需的权限。会话不会被保存。轮次以回答结束时退出状态为 0，停止或失败时为 1，选项无效或缺少模型时为 2。

## 推理设置

未设置的值与 `llama-cli` 和 `ollama run` 一样，使用模型和运行时的默认值，并且不会发送。Ferret 只设置上下文：除非你另行选择，否则聊天为 4096 个 token，Plan 和 Build 为 8192 个 token。

### /set 命令

```text
/set --temp=0.7 -c=4096            使用 llama.cpp 参数设置值
/set temperature=0.7 context=4096  或使用设置名称
/set reset --temp                  清除一个值
/set reset all                     清除所有全局值
/set                               打开设置界面
```

每个值都需要 `=`，一行可以设置多个值。`/set` 修改全局值，然后显示等效命令。使用 Ollama 模型时，`-c`、`-t`、`-ngl` 和 `-b` 分别设置 `num_ctx`、`num_thread`、`num_gpu` 和 `num_batch`。`extra_args` 接收这一行的其余部分，例如 `/set extra_args=--no-warmup --mlock`。

按位置填写的 `/set Vulkan0 3 4 2048 0.7 512 0.95 40 1.1 -` 仍可使用，但已弃用。

### 设置界面

按 `Alt+S`、输入 `/settings` 或不带参数的 `/set` 可打开设置界面。每一行显示值、对应参数及其来源：模型默认值、Ferret 默认值、全局或此模型。当前运行时不使用的行会变暗。界面底部显示等效命令。

| 按键 | 操作 |
|---|---|
| ↑ / ↓、PgUp / PgDn、Home / End | 移动 |
| Enter | 编辑值；Enter 应用，Esc 取消，空值表示清除 |
| ← / → | 在允许的值或检测到的设备中选择 |
| Del、Backspace | 清除值 |
| Tab | 在全局值和当前模型的值之间切换 |
| Ctrl+S | 保存 |
| Ctrl+O | 复制等效的 `llama-server` 命令或 Ollama 选项 |
| Esc | 关闭；有未保存的更改时，Enter 放弃更改，其他任意键继续编辑 |

模型的值只对该模型覆盖全局值。GGUF 模型按路径识别，Ollama 模型按名称识别。

### 启动设置（llama.cpp）

这些是 `llama-server` 的选项。修改后，`llama-server` 会在下一条消息时重启。

| 设置 | 参数 | 取值 | 含义 |
|---|---|---|---|
| `device` | `--device`、`-dev` | `none` 或用逗号分隔的名称，例如 `Vulkan0` | 用于推理的设备。`none` 只使用 CPU。 |
| `gpu_layers` | `-ngl`、`--gpu-layers`、`--n-gpu-layers` | 数字、`auto`、`all` | 放到 GPU 上的模型层。 |
| `threads` | `-t`、`--threads` | 1 及以上 | 生成时使用的 CPU 线程。 |
| `threads_batch` | `-tb`、`--threads-batch` | 1 及以上 | 读取提示词时使用的 CPU 线程。 |
| `context` | `-c`、`--ctx-size` | 256 至 4194304 | 以 token 计的上下文大小。默认：聊天 4096，Plan 和 Build 8192。 |
| `batch` | `-b`、`--batch-size` | 1 及以上 | 读取提示词时的逻辑批大小。 |
| `ubatch` | `-ub`、`--ubatch-size` | 1 及以上 | 物理批大小。 |
| `flash_attn` | `-fa`、`--flash-attn` | `on`、`off`、`auto` | Flash attention。 |
| `cache_type_k` | `-ctk`、`--cache-type-k` | `f32`、`f16`、`bf16`、`f8_e4m3`、`q8_0`、`q4_0`、`q4_1`、`iq4_nl`、`q5_0`、`q5_1` | K 缓存的数据类型。量化类型占用更少内存。 |
| `cache_type_v` | `-ctv`、`--cache-type-v` | 与 `cache_type_k` 相同 | V 缓存的数据类型。 |
| `load_mode` | `-lm`、`--load-mode` | `auto`、`none`、`mmap`、`mlock`、`mmap+mlock`、`dio` | 模型文件载入内存的方式。 |
| `extra_args` | — | `llama-server` 参数 | `llama-server` 的其他选项。 |

### 采样设置（llama.cpp 和 Ollama）

这些值随每个请求发送，从下一条消息起生效，无需重启。

| 设置 | 参数 | 取值 | 含义 |
|---|---|---|---|
| `temperature` | `--temp`、`--temperature` | 0 至 5 | 回答的随机程度。值越小越可预测。 |
| `top_k` | `--top-k` | 0 至 100000 | 只在概率最高的 k 个 token 中选择。0 表示关闭。 |
| `top_p` | `--top-p` | 0 至 1 | 在累计概率达到该值之前的高概率 token 中选择。 |
| `min_p` | `--min-p` | 0 至 1 | 丢弃概率低于最高概率 token 这一比例的 token。 |
| `typical_p` | `--typical`、`--typical-p` | 0 至 1 | 局部典型采样。1 表示关闭。 |
| `repeat_penalty` | `--repeat-penalty` | 0 至 5 | 对重复 token 的惩罚。1 表示关闭。 |
| `repeat_last_n` | `--repeat-last-n` | -1 及以上 | 检查重复的最近 token 数。-1 表示整个上下文。 |
| `presence_penalty` | `--presence-penalty` | -2 至 2 | 对已经出现过的 token 的惩罚。 |
| `frequency_penalty` | `--frequency-penalty` | -2 至 2 | 随 token 出现次数增加的惩罚。 |
| `seed` | `-s`、`--seed` | 0 至 4294967295 | 随机种子。相同的种子和相同的值会得到相同的回答。 |
| `max_tokens` | `-n`、`--n-predict`、`--predict` | 1 及以上，且小于上下文 | 回答的最大长度。发送给 Ollama 时为 `num_predict`。 |

### Ollama 设置

| 设置 | 参数 | 取值 | 含义 |
|---|---|---|---|
| `num_ctx` | Ollama 模型下的 `-c` | 256 至 4194304 | 上下文大小。默认：聊天 4096，Plan 和 Build 8192。 |
| `num_gpu` | Ollama 模型下的 `-ngl` | -1 及以上 | 放到 GPU 上的层数。 |
| `num_thread` | Ollama 模型下的 `-t` | 1 及以上 | CPU 线程。 |
| `num_batch` | Ollama 模型下的 `-b` | 1 及以上 | 读取提示词时的批大小。 |
| `keep_alive` | — | 时长，例如 `5m`、`1h`、`0` 或 `-1` | Ollama 保持模型加载的时间。`-1` 表示一直保持。 |

### 代理设置（Plan 与 Build）

| 设置 | 标志 | 取值 | 含义 |
|---|---|---|---|
| `max_steps` | — | 1 到 1024 | 一次 Plan 或 Build 轮次中模型可执行的步数。默认：16。 |

当模型第三次以相同参数请求同一个工具调用时，本轮也会停止。

### Shell 设置（Build）

这些值是全局的：模型无法覆盖它们。

| 设置 | 标志 | 取值 | 含义 |
|---|---|---|---|
| `shell_allow` | — | 以逗号分隔的命令，例如 `cargo check, cargo test, git status, git diff` | 无需确认即可在沙盒中运行的命令：在“自动”中即使联网也可运行，在“只读”中即使命令通常需要确认也可运行。命令的开头几个词与某个条目相同，且不包含 `;`、`&`、`\|`、`>`、`<`、反引号或 `$(` 时即为匹配。默认为空。 |
| `ro_binds` | — | 以逗号分隔的目录，例如 `~/.cargo/bin, ~/.rustup` | 以只读方式挂载到沙盒中相同路径的目录。`~/` 表示你的主目录。其中的 `bin` 目录排在 `PATH` 最前面。 |

在 `/set` 中，列表会接收其后的词，直到下一个设置为止，例如 `/set shell_allow=cargo check, cargo test`。

### 由 Ferret 管理的参数

Ferret 启动 `llama-server` 时总是带上模型、`--host 127.0.0.1`、一个空闲端口、随机 API 密钥、`--offline`、`--no-webui`、`--jinja`、`--parallel 1` 和 `--no-context-shift`。`extra_args` 会拒绝向网络开放服务器、启用其 Web 界面、工具或代理、或加载其他模型的选项，例如 `--host`、`--port`、`--api-key`、`-m` 和 `-hf`。有专门设置的选项（例如 `-c`）会被拒绝，并提示对应的设置名称。

### 推理

| 设置 | 参数 | 取值 | 含义 |
|---|---|---|---|
| `effort` | — | `off`, `on`, `low`, `medium`, `high` | Ollama 与 llama.cpp 的推理强度。可在设置的推理分组中设置，或使用 `/set effort=high`；`reasoning` 和 `think` 为别名。 |

`qwen3` 等模型会先推理再作答，并先流式输出推理内容。Ferret 会在一个淡色区块中实时显示，标题为"思考中…"，并展示最后六行。回答开始后，该区块会折叠为一行"思考 · N 行 · Ctrl+T"，按 Ctrl+T 可展开。Ferret 不保存推理内容，也不会把它发回模型。Plan 与 Build 会在每个步骤显示推理；委派智能体的推理保持隐藏。若想让 Ollama 模型回答更快，可用 `/set effort=off` 或在设置（Alt+S）中关闭推理。无界面模式下，模型开始推理时，Ferret 会在标准错误中写入"思考中…"提示；推理内容本身不会打印。

选择支持推理强度的模型后，会打开面板「选择 <model> 的推理强度」。Enter 将该强度保存为此模型在所有会话中的默认值，并清除仅针对当前会话的选择；`s` 仅在当前会话中使用该强度，它随会话保存，恢复会话时保留；Esc 返回模型列表。「(默认)」标记模型自身的默认值，「(当前)」标记正在使用的强度。不支持推理控制的模型会直接选中。强度取决于模型：gpt-oss 接受低、中（默认）、高；qwen3 等推理模型接受关闭和开启（默认开启）；其他模型不发送任何设置。模型不接受的强度会被调整：开启变为模型默认强度；gpt-oss 上的关闭变为低（gpt-oss 无法停止推理）；关闭/开启模型上的任何强度变为开启。生效顺序：当前会话的选择、模型设置、全局设置。

### 速度与上下文

每次回答后，状态行会像 `llama-cli` 一样显示 `[ Prompt: … t/s | Generation: … t/s ]`，并显示已用的上下文。当会话超出上下文时，Ferret 会把最早的轮次排除在请求之外并显示警告。这些轮次仍保存在会话中。Ferret 会为回答预留 `max_tokens`，或上下文的四分之一。

在 Plan 和 Build 中，Ferret 会先把最早的工具结果替换为一条简短说明，告诉模型如何重新读取，并完整保留最新的结果；之后才会排除轮次。未设置上下文时，Plan 和 Build 使用 8192 个 token。你设置的小于 8192 的值会在 Plan 和 Build 中显示警告：按 Alt+S 打开设置即可调大。

`/compact` 请当前模型总结除最后两个轮次之外的所有轮次。之后的请求会用总结代替这些轮次，再次执行 `/compact` 会扩展总结。保存的会话保留全部消息；编辑或重新生成已被总结的消息会删除总结。

## 权限

`/permissions` 决定 Build 可以做什么：

- **询问**：确认网络访问和项目外访问。命令在没有网络的 Bubblewrap 沙盒中运行。
- **自动**：与“询问”相同，另外会联网且无需确认地运行 `shell_allow` 中的命令。
- **完全访问**：无需确认，直接以你的账户运行 Build 工具，但工作目录之外的文件除外。
- **只读**：确认文件更改和命令。命令看到的项目是只读的；`shell_allow` 中的命令无需确认即可运行。

删除文件、覆盖已更改的文件以及工作目录之外的任何文件总是需要确认。批准时，y 或 F6 允许；n 拒绝并可输入一条供模型阅读的理由（Enter 发送，F7 不附理由地拒绝）；a 在你开始或打开另一个会话、或更改工作目录之前，按相同理由始终允许同一工具；s 停止本轮。在沙盒中，主目录除 `ro_binds` 中的目录外为空，Cargo 使用临时的 `CARGO_HOME`，`/etc/ssl` 和 `/etc/ld.so.cache` 可用。批准编辑或文件替换时，改动以 diff 形式显示，最多 40 行。会话中编辑文件时只显示操作和文件路径；Ctrl+T 显示工具结果。更改工作目录会把权限恢复为“询问”。

## 文件与配置

- 会话、提示词历史（最近 1000 条）和 `/bench` 结果（SQLite）：`$XDG_DATA_HOME/argvus/ferret/history.sqlite3`（`~/.local/share/argvus/ferret/history.sqlite3`）。
- Git 之外的检查点：`$XDG_STATE_HOME/argvus/ferret/checkpoints/`（`~/.local/state/argvus/ferret/checkpoints/`）。
- 项目钩子：包含 `AGENTS.md` 的项目中的 `.agents/hooks.json`。
- 托管模型：`$XDG_DATA_HOME/argvus/ferret/models/`。
- ARGVUS 配置：`~/.config/argvus/config/extensions.json` 中的 `ferret`：
  - `default_model`：启动时选择的模型；
  - `model_directory`：模型目录；
  - `inference`：全局推理设置；
  - `models`：每个模型的值；
  - `shell`：Shell 设置 `allow` 和 `ro_binds`；
  - `mcp`：MCP 服务器，每个都有 `command`、`args`、`env` 和 `enabled`。

旧版本保存的设置会在下次启动时转换。与旧默认值相同的值会被移除，从而使用模型的默认值。`$XDG_DATA_HOME/argvus/prompt` 中的数据会移动到 `$XDG_DATA_HOME/argvus/ferret`。

## 故障排除

- **Ferret 提示需要 `argvus-ai`**：使用 `sudo pacman -S argvus-ai` 安装。
- **`llama-server --list-devices` 中没有 GPU**：安装 `ggml-vulkan` 和你的 GPU 的 Vulkan 驱动，然后用 `vulkaninfo --summary` 检查。
- **`llama-server` 无法启动或内存不足**：减小 `-ngl` 或上下文（`-c`），或使用 `-ctk=q8_0 -ctv=q8_0`。`--device=none` 在 CPU 上运行。
- **选择器中没有某个 Ollama 模型**：用 `ollama pull` 下载，并用 `ollama --version` 确认 Ollama 为 0.40 或更高版本。
- **Ferret 提示最后一条消息超出上下文**：用 `-c` 增大上下文，或缩短消息。
