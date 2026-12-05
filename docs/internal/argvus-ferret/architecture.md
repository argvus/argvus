# ARGVUS Ferret

The CLI links `argvus-ferret` as a library. The Ratatui interface uses the shared conversation controller, storage and runtime adapters. The optional `argvus-ai` package owns desktop and menu discovery. The CLI checks the packaged helper before opening history or a runtime.

`ConfigStore` owns the existing /extensions/ferret settings. SQLite stores conversation revisions under `$XDG_DATA_HOME/argvus/ferret/history.sqlite3`. A guarded revision prevents a stale window from replacing a newer conversation. The model directory can be selected independently. GGUF files in external caches are referenced by path. The model picker reads the local Hugging Face cache and queries an already-running local Ollama. It lists only the first shard of complete split GGUF models.

llama.cpp uses a private loopback server and the model's chat template. Ollama uses the loopback API and an explicit local model reference. Ferret starts its own Ollama process on demand when the default endpoint is unavailable. A long-lived inference worker keeps the runtime for the selected model across turns. It replaces the runtime when the model changes or, for GGUF models, when a launch option changes. Sampling changes apply to the next request without a restart. Owned processes die with the application. The inference.lock file beside history.sqlite3 serializes active inference across terminal sessions. Startup takes ferret-migration.lock in the parent directory before moving legacy data. If both directories exist, initialization reports both paths and preserves them.

## Inference settings

`argvus_ferret::settings` holds the parameter table, the layered `Options` and the request mapping. Each parameter has a group (launch, sampling or Ollama), its llama.cpp flags, its llama-server request field, its Ollama field and an i18n label `param_<name>`. An unset value is absent from both the command line and the request, so the model and runtime defaults apply as with `llama-cli` and `ollama run`. The only Ferret default is the context, 4096 tokens.

`ConfigStore` keeps the global layer at /extensions/ferret/inference with `"version": 2` and per-model overrides at /extensions/ferret/models, keyed by GGUF path or Ollama name. `Layers::effective` merges them and `Layers::source` reports runtime default, Ferret default, global or model for the settings screen. Version 1 stored every field with a value. Loading it keeps the context and the values that differ from the old defaults, writes version 2 back and reports a warning. `parse_set` accepts flags, long names, `reset` and `reset all`; the positional form still parses and reports a deprecation warning. `check_extra_args` rejects flags that open the server to the network, enable its web UI, tools or agent, or replace the model, and points flags that have their own setting to it.

`crates/argvus-cli/src/ferret/config.rs` loads and saves the two layers. `settings_view.rs` draws the settings screen, edits a copy of the layers and returns `Save` or `Copy` actions to the TUI. It probes `llama-server --list-devices` in a background thread. `equivalent_command` renders the matching `llama-server` command or the Ollama options.

## Interactive sessions

A new window starts with an unsaved conversation in Chat mode. Each saved conversation carries its working directory and its mode (`chat`, `plan` or `build`) in the JSON body. Older bodies deserialize with an unknown directory and Chat mode.

Chat sends the transcript through `context::chat_messages` and `Runtime::chat_events`. The request contains the messages, `stream` and the values the user set, without tools or a Ferret system prompt. A system message is added only for `/system` text or attached file references. Earlier turns that do not fit the context budget are omitted from the request, and the budget reserves `max_tokens` or a quarter of the context for the reply. Plan and Build use the agent loop described below. After each turn the status line shows the prompt and generation rates reported by the runtime and the context in use, which is the sum of prompt, cached and output tokens. The picker checks the selected revision before deleting a conversation.

Shell submissions use a separate process group with noninteractive stdin. The worker drains combined stdout and stderr and retains at most 32 KiB, plus a truncation marker and exit status. The command and its result become conversation context. Skill references resolve against the current directory at submission time through the bounded workspace reader.

## Agent execution

Plan exposes project-relative list, search and read operations. Build applies the permission level stored in the conversation. Ask and Auto run local model shell commands inside a Bubblewrap workspace with networking disabled by default. Auto also permits the predefined Hugging Face metadata request. External paths, unrestricted shell, deletions through the file tool and changed-file replacements require approval. Read Only requires approval for writes and shell requests and mounts the workspace read-only for sandboxed commands. Full access runs Build tools directly under the current account. F6 accepts the displayed operation and F7 declines it. The worker rechecks the file contents before applying an approved replacement or deletion.

The adapters accept streamed function calls from llama.cpp and tool-capable Ollama models. The worker validates arguments against the local action type and enforces the current mode at execution. A constrained JSON decision can select an action when implementing a plan. A turn has a maximum of sixteen inference steps. The session stores proposed plans with a distinct message role and translates that role to assistant when building the inference request.

## Verification

Run `make validate` in the main and optional repositories. The Ferret tests exercise SQLite revision conflicts, endpoint validation, SSE fragmentation and cancellation, Markdown and catalog parsing, settings parsing and migration, and the exact Chat request body against a local fake server. The ignored tests exercise installed runtimes and public catalogs.

```bash
ARGVUS_TEST_GGUF=/absolute/model.gguf cargo test --locked -p argvus-ferret local_llama_stream -- --ignored
ARGVUS_TEST_GGUF=/absolute/model.gguf ARGVUS_TEST_GPU=Vulkan0 cargo test --locked -p argvus-ferret local_llama_stream -- --ignored
ARGVUS_TEST_OLLAMA_MODEL=qwen2.5:0.5b cargo test --locked -p argvus-ferret local_ollama_stream -- --ignored
ARGVUS_TEST_MODEL_DIRECTORY=/tmp/argvus/prompt-model-test cargo test --locked -p argvus-ferret live_catalogs_and_gguf_resume -- --ignored
```

The Hugging Face credential is optional and comes from `HF_TOKEN`. Child inference runtimes do not inherit it. The remote Ollama catalog adapter uses a cached HTML view. Direct tags remain usable through the Ollama pull API.
