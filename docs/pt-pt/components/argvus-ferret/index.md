# ARGVUS Ferret

O ARGVUS Ferret é uma aplicação de conversação local para modelos GGUF e Ollama. Instale o pacote opcional `argvus-ai` para o disponibilizar no lançador e no menu de IA.

```bash
argvus ferret
argvus ferret --workspace /path/to/project
```


O histórico e os GGUF gerenciados ficam em `$XDG_DATA_HOME/argvus/ferret` ou em `~/.local/share/argvus/ferret` por padrão. A remoção de `argvus-ai` preserva esses dados. Os runtimes iniciam sob demanda. Para aceleração Vulkan no llama.cpp, instale `ggml-vulkan` se o sistema oferecer suporte e selecione o dispositivo detectado.


Na GTX 750 Ti com Qwen2.5 3B Q4_K_M, selecione `Vulkan0`, três camadas de GPU, quatro threads, contexto de 2048 e temperatura de 0,7. O comando equivalente é `/set --device=Vulkan0 -ngl=3 -t=4 -c=2048 --temp=0.7`.

## Instalar os runtimes e obter modelos

O pacote `argvus` depende de `llama-cpp` e Ollama. Para os utilizar no terminal, instale-os explicitamente com `sudo pacman -S llama-cpp ollama`. A aceleração Vulkan é opcional. Instale `ggml-vulkan` para llama.cpp ou `ollama-vulkan` para Ollama, caso sejam compatíveis com a GPU. O pacote opcional `argvus-ai` integra o Ferret no lançador e no menu de IA.

Obtenha um modelo GGUF do Hugging Face através do llama.cpp e execute-o com o CLI local:

```bash
llama-cli -hf bartowski/Qwen2.5-1.5B-Instruct-GGUF:Q4_K_M
```

A opção `-hf` transfere o repositório e a quantização na primeira utilização. Para utilizar o Ollama, transfira e inicie um modelo com:

```bash
ollama run qwen2.5-coder:1.5b
```

O comando transfere o modelo se ainda não estiver instalado. Mantenha o serviço Ollama local disponível para o usar no Ferret. No Ferret, abra `/models` para escolher um modelo ou indique o nome do modelo Ollama. O Ferret inicia llama.cpp para ficheiros GGUF selecionados e liga-se automaticamente ao Ollama local.

Use `/models` e Enter para abrir o seletor. Navegue com as setas, selecione com Enter e feche com Esc. A lista mostra modelos do Ollama já em execução e arquivos GGUF locais, incluindo o cache do Hugging Face.

`Enter` enviar · `Shift+Enter` nova linha · `F2` Avisos · `?` atalhos · `← / /resume` conversas.

Cada arranque inicia uma conversa nova. Use `/sessions` para retomar outra. Confirme com Enter para mudar de diretório ou cancele com Esc.

- Diretório de trabalho — `/cd ../` · `!pwd`
- Eliminar conversa — `/sessions` → `Ctrl+D` → `Ctrl+D`
- Histórico do prompt — `↑` / `↓`
- Limpar / Sair — `Ctrl+C` / `Ctrl+C Ctrl+C`
- `.agents/skills/example/SKILL.md` → `$example`

Escreva `/` para filtrar os comandos e use Tab para completar. Um comando como `!pwd` é executado na shell local. O resultado (até 32 KiB) fica na conversa e é enviado como contexto com a mensagem seguinte. Use Esc para interromper.

O texto do prompt muda de linha automaticamente, até seis linhas visíveis. O rodapé mostra o modo atual (Chat, Plan ou Build) junto dos avisos. Shift+Tab alterna entre os modos, e `/chat`, `/plan` e `/build` escolhem um deles.

`?` → `Ctrl+T` · `F3` · `PgUp` / `PgDn` · `@path/to/file` · `Alt+M` (`/models`)

O seletor de modelos abre no rodapé. Um ponto assinala o modelo atual. A segunda coluna apresenta os metadados GGUF ou os detalhes do Ollama disponíveis.

