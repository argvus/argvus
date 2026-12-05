# ARGVUS Ferret

The CLI links `argvus-ferret` as a library. The Ratatui interface uses the shared conversation controller, storage and runtime adapters. The optional `argvus-ai` package owns desktop and menu discovery. The CLI checks the packaged helper before opening history or a runtime.

`ConfigStore` owns the existing /extensions/ferret settings. SQLite stores conversation revisions under `$XDG_DATA_HOME/argvus/ferret/history.sqlite3`. A guarded revision prevents a stale window from replacing a newer conversation. The model directory can be selected independently. GGUF files in external caches are referenced by path. The model picker reads the local Hugging Face cache and queries an already-running local Ollama. It lists only the first shard of complete split GGUF models.

llama.cpp uses a private loopback server and the model's chat template. Ollama uses the loopback API and an explicit local model reference. Ferret starts its own Ollama process on demand when the default endpoint is unavailable. A long-lived inference worker keeps the runtime for the selected model and options across turns. It replaces the runtime when either changes. Owned processes die with the application. The inference.lock file beside history.sqlite3 serializes active inference across terminal sessions. Startup takes ferret-migration.lock in the parent directory before moving legacy data. If both directories exist, initialization reports both paths and preserves them.

## Interactive sessions

A new window starts with an unsaved conversation. Each saved conversation can carry its working directory in the JSON body. Older bodies deserialize with an unknown directory. The picker checks the selected revision before deleting a conversation.

Shell submissions use a separate process group with noninteractive stdin. The worker drains combined stdout and stderr and retains at most 32 KiB, plus a truncation marker and exit status. The command and its result become conversation context. Skill references resolve against the current directory at submission time through the bounded workspace reader.

## Agent execution

Plan exposes project-relative list, search and read operations. Build applies the permission level stored in the conversation. Ask and Auto run local model shell commands inside a Bubblewrap workspace with networking disabled by default. Auto also permits the predefined Hugging Face metadata request. External paths, unrestricted shell, deletions through the file tool and changed-file replacements require approval. Read Only requires approval for writes and shell requests and mounts the workspace read-only for sandboxed commands. Full access runs Build tools directly under the current account. F6 accepts the displayed operation and F7 declines it. The worker rechecks the file contents before applying an approved replacement or deletion.

The adapters accept streamed function calls from llama.cpp and tool-capable Ollama models. The worker validates arguments against the local action type and enforces the current mode at execution. A constrained JSON decision can select an action when implementing a plan. A turn has a maximum of sixteen inference steps. The session stores proposed plans with a distinct message role and translates that role to assistant when building the inference request.

## Verification

Run `make validate` in the main and optional repositories. The Ferret tests exercise SQLite revision conflicts, endpoint validation, SSE fragmentation and cancellation, Markdown and catalog parsing. The ignored tests exercise installed runtimes and public catalogs.

```bash
ARGVUS_TEST_GGUF=/absolute/model.gguf cargo test --locked -p argvus-ferret local_llama_stream -- --ignored
ARGVUS_TEST_GGUF=/absolute/model.gguf ARGVUS_TEST_GPU=Vulkan0 cargo test --locked -p argvus-ferret local_llama_stream -- --ignored
ARGVUS_TEST_OLLAMA_MODEL=qwen2.5:0.5b cargo test --locked -p argvus-ferret local_ollama_stream -- --ignored
ARGVUS_TEST_MODEL_DIRECTORY=/tmp/argvus/prompt-model-test cargo test --locked -p argvus-ferret live_catalogs_and_gguf_resume -- --ignored
```

The Hugging Face credential is optional and comes from `HF_TOKEN`. Child inference runtimes do not inherit it. The remote Ollama catalog adapter uses a cached HTML view. Direct tags remain usable through the Ollama pull API.
