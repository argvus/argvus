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