A saída da shell fica recolhida junto ao comando. Ctrl+T expande a saída. As sugestões de skills usam o AGENTS.md e a pasta de skills do projeto.

A conversa apresenta Markdown formatado e realça a sintaxe dos blocos de código reconhecidos. Os delimitadores dos blocos e as marcas de título continuam visíveis. `Ctrl+O` copia o Markdown original, incluindo os delimitadores e a linguagem do bloco.

Plan permite consultar ficheiros do projeto. F6 implementa a proposta em Build, que pode criar e editar ficheiros. Ctrl+T mostra os resultados.

Eliminar ficheiro / Substituir ficheiro alterado → `F6` Aprovar · `F7` Recusar.

`/sessions` · Detalhes da sessão · ↑/↓ · Enter · Esc · n · Ctrl+D ×2.

`F2` — Avisos. k Manter · Esc Dispensar · Ctrl+O Copiar.

`/permissions` — Permissões

- **Perguntar** — Confirmar acesso à rede e fora do projeto.
- **Automático** — Permitir uma consulta de rede predefinida.
- **Acesso total** — Executar ferramentas de Build sem confirmação.
- **Só de leitura** — Confirmar alterações em ficheiros.

Ao editar ficheiros, o Ferret mostra apenas a operação e o caminho do ficheiro.

## Sessões e configurações

As novas conversas abrem em Chat, que envia apenas as suas mensagens e os valores que definiu, tal como o `llama-cli` e o `ollama run`: sem ferramentas e sem instruções do Ferret. Plan consulta ficheiros e apresenta um plano em Markdown, e Build pode alterar ficheiros. Cada conversa guarda o respetivo modo; as conversas antigas abrem em Chat. `/regen` refaz a última resposta e `/clear` inicia uma nova conversa.

- Sessões (SQLite) — `$XDG_DATA_HOME/argvus/ferret/history.sqlite3` (`~/.local/share/argvus/ferret/history.sqlite3`).
- Modelos geridos — `$XDG_DATA_HOME/argvus/ferret/models/`.
- Configuração partilhada do ARGVUS — `~/.config/argvus/config/extensions.json` → `ferret.default_model`, `ferret.model_directory`, `ferret.inference`, `ferret.models`.

`$XDG_DATA_HOME/argvus/prompt` → `$XDG_DATA_HOME/argvus/ferret`.

## Parâmetros de inferência

`Alt+S`, `/settings` ou `/set` sem argumentos abre o ecrã de parâmetros. Os valores que não definir usam as predefinições do modelo e do runtime, tal como no `llama-cli` e no `ollama run`. O Ferret define apenas o contexto, que por predefinição tem 4096 tokens.

- `/set -c=2048 -t=4 -ngl=4 --temp=0.7` define valores com as flags do llama.cpp ou com nomes longos, como `context=2048`. `/set reset --temp` e `/set reset all` apagam os valores. Com um modelo Ollama, `-c`, `-t` e `-ngl` definem `num_ctx`, `num_thread` e `num_gpu`.
- O ecrã mostra cada valor, a respetiva flag e a origem. `Tab` alterna entre os valores globais e as definições do modelo atual. `Ctrl+S` guarda e `Ctrl+O` copia o comando `llama-server` equivalente ou as opções do Ollama.
- Alterar um valor de arranque reinicia o `llama-server` na mensagem seguinte. `extra_args` passa outras flags do `llama-server`, exceto as que abrem a rede ou substituem o modelo.
- Depois de cada resposta, a linha de estado mostra `[ Prompt: … t/s | Geração: … t/s ]` e o contexto em uso.
- A forma posicional `/set Vulkan0 3 4 2048 0.7 512 0.95 40 1.1 -` ainda funciona, mas está obsoleta. Os parâmetros guardados são convertidos no arranque seguinte e os valores predefinidos deixam de ser enviados.
