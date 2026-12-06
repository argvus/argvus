# ARGVUS Ferret

When ARGVUS Ferret is available in `argvus-ai`, it appears first in the AI agent menu.

ARGVUS Ferret is a terminal chat application for local language models. It runs GGUF models with llama.cpp and models installed in Ollama. Inference stays on your computer: Ferret talks to the runtimes only through the loopback interface and rejects Ollama cloud models.

```bash
argvus ferret
argvus ferret --workspace /path/to/project
argvus ferret --help
argvus ferret -p "Review the uncommitted changes" --agent reviewer --permission read-only
```

`--workspace` opens Ferret with a project directory that Plan and Build can read and change. When Ferret starts outside a terminal, for example from the launcher, it opens in a terminal window. `-p` runs one task without the interface, as described in Headless mode.

## Packages

| Package | Required | Provides |
|---|---|---|
| `argvus` | Yes | The `argvus ferret` command. Depends on `llama-cpp`, `ollama` 0.40 or newer and `bubblewrap`. |
| `argvus-ai` | Yes | Enables Ferret and adds it to the launcher and the AI menu. Without it, `argvus ferret` stops and shows how to install it. |
| `llama-cpp` | Yes | `llama-server`, which runs GGUF models, and `llama-cli`. |
| `ggml` | Yes | The tensor library of llama.cpp with its CPU backend. Installed with `llama-cpp`. |
| `ollama` | Yes | The Ollama runtime and the `ollama` command. |
| `bubblewrap` | Yes | The sandbox for commands run in Build. |

```bash
sudo pacman -S --needed argvus-ai llama-cpp ollama
```

Without a GPU backend, both runtimes run on the CPU. Removing `argvus-ai` keeps your conversations and models.

## GPU acceleration

### llama.cpp with Vulkan

Vulkan works with AMD, Intel and NVIDIA GPUs. Install the Vulkan backend of llama.cpp, the Vulkan loader and the driver for your GPU.

| Package | Purpose |
|---|---|
| `ggml-vulkan` | Vulkan backend of llama.cpp. Depends on `ggml` and `vulkan-icd-loader`. |
| `vulkan-icd-loader` | Vulkan loader. It finds the installed Vulkan drivers. |
| `vulkan-radeon` | Vulkan driver for AMD GPUs. |
| `vulkan-intel` | Vulkan driver for Intel GPUs. |
| `nvidia-utils` | Vulkan driver for NVIDIA GPUs with the proprietary driver. |
| `vulkan-nouveau` | Vulkan driver for NVIDIA GPUs with the open Nouveau driver. |
| `vulkan-tools` | Optional. Provides `vulkaninfo` to check the driver. |

```bash
sudo pacman -S --needed ggml-vulkan vulkan-icd-loader vulkan-radeon   # AMD
sudo pacman -S --needed ggml-vulkan vulkan-icd-loader vulkan-intel    # Intel
sudo pacman -S --needed ggml-vulkan vulkan-icd-loader nvidia-utils    # NVIDIA
```

Check that the GPU is visible:

```bash
vulkaninfo --summary
llama-server --list-devices
```

```text
Available devices:
  Vulkan0: NVIDIA GeForce GTX 750 Ti (2294 MiB, 1030 MiB free)
```

In Ferret, `/devices` shows the same list, the llama.cpp and Ollama versions and the system memory. Choose the device and how many model layers go to it:

```text
/set --device=Vulkan0 -ngl=all
```

If the model does not fit in video memory, use fewer layers, such as `-ngl=20`. The remaining layers run on the CPU. `--device=none` uses only the CPU. If no device is set, llama.cpp chooses one; when `llama-server` then fails to start, Ferret suggests `--device=none` or a specific device.

`ggml` lists other optional backends: `ggml-cuda` (NVIDIA CUDA), `ggml-hip` (AMD ROCm), `ggml-blas` (BLAS on the CPU) and `ggml-openvino` (OpenVINO).

### Ollama

`ollama-vulkan` adds Vulkan acceleration to Ollama. It depends on `ollama` and `vulkan-icd-loader` and uses the same drivers listed above. Arch Linux also provides `ollama-cuda` for NVIDIA CUDA and `ollama-rocm` for AMD ROCm.

