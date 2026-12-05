# ARGVUS Ferret

ARGVUS Ferret 是支持 GGUF 和 Ollama 模型的本地聊天应用。安装可选软件包 `argvus-ai` 后，可从启动器或 AI 菜单打开。

```bash
argvus ferret
argvus ferret --workspace /path/to/project
```

```text
/models
```

`Enter` 发送 · `Shift+Enter` 换行 · `F2` 警告 · `?` 快捷键 · `← / /resume` 会话.

每次启动都会打开新会话。使用 `/sessions` 恢复会话。按 Enter 确认切换目录，按 Esc 取消。

- 工作目录 — `/cd ../` · `!pwd`
- 删除会话 — `/sessions` → `Ctrl+D` → `Ctrl+D`
- 输入历史 — `↑` / `↓`
- 清空 / 退出 — `Ctrl+C` / `Ctrl+C Ctrl+C`
- `.agents/skills/example/SKILL.md` → `$example`

输入 `/` 筛选命令，按 Tab 补全。`!pwd` 等命令在本地 shell 中执行。输出（最多 32 KiB）保存在会话中，并随下一条消息作为上下文发送给模型。按 Esc 中断。

输入框自动换行，最多显示六行。规划时，警告旁会显示 Plan。按 Shift+Tab 切换模式。

`?` → `Ctrl+T` · `F3` · `PgUp` / `PgDn` · `@path/to/file` · `Alt+M` (`/models`)

模型选择器在底部打开。圆点标记当前模型，右栏显示可用的 GGUF 元数据或 Ollama 模型信息。

命令输出默认折叠，按 Ctrl+T 展开。技能建议使用项目的 AGENTS.md 和技能目录。

对话会显示排版后的 Markdown，并为已识别的代码块添加语法高亮。`Ctrl+O` 会复制原始 Markdown，包括代码围栏和语言标记。

Plan 模式可以查阅项目文件。按 F6 在 Build 模式实施计划，创建和编辑文件。按 Ctrl+T 查看结果。

删除文件 / 覆盖已更改的文件 → `F6` 允许 · `F7` 拒绝.

`/sessions` · 会话详情 · ↑/↓ · Enter · Esc · n · Ctrl+D ×2.

`F2` — 警告. k 保留 · Esc 移除 · Ctrl+O 复制.

`/permissions` — 权限

- **询问** — 确认网络访问和项目外访问.
- **自动** — 允许预定义的网络查询.
- **完全访问** — 无需确认即可执行 Build 工具.
- **只读** — 确认文件更改.

编辑文件时仅显示操作和文件路径。

## 会话和设置

新会话以 Build 模式启动。Plan 读取文件并以 Markdown 显示计划。

- 会话 (SQLite) — `$XDG_DATA_HOME/argvus/ferret/history.sqlite3` (`~/.local/share/argvus/ferret/history.sqlite3`).
- 托管模型 — `$XDG_DATA_HOME/argvus/ferret/models/`.
- ARGVUS 共享配置 — `~/.config/argvus/config/extensions.json` → `ferret.default_model`, `ferret.model_directory`, `ferret.inference`.

`$XDG_DATA_HOME/argvus/prompt` → `$XDG_DATA_HOME/argvus/ferret`.
