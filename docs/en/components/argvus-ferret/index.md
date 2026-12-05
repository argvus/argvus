# ARGVUS Ferret

ARGVUS Ferret is a local chat application for GGUF models and Ollama models. Install the optional `argvus-ai` package to expose it in the launcher and AI menu.

```bash
argvus ferret
argvus ferret --workspace /path/to/project
```

Use the slash commands to inspect runtimes and manage models. The context budget for llama.cpp is measured using the model template. Earlier turns omitted from a request remain in the saved conversation.

History and managed GGUFs live under `$XDG_DATA_HOME/argvus/ferret`, defaulting to `~/.local/share/argvus/ferret`. Removing `argvus-ai` preserves this data. llama.cpp and Ollama start only on demand. For llama.cpp acceleration, install `ggml-vulkan` if your system supports Vulkan and select the reported device.


For the GTX 750 Ti configuration using Qwen2.5 3B Q4_K_M, use Settings to select `Vulkan0`, 3 GPU layers, 4 threads, a context of 2048 and a temperature of 0.7. The equivalent command is `/set --device=Vulkan0 -ngl=3 -t=4 -c=2048 --temp=0.7`.

## Install runtimes and download models

The `argvus` package depends on `llama-cpp` and Ollama. For a terminal workflow, install them explicitly with `sudo pacman -S llama-cpp ollama`. Vulkan acceleration is optional. Install `ggml-vulkan` for llama.cpp or `ollama-vulkan` for Ollama when supported by your GPU. The optional `argvus-ai` package adds launcher and AI menu integration.

Download a GGUF model from Hugging Face with llama.cpp, then use its local inference CLI:

```bash
llama-cli -hf bartowski/Qwen2.5-1.5B-Instruct-GGUF:Q4_K_M
```

The `-hf` option downloads the repository and quantization on first use. For the Ollama runtime, download and start a model with:

```bash
ollama run qwen2.5-coder:1.5b
```

`ollama run` downloads the model if it is not already present. Keep the local Ollama service available when using its model from Ferret. The two commands above run models directly in a terminal. In Ferret, open `/models` and select a model, or enter its Ollama model name. Ferret starts llama.cpp for selected GGUF files and connects to local Ollama automatically.

Use `/models` and Enter to open the picker. Browse with the arrow keys, select with Enter and close with Esc. The picker lists local GGUF files, including those in the Hugging Face cache, and models from an already-running Ollama instance.

`Enter` send · `Shift+Enter` new line · `F2` Warnings · `?` shortcuts · `← / /resume` threads.

Each launch opens a new thread. Use `/sessions` to resume one. Confirm with Enter to switch directories, or cancel with Esc.

- Working directory — `/cd ../` · `!pwd`
- Delete thread — `/sessions` → `Ctrl+D` → `Ctrl+D`
- Prompt history — `↑` / `↓`
- Clear / Exit — `Ctrl+C` / `Ctrl+C Ctrl+C`
- `.agents/skills/example/SKILL.md` → `$example`

Type `/` to filter commands and Tab to complete. A shell command such as `!pwd` runs locally. Its output (up to 32 KiB) is saved in the conversation and sent as context with your next message. Use Esc to interrupt it.

The prompt wraps automatically and grows to six visible lines. The footer shows the current mode (Chat, Plan or Build) beside the warnings. Shift+Tab cycles the modes, and `/chat`, `/plan` and `/build` select one.

`?` → `Ctrl+T` · `F3` · `PgUp` / `PgDn` · `@path/to/file` · `Alt+M` (`/models`)

The model picker opens at the bottom. A dot marks the current model. The second column shows available GGUF metadata or Ollama model details.

Shell output is folded under the command. Ctrl+T expands it. Skill suggestions use AGENTS.md and the project’s skill directory.

The conversation displays formatted Markdown with syntax highlighting for recognized code blocks. Code fences and heading markers stay visible. `Ctrl+O` copies the original Markdown, including code fences and language tags.

Plan can inspect project files. F6 implements a proposal in Build, which can create and edit files. Ctrl+T shows tool results.

Delete file / Overwrite changed file → `F6` Approve · `F7` Decline.

`/sessions` · Session details · ↑/↓ · Enter · Esc · n · Ctrl+D ×2.

`F2` — Warnings. k Keep · Esc Dismiss · Ctrl+O Copy.

`/permissions` — Permissions

- **Ask** — Confirm network and external access.
- **Automatic** — Allow a predefined network check.
- **Full access** — Run Build tools without confirmation.
- **Read only** — Confirm file changes.

File edits show only the operation and file path.

## Sessions and settings

New conversations open in Chat, which sends only your messages and the values you set, as `llama-cli` and `ollama run` do: no tools and no instructions from Ferret. Plan can inspect files and returns a Markdown plan, and Build can change files. Each conversation keeps its mode; older conversations open in Chat. `/regen` repeats the last answer and `/clear` starts a new conversation.

- Sessions (SQLite) — `$XDG_DATA_HOME/argvus/ferret/history.sqlite3` (`~/.local/share/argvus/ferret/history.sqlite3`).
- Managed models — `$XDG_DATA_HOME/argvus/ferret/models/`.
- Shared ARGVUS settings — `~/.config/argvus/config/extensions.json` → `ferret.default_model`, `ferret.model_directory`, `ferret.inference`, `ferret.models`.

`$XDG_DATA_HOME/argvus/prompt` → `$XDG_DATA_HOME/argvus/ferret`.

## Inference settings

`Alt+S`, `/settings` or `/set` without arguments opens the settings screen. Values you leave unset use the defaults of the model and the runtime, as with `llama-cli` and `ollama run`. Ferret only sets the context, which defaults to 4096 tokens.

- `/set -c=2048 -t=4 -ngl=4 --temp=0.7` sets values with llama.cpp flags or long names such as `context=2048`. `/set reset --temp` and `/set reset all` clear them. With an Ollama model, `-c`, `-t` and `-ngl` set `num_ctx`, `num_thread` and `num_gpu`.
- The screen shows each value, its flag and where it comes from. `Tab` switches between global values and overrides for the current model. `Ctrl+S` saves and `Ctrl+O` copies the equivalent `llama-server` command or Ollama options.
- Changing a launch value restarts `llama-server` on the next message. `extra_args` passes other `llama-server` flags, except flags that open the network or replace the model.
- After each reply, the status line shows `[ Prompt: … t/s | Generation: … t/s ]` and the context in use.
- The positional form `/set Vulkan0 3 4 2048 0.7 512 0.95 40 1.1 -` still works but is deprecated. Stored settings are converted on the next start, and default values are no longer sent.