```bash
sudo pacman -S --needed ollama-vulkan
```

Ferret uses the Ollama service at `127.0.0.1:11434`. If it is not running, Ferret starts `ollama serve` with cloud models disabled and one loaded model at a time, and stops it when Ferret exits. To keep Ollama running, enable its service with `sudo systemctl enable --now ollama`. Ollama chooses how many layers go to the GPU; `/set -ngl=N` sets `num_gpu` for Ollama models.

### Example: GTX 750 Ti

With a GTX 750 Ti (2 GiB) and Qwen2.5 3B Q4_K_M, use `Vulkan0`, 3 GPU layers, 4 threads, a context of 2048 and a temperature of 0.7:

```text
/set --device=Vulkan0 -ngl=3 -t=4 -c=2048 --temp=0.7
```

The same values in llama.cpp are `llama-cli -m model.gguf --device Vulkan0 -ngl 3 -t 4 -c 2048 --temp 0.7`. With the same values, the speed reported by Ferret matches `llama-cli`.

## Getting models

Download a GGUF model from Hugging Face with llama.cpp. The `-hf` option downloads the repository and quantization into the llama.cpp cache on first use:

```bash
llama-cli -hf bartowski/Qwen2.5-1.5B-Instruct-GGUF:Q4_K_M
```

Download an Ollama model:

```bash
ollama pull qwen2.5-coder:1.5b
```

`/model` or `Alt+M` opens the model picker. It lists:

- GGUF files in the model directory, `$XDG_DATA_HOME/argvus/ferret/models/` by default (change it with `/storage`);
- GGUF files in `~/.cache/huggingface/hub`, `~/.cache/llama.cpp` and `$HF_HUB_CACHE` or `$HF_HOME/hub`;
- GGUF files added with `/import`;
- the models of a running Ollama.

A split GGUF model appears once, by its first part, and only when all parts are present. A dot marks the current model. The second column shows the GGUF description or the Ollama details. Type to filter, Enter selects and Esc closes. You can also type an absolute GGUF path or an Ollama model name. Ferret only uses local Ollama models: names ending in `:cloud` or `-cloud` are rejected.

## Modes

| Mode | Behavior |
|---|---|
| Chat | Default. Sends only your messages and the values you set, like `llama-cli` and `ollama run`: no tools and no instructions from Ferret. |
| Plan | Lists, searches and reads project files and answers with a Markdown plan. `!` commands are blocked. |
| Build | Creates and changes files and runs commands according to the permission level. |

The footer shows the current mode. Shift+Tab cycles the modes, and `/chat`, `/plan` and `/build` select one. Each conversation keeps its mode; older conversations open in Chat. After a plan, F6 implements it in Build and F7 keeps planning. Plan and Build turns are answered by an agent, described in Agents.

On the first Plan or Build turn with a model in a session, Ferret checks the model size: the parameter count in GGUF metadata (`general.parameter_count` or `general.size_label`), the parameter size Ollama reports, or a size in the model name such as `3B`. A model with fewer than 7 billion parameters shows a warning, once per model per session, that it may fail with the file tools of Plan and Build and that Chat mode (Shift+Tab or `/chat`) suits it best. Plan and Build stay available. In headless mode the warning goes to standard error like other warnings.

### Tools

The model works on the project through these tools. Plan has the first four and `delegate`.

| Tool | What it does |
|---|---|
| `read` | Reads a text file as numbered lines, 400 at a time; the model asks for the next lines with `offset` and `limit`. |
| `grep` | Searches the project, a directory or a file for a regular expression and returns `path:line: text`, up to 200 matches. |
| `glob` | Finds files by path pattern, such as `src/**/*.rs`. |
| `list` | Shows a directory as a tree, up to three levels. |
| `edit` | Replaces exact text in a file. The model does not need to read the file first. The text must appear once unless the model asks to replace every occurrence. A file that changed since the model read it is refused. An empty file is filled when the model passes an empty `old_string`. |
| `write` | Creates a file and its missing directories, or replaces a whole file the model has read or written. An existing empty file is written directly. An existing file the model has not read is refused: when it is up to 2 KiB, its content is returned and repeating the call replaces it; a longer file must be read first. |
| `delete` | Deletes a file. |
| `shell` | Runs a command, as described in Permissions. |
| `delegate` | Gives a task to another agent, as described in Agents. |

