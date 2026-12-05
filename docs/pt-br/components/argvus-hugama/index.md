# ARGVUS Hugama

O ARGVUS Hugama é um aplicativo de chat local para modelos GGUF e Ollama. Instale o pacote opcional `argvus-ai` para disponibilizá-lo no launcher e no menu de IA.

```bash
argvus hugama
argvus hugama --workspace /path/to/project
```


O histórico e os GGUF gerenciados ficam em `$XDG_DATA_HOME/argvus/prompt` ou em `~/.local/share/argvus/prompt` por padrão. A remoção de `argvus-ai` preserva esses dados. Os runtimes iniciam sob demanda. Para aceleração Vulkan no llama.cpp, instale `ggml-vulkan` se o sistema oferecer suporte e selecione o dispositivo detectado.


Na GTX 750 Ti com Qwen2.5 3B Q4_K_M, selecione `Vulkan0`, três camadas de GPU, quatro threads, contexto de 2048 e temperatura de 0,7. Na TUI, use `/set Vulkan0 3 4 2048 0.7 512 0.95 40 1.1 -`.

Use `/models` e Enter para abrir o seletor. Navegue com as setas, selecione com Enter e feche com Esc. A lista mostra modelos do Ollama já em execução e arquivos GGUF locais, incluindo o cache do Hugging Face.

`Enter` enviar · `Shift+Enter` nova linha · `F2` comandos e avisos · `?` atalhos · `← / /resume` conversas.

Cada abertura inicia uma conversa nova. Use `/sessions` para retomar outra. Confirme com Enter para trocar de diretório ou cancele com Esc.

- Diretório de trabalho — `/cd ../` · `!pwd`
- Excluir conversa — `/sessions` → `Ctrl+D` → `Ctrl+D`
- Histórico do prompt — `↑` / `↓`
- Limpar / Sair — `Ctrl+C` / `Ctrl+C Ctrl+C`
- `.agents/skills/example/SKILL.md` → `$example`

Digite `/` para filtrar os comandos e use Tab para completar. Um comando como `!pwd` roda no shell local. A saída (até 32 KiB) fica na conversa e segue como contexto na próxima mensagem ao modelo. Use Esc para interromper.

O prompt quebra o texto automaticamente e cresce até seis linhas visíveis. No rodapé, Plan mode aparece ao lado dos avisos enquanto o planejamento está ativo. Shift+Tab alterna o modo.

`?` → `Ctrl+T` · `F3` · `PgUp` / `PgDn` · `@path/to/file` · `Alt+M` (`/models`)

O seletor de modelos abre no rodapé. Um ponto marca o modelo atual. A segunda coluna mostra os metadados disponíveis do GGUF ou os detalhes informados pelo Ollama.

A saída do shell fica recolhida sob o comando. Ctrl+T expande a saída. As sugestões de skills usam o AGENTS.md e a pasta de skills do projeto.

A conversa exibe Markdown formatado e destaca a sintaxe dos blocos de código reconhecidos. `Ctrl+O` copia o Markdown original, incluindo as três crases e a linguagem do bloco.

Plan permite consultar arquivos do projeto. F6 implementa a proposta em Build, que pode criar e editar arquivos. Para comandos de shell, F6 executa o comando exibido e F7 recusa. Ctrl+T mostra os resultados.

Excluir arquivo / Sobrescrever arquivo alterado → `F6` Aprovar · `F7` Recusar.
