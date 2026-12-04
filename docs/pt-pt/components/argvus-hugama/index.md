# ARGVUS Hugama

O ARGVUS Hugama é uma aplicação de conversação local para modelos GGUF e Ollama. Instale o pacote opcional `argvus-ai` para o disponibilizar no lançador e no menu de IA.

```bash
argvus hugama
argvus hugama --workspace /path/to/project
```


O histórico e os GGUF gerenciados ficam em `$XDG_DATA_HOME/argvus/prompt` ou em `~/.local/share/argvus/prompt` por padrão. A remoção de `argvus-ai` preserva esses dados. Os runtimes iniciam sob demanda. Para aceleração Vulkan no llama.cpp, instale `ggml-vulkan` se o sistema oferecer suporte e selecione o dispositivo detectado.


Na GTX 750 Ti com Qwen2.5 3B Q4_K_M, selecione `Vulkan0`, três camadas de GPU, quatro threads, contexto de 2048 e temperatura de 0,7. Na TUI, use `/set Vulkan0 3 4 2048 0.7 512 0.95 40 1.1 -`.

Use `/models` e Enter para abrir o seletor. Navegue com as setas, selecione com Enter e feche com Esc. A lista mostra modelos do Ollama já em execução e arquivos GGUF locais, incluindo o cache do Hugging Face.

`Enter` enviar · `Shift+Enter` nova linha · `F2` comandos e avisos · `?` atalhos · `← / /resume` conversas.
