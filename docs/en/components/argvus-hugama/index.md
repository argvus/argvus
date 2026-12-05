# ARGVUS Hugama

ARGVUS Hugama is a local chat application for GGUF models and Ollama models. Install the optional `argvus-ai` package to expose it in the launcher and AI menu.

```bash
argvus hugama
argvus hugama --workspace /path/to/project
```

Use the slash commands to inspect runtimes and manage models. The context budget for llama.cpp is measured using the model template. Earlier turns omitted from a request remain in the saved conversation.

History and managed GGUFs live under `$XDG_DATA_HOME/argvus/prompt`, defaulting to `~/.local/share/argvus/prompt`. Removing `argvus-ai` preserves this data. llama.cpp and Ollama start only on demand. For llama.cpp acceleration, install `ggml-vulkan` if your system supports Vulkan and select the reported device.


For the GTX 750 Ti configuration using Qwen2.5 3B Q4_K_M, use Settings to select `Vulkan0`, 3 GPU layers, 4 threads, a context of 2048 and a temperature of 0.7. The equivalent TUI setting is `/set Vulkan0 3 4 2048 0.7 512 0.95 40 1.1 -`.

Use `/models` and Enter to open the picker. Browse with the arrow keys, select with Enter and close with Esc. The picker lists local GGUF files, including those in the Hugging Face cache, and models from an already-running Ollama instance.

`Enter` send · `Shift+Enter` new line · `F2` commands and warnings · `?` shortcuts · `← / /resume` threads.

Each launch opens a new thread. Use `/sessions` to resume one. Confirm with Enter to switch directories, or cancel with Esc.

- Working directory — `/cd ../` · `!pwd`
- Delete thread — `/sessions` → `Ctrl+D` → `Ctrl+D`
- Prompt history — `↑` / `↓`
- Clear / Exit — `Ctrl+C` / `Ctrl+C Ctrl+C`
- `.agents/skills/example/SKILL.md` → `$example`

Type `/` to filter commands and Tab to complete. A shell command such as `!pwd` runs locally. Its output (up to 32 KiB) is saved in the conversation and sent as context with your next message. Use Esc to interrupt it.

The prompt wraps automatically and grows to six visible lines. The footer shows Plan mode beside the warnings while planning is active. Shift+Tab switches modes.

`?` → `Ctrl+T` · `F3` · `PgUp` / `PgDn` · `@path/to/file` · `Alt+M` (`/models`)

The model picker opens at the bottom. A dot marks the current model. The second column shows available GGUF metadata or Ollama model details.

Shell output is folded under the command. Ctrl+T expands it. Skill suggestions use AGENTS.md and the project’s skill directory.

The conversation displays formatted Markdown with syntax highlighting for recognized code blocks. `Ctrl+O` copies the original Markdown, including code fences and language tags.

Plan can inspect project files. F6 implements a proposal in Build, which can create and edit files. For a shell request, F6 runs the displayed command and F7 declines it. Ctrl+T shows tool results.

Delete file / Overwrite changed file → `F6` Approve · `F7` Decline.
