# ARGVUS Ferret

O ARGVUS Ferret é um aplicativo de chat local para modelos GGUF e Ollama. Instale o pacote opcional `argvus-ai` para disponibilizá-lo no launcher e no menu de IA.

```bash
argvus ferret
argvus ferret --workspace /path/to/project
```


O histórico e os GGUF gerenciados ficam em `$XDG_DATA_HOME/argvus/ferret` ou em `~/.local/share/argvus/ferret` por padrão. A remoção de `argvus-ai` preserva esses dados. Os runtimes iniciam sob demanda. Para aceleração Vulkan no llama.cpp, instale `ggml-vulkan` se o sistema oferecer suporte e selecione o dispositivo detectado.


Na GTX 750 Ti com Qwen2.5 3B Q4_K_M, selecione `Vulkan0`, três camadas de GPU, quatro threads, contexto de 2048 e temperatura de 0,7. Na TUI, use `/set Vulkan0 3 4 2048 0.7 512 0.95 40 1.1 -`.

## Instalar os runtimes e baixar modelos

O pacote `argvus` depende de `llama-cpp` e Ollama. Para usar pelo terminal, instale-os explicitamente com `sudo pacman -S llama-cpp ollama`. A aceleração Vulkan é opcional. Instale `ggml-vulkan` para llama.cpp ou `ollama-vulkan` para Ollama, se forem compatíveis com sua GPU. O pacote opcional `argvus-ai` integra o Ferret ao launcher e ao menu de IA.

Baixe um modelo GGUF do Hugging Face com llama.cpp e inicie-o pelo CLI local:

```bash
llama-cli -hf bartowski/Qwen2.5-1.5B-Instruct-GGUF:Q4_K_M
```

A opção `-hf` baixa o repositório e a quantização no primeiro uso. Para usar o runtime Ollama, baixe e inicie um modelo com:

```bash
ollama run qwen2.5-coder:1.5b
```

O `ollama run` baixa o modelo se ainda não estiver instalado. Mantenha o serviço Ollama local disponível ao usar esse modelo no Ferret. Os comandos acima executam os modelos diretamente no terminal. No Ferret, abra `/models` e selecione um modelo, ou informe o nome do modelo Ollama. O Ferret inicia llama.cpp para arquivos GGUF selecionados e conecta-se automaticamente ao Ollama local.

Use `/models` e Enter para abrir o seletor. Navegue com as setas, selecione com Enter e feche com Esc. A lista mostra modelos do Ollama já em execução e arquivos GGUF locais, incluindo o cache do Hugging Face.

`Enter` enviar · `Shift+Enter` nova linha · `F2` Avisos · `?` atalhos · `← / /resume` conversas.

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

Plan permite consultar arquivos do projeto. F6 implementa a proposta em Build, que pode criar e editar arquivos. Ctrl+T mostra os resultados.

Excluir arquivo / Sobrescrever arquivo alterado → `F6` Aprovar · `F7` Recusar.

`/sessions` · Detalhes da sessão · ↑/↓ · Enter · Esc · n · Ctrl+D ×2.

`F2` — Avisos. k Manter · Esc Descartar · Ctrl+O Copiar.

`/permissions` — Permissões

- **Perguntar** — Confirmar acesso à rede e fora do projeto.
- **Automático** — Permitir uma consulta de rede predefinida.
- **Acesso total** — Executar ferramentas de Build sem confirmação.
- **Somente leitura** — Confirmar alterações em arquivos.

Ao editar arquivos, o Ferret mostra apenas a operação e o caminho do arquivo.

## Sessões e configurações

Novas sessões abrem em Build. Plan consulta arquivos e apresenta um plano em Markdown.

- Sessões (SQLite) — `$XDG_DATA_HOME/argvus/ferret/history.sqlite3` (`~/.local/share/argvus/ferret/history.sqlite3`).
- Modelos gerenciados — `$XDG_DATA_HOME/argvus/ferret/models/`.
- Configuração compartilhada do ARGVUS — `~/.config/argvus/config/extensions.json` → `ferret.default_model`, `ferret.model_directory`, `ferret.inference`.

`$XDG_DATA_HOME/argvus/prompt` → `$XDG_DATA_HOME/argvus/ferret`.