Files that Ferret created or changed with `write` or `edit` in earlier turns of the same conversation count as read while they are unchanged on disk, so the model can change them without reading them again. An `edit` of a file the model has not read does not make the whole file count as read.

`grep` and `glob` skip files ignored by `.gitignore` and `.ignore`, and binary files. None of the tools follows symbolic links or enters `.git`; `list`, `grep` and `glob` also skip `target` and `node_modules`. The model receives at most 16 KiB of each result.

### ARGVUS and MCP tools

When `/usr/bin/argvus` is installed, the model also has these tools:

| Tool | What it does | Plan |
|---|---|---|
| `argvus__theme_list` | Lists the installed desktop themes (`argvus theme list`). | Yes |
| `argvus__theme_check` | Checks a theme directory of the project (`argvus theme check`). | Yes |
| `argvus__diagnostics` | Checks package files, failed services, the session and Hyprland configuration errors (`argvus update verify`). | Yes |
| `argvus__theme_apply` | Applies an installed theme (`argvus theme apply`). | No |

Tools of MCP servers are named `mcp__SERVER__TOOL`. Servers are configured only in your ARGVUS settings, under `ferret.mcp` in `~/.config/argvus/config/extensions.json`; a project cannot add them:

```json
{
  "ferret": {
    "mcp": {
      "files": { "command": "mcp-server-filesystem", "args": ["/home/me/notes"], "env": {}, "enabled": true }
    }
  }
}
```

Ferret starts the enabled servers with the first Plan or Build turn and talks to them over standard input and output. A server name may contain letters, digits and `-`. When the configuration changes, the servers restart; a server that fails to start is reported in a warning and left out. Tools that the server marks as read-only run without confirmation, also in Plan. The other MCP tools and `argvus__theme_apply` act outside the sandbox: they are available only in Build and ask for confirmation unless the permission is Full access.

In the `tools` field of a project agent, a name ending in `__`, such as `mcp__files__` or `argvus__`, allows every tool that starts with it.

### Project hooks

In a project with `AGENTS.md`, `.agents/hooks.json` lists commands that run around tool calls:

```json
{
  "post_edit": ["cargo fmt -- {path}"],
  "pre_shell": ["./scripts/check-command {command}"]
}
```

- `post_edit` commands run after `edit`, `write` or `delete` changes a project file; `{path}` is the file. The model reads whether each hook passed, and the output of a hook that failed.
- `pre_shell` commands run before each `shell` call; `{command}` is the command. A hook that fails blocks the call, and the model reads its output.

Values are quoted for the shell. Hooks run like `shell` calls: in the sandbox, with the same permission and approvals; their approval shows `hook`. An invalid file is ignored with a warning.

## Agents

An agent is a set of instructions with its own tools and limits. By default, `planner` answers in Plan and `coder` in Build, and F6 always implements a plan with `coder`. Chat uses no agent.

| Agent | Mode | Tools | Purpose |
|---|---|---|---|
| `planner` | Plan | all | Writes an implementation plan in steps, with the files each step changes. |
| `coder` | Build | all | Implements changes and checks them with the project's tests. |
| `explorer` | Plan | `read`, `grep`, `glob`, `list` | Answers where and how something is done in the code, citing `path:line`. |
| `reviewer` | Build, Read only | `read`, `grep`, `glob`, `list`, `shell` | Reviews the uncommitted Git changes for bugs, security risks and `AGENTS.md` violations. |
| `packager` | Build | all | Maintains Arch Linux packaging: `PKGBUILD`, `.SRCINFO`, `makepkg` and `namcap`. |
| `committer` | Build, Read only | `read`, `grep`, `glob`, `list`, `shell` | Writes a Conventional Commit message for the staged changes without committing. |

Only `planner` answers with a plan for F6 and F7. `reviewer` and `committer` ask before each Git command unless it is in `shell_allow`, for example `git diff` and `git status`.

