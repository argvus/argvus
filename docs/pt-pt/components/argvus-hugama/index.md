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

Cada arranque inicia uma conversa nova. Use `/sessions` para retomar outra. Confirme com Enter para mudar de diretório ou cancele com Esc.

- Diretório de trabalho — `/cd ../` · `!pwd`
- Eliminar conversa — `/sessions` → `Ctrl+D` → `Ctrl+D`
- Histórico do prompt — `↑` / `↓`
- Limpar / Sair — `Ctrl+C` / `Ctrl+C Ctrl+C`
- `.agents/skills/example/SKILL.md` → `$example`

Escreva `/` para filtrar os comandos e use Tab para completar. Um comando como `!pwd` é executado na shell local. O resultado (até 32 KiB) fica na conversa e é enviado como contexto com a mensagem seguinte. Use Esc para interromper.

O texto do prompt muda de linha automaticamente, até seis linhas visíveis. O rodapé mostra Plan mode junto dos avisos durante o planeamento. Shift+Tab alterna o modo.

`?` → `Ctrl+T` · `F3` · `PgUp` / `PgDn` · `@path/to/file` · `Alt+M` (`/models`)

O seletor de modelos abre no rodapé. Um ponto assinala o modelo atual. A segunda coluna apresenta os metadados GGUF ou os detalhes do Ollama disponíveis.

A saída da shell fica recolhida junto ao comando. Ctrl+T expande a saída. As sugestões de skills usam o AGENTS.md e a pasta de skills do projeto.

A conversa apresenta Markdown formatado e realça a sintaxe dos blocos de código reconhecidos. `Ctrl+O` copia o Markdown original, incluindo os delimitadores e a linguagem do bloco.

Plan permite consultar ficheiros do projeto. F6 implementa a proposta em Build, que pode criar e editar ficheiros. Para comandos de shell, F6 executa o comando apresentado e F7 recusa. Ctrl+T mostra os resultados.

Eliminar ficheiro / Substituir ficheiro alterado → `F6` Aprovar · `F7` Recusar.
