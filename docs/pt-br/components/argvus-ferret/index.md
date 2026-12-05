# ARGVUS Ferret

O ARGVUS Ferret é um aplicativo de chat local para modelos GGUF e Ollama. Instale o pacote opcional `argvus-ai` para disponibilizá-lo no launcher e no menu de IA.

```bash
argvus ferret
argvus ferret --workspace /path/to/project
```


O histórico e os GGUF gerenciados ficam em `$XDG_DATA_HOME/argvus/ferret` ou em `~/.local/share/argvus/ferret` por padrão. A remoção de `argvus-ai` preserva esses dados. Os runtimes iniciam sob demanda. Para aceleração Vulkan no llama.cpp, instale `ggml-vulkan` se o sistema oferecer suporte e selecione o dispositivo detectado.


Na GTX 750 Ti com Qwen2.5 3B Q4_K_M, selecione `Vulkan0`, três camadas de GPU, quatro threads, contexto de 2048 e temperatura de 0,7. O comando equivalente é `/set --device=Vulkan0 -ngl=3 -t=4 -c=2048 --temp=0.7`.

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

O prompt quebra o texto automaticamente e cresce até seis linhas visíveis. O rodapé mostra o modo atual (Chat, Plan ou Build) ao lado dos avisos. Shift+Tab alterna entre os modos, e `/chat`, `/plan` e `/build` escolhem um deles.

`?` → `Ctrl+T` · `F3` · `PgUp` / `PgDn` · `@path/to/file` · `Alt+M` (`/models`)

O seletor de modelos abre no rodapé. Um ponto marca o modelo atual. A segunda coluna mostra os metadados disponíveis do GGUF ou os detalhes informados pelo Ollama.

A saída do shell fica recolhida sob o comando. Ctrl+T expande a saída. As sugestões de skills usam o AGENTS.md e a pasta de skills do projeto.

A conversa exibe Markdown formatado e destaca a sintaxe dos blocos de código reconhecidos. As três crases e as marcas de título continuam visíveis. `Ctrl+O` copia o Markdown original, incluindo as três crases e a linguagem do bloco.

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

Novas conversas abrem em Chat, que envia apenas as suas mensagens e os valores que você definiu, como o `llama-cli` e o `ollama run`: sem ferramentas e sem instruções do Ferret. Plan consulta arquivos e apresenta um plano em Markdown, e Build pode alterar arquivos. Cada conversa guarda o próprio modo; conversas antigas abrem em Chat. `/regen` refaz a última resposta e `/clear` inicia uma nova conversa.

- Sessões (SQLite) — `$XDG_DATA_HOME/argvus/ferret/history.sqlite3` (`~/.local/share/argvus/ferret/history.sqlite3`).
- Modelos gerenciados — `$XDG_DATA_HOME/argvus/ferret/models/`.
- Configuração compartilhada do ARGVUS — `~/.config/argvus/config/extensions.json` → `ferret.default_model`, `ferret.model_directory`, `ferret.inference`, `ferret.models`.

`$XDG_DATA_HOME/argvus/prompt` → `$XDG_DATA_HOME/argvus/ferret`.

## Parâmetros de inferência

`Alt+S`, `/settings` ou `/set` sem argumentos abre a tela de parâmetros. Os valores que você não definir usam os padrões do modelo e do runtime, como no `llama-cli` e no `ollama run`. O Ferret define apenas o contexto, que por padrão tem 4096 tokens.

- `/set -c=2048 -t=4 -ngl=4 --temp=0.7` define valores com as flags do llama.cpp ou com nomes longos, como `context=2048`. `/set reset --temp` e `/set reset all` apagam os valores. Com um modelo Ollama, `-c`, `-t` e `-ngl` definem `num_ctx`, `num_thread` e `num_gpu`.
- A tela mostra cada valor, a flag e a origem dele. `Tab` alterna entre os valores globais e os ajustes do modelo atual. `Ctrl+S` salva e `Ctrl+O` copia o comando `llama-server` equivalente ou as opções do Ollama.
- Alterar um valor de inicialização reinicia o `llama-server` na próxima mensagem. `extra_args` repassa outras flags do `llama-server`, exceto as que abrem a rede ou trocam o modelo.
- Depois de cada resposta, a linha de status mostra `[ Prompt: … t/s | Geração: … t/s ]` e o contexto em uso.
- A forma posicional `/set Vulkan0 3 4 2048 0.7 512 0.95 40 1.1 -` ainda funciona, mas está obsoleta. Os parâmetros salvos são convertidos na próxima inicialização, e os valores padrão deixam de ser enviados.