- `/agent NAME` makes the agent answer the following Plan and Build turns and selects its mode. The conversation keeps it and the footer shows it next to the mode. `/agent` without a name returns to `planner` and `coder`.
- `/agents` lists the agents with their origin and description, marks the current one and shows project files that cannot be used.
- `#NAME task` sends one message to an agent. The model receives only the task, and the turn uses the agent's mode, or the conversation's mode (Plan in Chat). `#` at the start of the prompt suggests the agents. When NAME is not an agent, the message is sent as written.

### Project agents

In a project with `AGENTS.md`, the file `.agents/agents/NAME.md` adds an agent or replaces the built-in agent with the same name. Ferret reads it only inside the project, without following symbolic links, up to 32 KiB.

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

| Field | Values |
|---|---|
| `name` | Required. The file name without `.md`: letters, digits, `-` and `_`, up to 64 characters. |
| `description` | Required. One line; the model reads it to choose an agent to delegate to. |
| `tools` | Tool names, including `delegate`, as `[a, b]`, as lines starting with `- ` or separated by commas. Without it, every tool of the mode. |
| `mode` | `plan` or `build`. |
| `permission` | `ask`, `auto`, `full` or `read_only`. |
| `model` | An Ollama model name or an absolute GGUF path. Without it, the conversation's model. |
| `max_steps` | 1 to 1024. |
| `temperature` | 0 to 5. |

The text after the frontmatter is the agent's instructions and cannot be empty. Other fields are ignored. An agent never gets more than the session allows: a `plan` agent never changes files, a Plan turn stays read-only, and `permission` can only make the level of `/permissions` stricter. When an agent uses another model, Ferret shows a warning and loads that model for its turn.

### Delegation

With `delegate`, an agent gives a self-contained task to another agent. The delegated agent starts without the conversation: it receives only its instructions and the task. It runs within the limits of the calling turn and of its own file and cannot delegate again. Its steps appear under the call, the last three unless Ctrl+T expands them, and its approvals start with its name. The caller receives its final answer, up to 2 KiB, and the files it changed with `edit`, `write` and `delete`; files changed by commands are not listed.

## Keyboard

| Key | Action |
|---|---|
| Enter | Send |
| Shift+Enter, Alt+Enter, Ctrl+J | New line |
| ↑ / ↓ | Prompts you sent, from any conversation; ↓ past the newest restores your draft |
| Home / Ctrl+A, End / Ctrl+E | Start or end of the line |
| Shift+Tab | Chat / Plan / Build |
| Alt+M | Model picker |
| Alt+S | Inference settings |
| ← | Thread command center: filter by status with Tab, group by project with g. Opening, creating or deleting waits for a running answer |
| F2 | Warnings: k keep · Esc dismiss · Ctrl+O copy |
| F3 | Find text |
| Ctrl+T | Expand command, tool output and reasoning |
| PgUp / PgDn | Scroll the conversation |
| Ctrl+O | Copy the last answer as Markdown |
| F6 / F7 | Approve or decline a plan or a tool call |
| y / n / a / s | At a tool approval: allow, decline with an optional reason, always allow this tool, stop the turn |
| Esc | Interrupt the answer or the command |
| Ctrl+C / Ctrl+C Ctrl+C | Clear the prompt / exit |
| Ctrl+D × 2 | Delete the conversation |
| ? | Keyboard shortcuts |

The prompt wraps and grows up to six lines. Type `/` to filter commands and Tab to complete. The conversation shows formatted Markdown with syntax highlighting; code fences and heading markers stay visible. Ctrl+O copies the original Markdown with code fences and language tags.

## Commands

| Command | Action |
|---|---|
| `/chat`, `/plan`, `/build` | Select the mode. |
| `/agent [NAME]`, `/agents` | Choose or list the agents, as described in Agents. |
| `/new`, `/clear` | Start a new conversation in Chat. |
| `/sessions`, `/resume` | Open the thread command center: Tab/Shift+Tab filter · g group · ↑/↓ · Enter · Esc · n new · Ctrl+D ×2 delete. |
| `/rename TITLE` | Rename the conversation. |
| `/delete confirm` | Delete the conversation. |
| `/export FILE` | Save the conversation as Markdown in the working directory. The file must not exist. |
| `/retry`, `/regen` | Generate the last answer again. |
| `/edit TEXT` | Replace your last message and generate again. |
| `/system TEXT` | Set the system message of the conversation. |
| `/compact` | Summarize older turns with the current model, as described in Speed and context. |
| `/undo` | Restore the files changed by the last Build turn and remove the turn, as described in Checkpoints. |
| `/bench` | Measure the speed of the current model, as described in Benchmark. |
| `/model`, `/gguf` | Open the model picker and its reasoning level panel; `/gguf` lists only GGUF files. |
| `/default MODEL` | Save the default model. |
| `/import PATH` | Add a GGUF file, by absolute path, to the picker. |
| `/forget PATH` | Remove an imported GGUF from the picker. The file is kept. |
| `/inspect PATH` | Show the metadata of a GGUF file. |
| `/storage DIRECTORY` | Change the model directory (absolute path). |
| `/devices` | Show the runtime versions, the llama.cpp devices and the memory. |
| `/set`, `/settings` | Inference settings, described below. |
| `/permissions` | Choose the permission level of Build. |
| `/cd [DIRECTORY]` | Show or change the working directory. |
| `/workspace DIRECTORY` | Open a project directory in a new conversation. |
| `/read PATH` | Show a project file, up to 32 KiB. |

Other input:

- `!command` runs a shell command in the working directory, for example `!pwd`. Its output, up to 32 KiB, is folded under the command, saved in the conversation and sent with your next message. Esc interrupts it. It is not available in Plan.
- `@path/to/file` attaches a project file to the message.
- `#explorer task` sends the message to an agent.
- `$example` uses the skill `.agents/skills/example/SKILL.md`. Suggestions come from `AGENTS.md` and the project's skill directory.

Each launch opens a new conversation. When you resume a conversation from another directory, Enter switches to its directory and Esc cancels.

### Checkpoints

Before each Build turn, Ferret records the project files, and after the turn it records them again. `/undo` restores the files changed by the most recent turn that still has a checkpoint and removes that turn and the later messages from the conversation. Repeating `/undo` goes further back. A file that changed after the turn, for example in your editor, is kept and listed. Ferret keeps the last 20 checkpoints of each conversation.

In a Git repository, checkpoints are commits under `refs/ferret/` made with a separate index: your index, branches and stash do not change. In other directories, Ferret copies up to 2000 files and 64 MiB to `$XDG_STATE_HOME/argvus/ferret/checkpoints/`, skipping `.git`, `target` and `node_modules`. Files changed by commands outside the project are not restored.

### Benchmark

`/bench` sends the same prompt to the current model, generates 128 tokens with temperature 0 and seed 1, and shows the prompt and generation speed. Each run is saved with the model's launch settings, and the result shows the last five runs of the same model with the change in speed, so you can compare `/set` values.

## Headless mode

`-p TASK` runs one turn without the interface, for scripts and Makefiles:

```bash
argvus ferret -p "Review the uncommitted changes" --agent reviewer --permission read-only
git diff | argvus ferret -p - --mode plan
```

| Option | Values |
|---|---|
| `-p`, `--prompt` | The task. `-` reads it from standard input. |
| `--agent` | An agent name. |
| `--mode` | `chat`, `plan` or `build`. Default: `build`. |
| `--permission` | `ask`, `auto`, `full` or `read-only`. Default: `ask`. |
| `--model` | An Ollama model or an absolute GGUF path. Default: the saved default model. |
| `--workspace` | The project directory. Default: the current directory. |

The answer goes to standard output; tool calls, the steps of delegated agents, warnings go to standard error. Nobody can approve a call, so calls that would ask are declined and the model is told why; choose `--permission` for what the task needs. The conversation is not saved. The exit status is 0 when the turn finishes with an answer, 1 when it stops or fails and 2 for invalid options or a missing model.

## Inference settings

Values you do not set use the defaults of the model and the runtime, as in `llama-cli` and `ollama run`, and are not sent. Ferret only sets the context: 4096 tokens in Chat and 8192 in Plan and Build, unless you choose another value.

### The /set command

```text
/set --temp=0.7 -c=4096            set values with llama.cpp flags
/set temperature=0.7 context=4096  or with the setting names
/set reset --temp                  clear one value
/set reset all                     clear every global value
/set                               open the settings screen
```

Every value needs `=`, and one line can set several values. `/set` changes the global values and then shows the equivalent command. With an Ollama model, `-c`, `-t`, `-ngl` and `-b` set `num_ctx`, `num_thread`, `num_gpu` and `num_batch`. `extra_args` takes the rest of the line, for example `/set extra_args=--no-warmup --mlock`.

The positional form `/set Vulkan0 3 4 2048 0.7 512 0.95 40 1.1 -` still works but is deprecated.

### Settings screen

`Alt+S`, `/settings` or `/set` without arguments opens the settings screen. Each row shows the value, its flag and where it comes from: model default, Ferret default, global or this model. Rows that the current runtime does not use are dimmed. The bottom of the screen shows the equivalent command.

| Key | Action |
|---|---|
| ↑ / ↓, PgUp / PgDn, Home / End | Move |
| Enter | Edit the value; Enter applies, Esc cancels and an empty value clears it |
| ← / → | Choose among the allowed values or the detected devices |
| Del, Backspace | Clear the value |
| Tab | Switch between global values and the values of the current model |
| Ctrl+S | Save |
| Ctrl+O | Copy the equivalent `llama-server` command or Ollama options |
| Esc | Close; with unsaved changes, Enter discards them and any other key keeps editing |

Model values override global values for that model only. GGUF models are identified by their path and Ollama models by their name.

### Launch settings (llama.cpp)

These are `llama-server` options. A change restarts `llama-server` on the next message.

| Setting | Flags | Values | Meaning |
|---|---|---|---|
| `device` | `--device`, `-dev` | `none` or names separated by commas, such as `Vulkan0` | Devices used for inference. `none` uses only the CPU. |
| `gpu_layers` | `-ngl`, `--gpu-layers`, `--n-gpu-layers` | number, `auto`, `all` | Model layers placed on the GPU. |
| `threads` | `-t`, `--threads` | 1 or more | CPU threads used to generate. |
| `threads_batch` | `-tb`, `--threads-batch` | 1 or more | CPU threads used to read the prompt. |
| `context` | `-c`, `--ctx-size` | 256 to 4194304 | Context size in tokens. Default: 4096 in Chat, 8192 in Plan and Build. |
| `batch` | `-b`, `--batch-size` | 1 or more | Logical batch size for reading the prompt. |
| `ubatch` | `-ub`, `--ubatch-size` | 1 or more | Physical batch size. |
| `flash_attn` | `-fa`, `--flash-attn` | `on`, `off`, `auto` | Flash attention. |
| `cache_type_k` | `-ctk`, `--cache-type-k` | `f32`, `f16`, `bf16`, `f8_e4m3`, `q8_0`, `q4_0`, `q4_1`, `iq4_nl`, `q5_0`, `q5_1` | Data type of the K cache. Quantized types use less memory. |
| `cache_type_v` | `-ctv`, `--cache-type-v` | same as `cache_type_k` | Data type of the V cache. |
| `load_mode` | `-lm`, `--load-mode` | `auto`, `none`, `mmap`, `mlock`, `mmap+mlock`, `dio` | How the model file is loaded into memory. |
| `extra_args` | — | `llama-server` arguments | Other `llama-server` options. |

### Sampling settings (llama.cpp and Ollama)

These values travel with each request and apply to the next message without a restart.

| Setting | Flags | Values | Meaning |
|---|---|---|---|
| `temperature` | `--temp`, `--temperature` | 0 to 5 | Randomness of the answer. Lower values are more predictable. |
| `top_k` | `--top-k` | 0 to 100000 | Choose only among the k most likely tokens. 0 disables it. |
| `top_p` | `--top-p` | 0 to 1 | Choose among the most likely tokens up to this total probability. |
| `min_p` | `--min-p` | 0 to 1 | Discard tokens less likely than this fraction of the most likely token. |
| `typical_p` | `--typical`, `--typical-p` | 0 to 1 | Locally typical sampling. 1 disables it. |
| `repeat_penalty` | `--repeat-penalty` | 0 to 5 | Penalty for repeated tokens. 1 disables it. |
| `repeat_last_n` | `--repeat-last-n` | -1 or more | Recent tokens checked for repetition. -1 uses the whole context. |
| `presence_penalty` | `--presence-penalty` | -2 to 2 | Penalty for tokens that already appeared. |
| `frequency_penalty` | `--frequency-penalty` | -2 to 2 | Penalty that grows with how often a token appeared. |
| `seed` | `-s`, `--seed` | 0 to 4294967295 | Random seed. The same seed and values repeat the answer. |
| `max_tokens` | `-n`, `--n-predict`, `--predict` | 1 or more, less than the context | Maximum length of the answer. Sent to Ollama as `num_predict`. |

### Ollama settings

| Setting | Flags | Values | Meaning |
|---|---|---|---|
| `num_ctx` | `-c` with an Ollama model | 256 to 4194304 | Context size. Default: 4096 in Chat, 8192 in Plan and Build. |
| `num_gpu` | `-ngl` with an Ollama model | -1 or more | Layers placed on the GPU. |
| `num_thread` | `-t` with an Ollama model | 1 or more | CPU threads. |
| `num_batch` | `-b` with an Ollama model | 1 or more | Batch size for reading the prompt. |
| `keep_alive` | — | duration such as `5m`, `1h`, `0` or `-1` | How long Ollama keeps the model loaded. `-1` keeps it loaded. |

### Agent settings (Plan and Build)

| Setting | Flags | Values | Meaning |
|---|---|---|---|
| `max_steps` | — | 1 to 1024 | Model steps one Plan or Build turn may take. Default: 16. |

A turn also stops when the model requests the same tool call, with the same arguments, for the third time.

### Shell settings (Build)

These values are global: a model cannot override them.

| Setting | Flags | Values | Meaning |
|---|---|---|---|
| `shell_allow` | — | commands separated by commas, such as `cargo check, cargo test, git status, git diff` | Commands that run in the sandbox without confirmation: in Automatic even with network, in Read only even though commands otherwise ask. A command matches when its first words are an entry and it contains none of `;`, `&`, `\|`, `>`, `<`, a backtick or `$(`. Empty by default. |
| `ro_binds` | — | directories separated by commas, such as `~/.cargo/bin, ~/.rustup` | Directories mounted read-only in the sandbox at the same path. `~/` is your home directory. Their `bin` directories come first in `PATH`. |

In `/set`, a list takes the following words up to the next setting, for example `/set shell_allow=cargo check, cargo test`.

### Arguments managed by Ferret

Ferret always starts `llama-server` with the model, `--host 127.0.0.1`, a free port, a random API key, `--offline`, `--no-webui`, `--jinja`, `--parallel 1` and `--no-context-shift`. `extra_args` rejects options that open the server to the network, enable its web interface, tools or agent, or load another model, such as `--host`, `--port`, `--api-key`, `-m` and `-hf`. An option that has its own setting, such as `-c`, is refused with the name of that setting.

### Reasoning

| Setting | Flags | Values | Meaning |
|---|---|---|---|
| `effort` | — | `off`, `on`, `low`, `medium`, `high` | Reasoning level for Ollama and llama.cpp. Set it in the Reasoning group of the settings or with `/set effort=high`; `reasoning` and `think` are accepted as aliases. |

Models that reason before they answer, such as `qwen3`, stream their reasoning first. Ferret shows it live in a dimmed "Thinking…" block with the last six lines. When the answer starts, the block folds into one line, "Thought · N lines · Ctrl+T", and Ctrl+T expands it. Ferret neither saves the reasoning nor sends it back to the model. Plan and Build show it for each step; the reasoning of delegated agents stays hidden. To get faster answers from an Ollama model, turn reasoning off with `/set effort=off` or in the settings (Alt+S). In headless mode, Ferret writes the same "Thinking…" notice to standard error when the model starts reasoning; the reasoning itself is not printed.

Choosing a model that accepts a reasoning level opens the panel "Select reasoning level for <model>". Enter saves the level as that model's default for every conversation and clears a choice made only for the current conversation. `s` uses the level only in the current conversation; it is saved with that conversation and kept when it is resumed. Esc returns to the model list. "(default)" marks the model's own default and "(current)" the level in use. Models without a reasoning control are selected directly. The levels depend on the model: gpt-oss accepts low, medium (default) and high; reasoning models such as qwen3 accept off and on (default on); other models receive no setting. A level the model does not accept is fitted: on becomes the model's default, off on gpt-oss becomes low because gpt-oss cannot stop reasoning, and a level on an off/on model becomes on. The level in effect is the current conversation's choice, then the model's setting, then the global setting.

### Speed and context

After each answer, the status line shows `[ Prompt: … t/s | Generation: … t/s ]`, as `llama-cli` does, and the context in use. When a conversation no longer fits in the context, Ferret leaves the oldest turns out of the request and shows a warning. They remain in the saved conversation. Ferret reserves `max_tokens`, or a quarter of the context, for the answer.

In Plan and Build, Ferret first replaces the oldest tool results with a short note that tells the model how to read them again, keeping the latest result whole; only then does it leave turns out. When you do not set the context, Plan and Build use 8192 tokens. A value below 8192 that you set shows a warning in Plan and Build: Alt+S opens the settings to raise it.

`/compact` asks the current model to summarize every turn except the last two. Later requests send the summary in place of those turns, and a new `/compact` extends it. The saved conversation keeps all messages; editing or regenerating a summarized message removes the summary.

## Permissions

`/permissions` chooses what Build can do:

- **Ask**: confirm network access and access outside the project. Commands run in a Bubblewrap sandbox without network.
- **Automatic**: like Ask, and also runs the commands of `shell_allow` with network without confirmation.
- **Full access**: run Build tools without confirmation, directly under your account, except for files outside the working directory.
- **Read only**: confirm file changes and commands. Commands see the project as read-only; those of `shell_allow` run without confirmation.

Deleting a file, overwriting a file that changed and any file outside the working directory always ask for confirmation. MCP tools that are not read-only and `argvus__theme_apply` ask unless the permission is Full access. At an approval, y or F6 allows; n declines and lets you type a reason that the model reads (Enter sends it, F7 declines without one); a allows the same tool for the same reason until you start or open another conversation or change the working directory; s stops the turn. The approval of an edit or of a file replacement shows the change as a diff, up to 40 lines. In the conversation, file changes show only the operation and the file path; Ctrl+T shows the tool results. Changing the working directory returns the permission to Ask.

In the sandbox, the home directory is empty except for the `ro_binds` directories, Cargo uses a temporary `CARGO_HOME`, and `/etc/ssl` and `/etc/ld.so.cache` are available.

## Files and configuration

- Conversations, the prompt history (the newest 1000 prompts) and `/bench` results (SQLite): `$XDG_DATA_HOME/argvus/ferret/history.sqlite3` (`~/.local/share/argvus/ferret/history.sqlite3`).
- Managed models: `$XDG_DATA_HOME/argvus/ferret/models/`.
- Checkpoints outside Git: `$XDG_STATE_HOME/argvus/ferret/checkpoints/` (`~/.local/state/argvus/ferret/checkpoints/`).
- Project hooks: `.agents/hooks.json` in a project with `AGENTS.md`.
- ARGVUS settings: `~/.config/argvus/config/extensions.json`, under `ferret`:
  - `default_model`: the model selected at startup;
  - `model_directory`: the model directory;
  - `inference`: the global inference settings;
  - `models`: the values of each model;
  - `shell`: `allow` and `ro_binds`, the shell settings;
  - `mcp`: the MCP servers, each with `command`, `args`, `env` and `enabled`.

Settings stored by older versions are converted on the next start. Values equal to the old defaults are removed, so the model defaults apply. Data in `$XDG_DATA_HOME/argvus/prompt` moves to `$XDG_DATA_HOME/argvus/ferret`.

## Troubleshooting

- **“ARGVUS Ferret requires the optional argvus-ai package”**: install it with `sudo pacman -S argvus-ai`.
- **No GPU in `llama-server --list-devices`**: install `ggml-vulkan` and the Vulkan driver for your GPU, then check `vulkaninfo --summary`.
- **`llama-server` does not start or runs out of memory**: lower `-ngl`, the context (`-c`) or use `-ctk=q8_0 -ctv=q8_0`. `--device=none` runs on the CPU.
- **An Ollama model is missing from the picker**: download it with `ollama pull` and check that Ollama is 0.40 or newer with `ollama --version`.
- **“The latest turn and system prompt exceed the model context”**: increase the context with `-c` or shorten the message.
