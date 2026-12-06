# ARGVUS Ferret

Quando disponível no `argvus-ai`, o ARGVUS Ferret aparece primeiro no menu de agentes de IA.

O ARGVUS Ferret é uma aplicação de conversa no terminal para modelos de linguagem locais. Executa modelos GGUF com o llama.cpp e modelos instalados no Ollama. A inferência fica no seu computador: o Ferret comunica com os runtimes apenas através da interface de loopback e recusa modelos de nuvem do Ollama.

```bash
argvus ferret
argvus ferret --workspace /path/to/project
argvus ferret --help
argvus ferret -p "Reveja as alterações por submeter" --agent reviewer --permission read-only
```

`--workspace` abre o Ferret com um diretório de projeto que Plan e Build podem ler e alterar. Quando o Ferret é aberto fora de um terminal, por exemplo a partir do launcher, abre numa janela de terminal.

## Pacotes

| Pacote | Obrigatório | Fornece |
|---|---|---|
| `argvus` | Sim | O comando `argvus ferret`. Depende de `llama-cpp`, `ollama` 0.40 ou mais recente e `bubblewrap`. |
| `argvus-ai` | Sim | Ativa o Ferret e adiciona-o ao launcher e ao menu de IA. Sem ele, `argvus ferret` termina e mostra como o instalar. |
| `llama-cpp` | Sim | O `llama-server`, que executa modelos GGUF, e o `llama-cli`. |
| `ggml` | Sim | A biblioteca de tensores do llama.cpp, com o backend de CPU. É instalada com `llama-cpp`. |
| `ollama` | Sim | O runtime Ollama e o comando `ollama`. |
| `bubblewrap` | Sim | O sandbox dos comandos executados em Build. |

```bash
sudo pacman -S --needed argvus-ai llama-cpp ollama
```

Sem um backend de GPU, os dois runtimes são executados na CPU. Remover o `argvus-ai` preserva as suas conversas e modelos.

## Aceleração por GPU

### llama.cpp com Vulkan

O Vulkan funciona com GPUs AMD, Intel e NVIDIA. Instale o backend Vulkan do llama.cpp, o carregador Vulkan e o controlador da sua GPU.

| Pacote | Finalidade |
|---|---|
| `ggml-vulkan` | Backend Vulkan do llama.cpp. Depende de `ggml` e `vulkan-icd-loader`. |
| `vulkan-icd-loader` | Carregador Vulkan. Encontra os controladores Vulkan instalados. |
| `vulkan-radeon` | Controlador Vulkan para GPUs AMD. |
| `vulkan-intel` | Controlador Vulkan para GPUs Intel. |
| `nvidia-utils` | Controlador Vulkan para GPUs NVIDIA com o controlador proprietário. |
| `vulkan-nouveau` | Controlador Vulkan para GPUs NVIDIA com o controlador aberto Nouveau. |
| `vulkan-tools` | Opcional. Fornece o `vulkaninfo` para verificar o controlador. |

```bash
sudo pacman -S --needed ggml-vulkan vulkan-icd-loader vulkan-radeon   # AMD
sudo pacman -S --needed ggml-vulkan vulkan-icd-loader vulkan-intel    # Intel
sudo pacman -S --needed ggml-vulkan vulkan-icd-loader nvidia-utils    # NVIDIA
```

Verifique se a GPU aparece:

```bash
vulkaninfo --summary
llama-server --list-devices
```

```text
Available devices:
  Vulkan0: NVIDIA GeForce GTX 750 Ti (2294 MiB, 1030 MiB free)
```

No Ferret, `/devices` mostra a mesma lista, as versões do llama.cpp e do Ollama e a memória do sistema. Escolha o dispositivo e quantas camadas do modelo vão para ele:

```text
/set --device=Vulkan0 -ngl=all
```

Se o modelo não couber na memória de vídeo, use menos camadas, como `-ngl=20`. As restantes camadas são executadas na CPU. `--device=none` usa apenas a CPU. Sem um dispositivo definido, o llama.cpp escolhe um; se o `llama-server` não arrancar nesse caso, o Ferret sugere `--device=none` ou um dispositivo específico.

O `ggml` lista outros backends opcionais: `ggml-cuda` (NVIDIA CUDA), `ggml-hip` (AMD ROCm), `ggml-blas` (BLAS na CPU) e `ggml-openvino` (OpenVINO).

### Ollama

O `ollama-vulkan` acrescenta aceleração Vulkan ao Ollama. Depende de `ollama` e `vulkan-icd-loader` e usa os mesmos controladores indicados acima. O Arch Linux também disponibiliza `ollama-cuda` para NVIDIA CUDA e `ollama-rocm` para AMD ROCm.

```bash
sudo pacman -S --needed ollama-vulkan
```

O Ferret usa o serviço Ollama em `127.0.0.1:11434`. Se não estiver em execução, o Ferret inicia `ollama serve` com os modelos de nuvem desativados e um modelo carregado de cada vez, e termina-o ao sair. Para manter o Ollama sempre ativo, ative o serviço com `sudo systemctl enable --now ollama`. O Ollama decide quantas camadas vão para a GPU; `/set -ngl=N` define `num_gpu` para modelos Ollama.

### Exemplo: GTX 750 Ti

Com uma GTX 750 Ti (2 GiB) e o Qwen2.5 3B Q4_K_M, use `Vulkan0`, três camadas na GPU, quatro threads, contexto de 2048 e temperatura de 0,7:

```text
/set --device=Vulkan0 -ngl=3 -t=4 -c=2048 --temp=0.7
```

Os mesmos valores no llama.cpp são `llama-cli -m model.gguf --device Vulkan0 -ngl 3 -t 4 -c 2048 --temp 0.7`. Com os mesmos valores, a velocidade indicada pelo Ferret corresponde à do `llama-cli`.

## Obter modelos

Transfira um modelo GGUF do Hugging Face com o llama.cpp. A opção `-hf` transfere o repositório e a quantização para a cache do llama.cpp na primeira utilização:

```bash
llama-cli -hf bartowski/Qwen2.5-1.5B-Instruct-GGUF:Q4_K_M
```

Transfira um modelo do Ollama:

```bash
ollama pull qwen2.5-coder:1.5b
```

`/model` ou `Alt+M` abre o seletor de modelos. Este lista:

- ficheiros GGUF no diretório de modelos, por predefinição `$XDG_DATA_HOME/argvus/ferret/models/` (altere-o com `/storage`);
- ficheiros GGUF em `~/.cache/huggingface/hub`, `~/.cache/llama.cpp` e `$HF_HUB_CACHE` ou `$HF_HOME/hub`;
- ficheiros GGUF adicionados com `/import`;
- os modelos de um Ollama em execução.

Um modelo GGUF dividido aparece uma vez, pela primeira parte, e só quando todas as partes estão presentes. Um ponto marca o modelo atual. A segunda coluna mostra a descrição do GGUF ou os detalhes do Ollama. Escreva para filtrar; Enter seleciona e Esc fecha. Também pode escrever o caminho absoluto de um GGUF ou o nome de um modelo Ollama. O Ferret usa apenas modelos Ollama locais: nomes terminados em `:cloud` ou `-cloud` são recusados.

## Modos

| Modo | Comportamento |
|---|---|
| Chat | Predefinido. Envia apenas as suas mensagens e os valores que definiu, tal como o `llama-cli` e o `ollama run`: sem ferramentas e sem instruções do Ferret. |
| Plan | Lista, pesquisa e lê ficheiros do projeto e responde com um plano em Markdown. Os comandos `!` ficam bloqueados. |
| Build | Cria e altera ficheiros e executa comandos de acordo com o nível de permissão. |

O rodapé mostra o modo atual. Shift+Tab alterna entre os modos, e `/chat`, `/plan` e `/build` escolhem um deles. Cada conversa guarda o respetivo modo; as conversas antigas abrem em Chat. Depois de um plano, F6 implementa-o em Build e F7 continua o planeamento. Em Plan e Build, quem responde é um agente, descrito em Agentes.

No primeiro turno de Plan ou Build com um modelo numa sessão, o Ferret verifica o tamanho do modelo: o número de parâmetros nos metadados GGUF (`general.parameter_count` ou `general.size_label`), o tamanho de parâmetros reportado pelo Ollama ou um tamanho no nome do modelo, como `3B`. Um modelo com menos de 7 mil milhões de parâmetros mostra um aviso, uma vez por modelo e por sessão, de que pode falhar com as ferramentas de ficheiros de Plan e Build e de que o modo Chat (Shift+Tab ou `/chat`) lhe serve melhor. Plan e Build continuam disponíveis. No modo sem interface, o aviso vai para a saída de erro padrão, como os restantes avisos.

### Ferramentas

O modelo trabalha no projeto através destas ferramentas. O Plan tem as quatro primeiras e `delegate`.

| Ferramenta | O que faz |
|---|---|
| `read` | Lê um ficheiro de texto em linhas numeradas, 400 de cada vez; o modelo pede as linhas seguintes com `offset` e `limit`. |
| `grep` | Procura uma expressão regular no projeto, numa pasta ou num ficheiro e devolve `caminho:linha: texto`, até 200 ocorrências. |
| `glob` | Encontra ficheiros por padrão de caminho, como `src/**/*.rs`. |
| `list` | Mostra uma pasta em árvore, até três níveis. |
| `edit` | Substitui um texto exato num ficheiro. O modelo não precisa de ler o ficheiro antes. O texto tem de aparecer uma vez, a menos que o modelo peça para substituir todas as ocorrências. Um ficheiro alterado desde a leitura pelo modelo é recusado. Um ficheiro vazio é preenchido quando o modelo envia um `old_string` vazio. |
| `write` | Cria um ficheiro e as pastas em falta, ou substitui por inteiro um ficheiro que o modelo leu ou escreveu. Um ficheiro existente e vazio é escrito diretamente. Um ficheiro existente que o modelo não leu é recusado: se tiver até 2 KiB, o conteúdo volta ao modelo e repetir a chamada substitui-o; um ficheiro maior tem de ser lido antes. |
| `delete` | Elimina um ficheiro. |
| `shell` | Executa um comando, como descrito em Permissões. |
| `delegate` | Passa uma tarefa a outro agente, como descrito em Agentes. |

Os ficheiros que o Ferret criou ou alterou com `write` ou `edit` em turnos anteriores da mesma conversa contam como lidos enquanto o conteúdo em disco não mudar, pelo que o modelo pode alterá-los sem os ler de novo. Um `edit` num ficheiro que o modelo não leu não faz o ficheiro inteiro contar como lido.

`grep` e `glob` ignoram os ficheiros listados em `.gitignore` e `.ignore` e os ficheiros binários. Nenhuma ferramenta segue ligações simbólicas nem entra em `.git`; `list`, `grep` e `glob` também saltam `target` e `node_modules`. O modelo recebe no máximo 16 KiB de cada resultado.

### Ferramentas do ARGVUS e MCP

Quando `/usr/bin/argvus` está instalado, o modelo também tem estas ferramentas:

| Ferramenta | O que faz | Plan |
|---|---|---|
| `argvus__theme_list` | Lista os temas instalados do ambiente de trabalho (`argvus theme list`). | Sim |
| `argvus__theme_check` | Verifica um diretório de tema do projeto (`argvus theme check`). | Sim |
| `argvus__diagnostics` | Verifica os ficheiros dos pacotes, os serviços com falha, a sessão e os erros de configuração do Hyprland (`argvus update verify`). | Sim |
| `argvus__theme_apply` | Aplica um tema instalado (`argvus theme apply`). | Não |

As ferramentas de servidores MCP chamam-se `mcp__SERVIDOR__FERRAMENTA`. Os servidores configuram-se apenas nas suas definições do ARGVUS, em `ferret.mcp` no `~/.config/argvus/config/extensions.json`; um projeto não os pode adicionar:

```json
{
  "ferret": {
    "mcp": {
      "files": { "command": "mcp-server-filesystem", "args": ["/home/me/notes"], "env": {}, "enabled": true }
    }
  }
}
```

O Ferret inicia os servidores ativados no primeiro turno Plan ou Build e comunica com eles pela entrada e saída padrão. O nome de um servidor pode ter letras, algarismos e `-`. Quando a configuração muda, os servidores reiniciam; um servidor que não arranca aparece num aviso e fica de fora. As ferramentas que o servidor marca como só de leitura são executadas sem confirmação, também em Plan. As restantes ferramentas MCP e `argvus__theme_apply` atuam fora da sandbox: só estão disponíveis em Build e pedem confirmação, a menos que a permissão seja Acesso total.

No campo `tools` de um agente do projeto, um nome terminado em `__`, como `mcp__files__` ou `argvus__`, permite todas as ferramentas que começam por ele.

### Hooks do projeto

Num projeto com `AGENTS.md`, `.agents/hooks.json` lista comandos executados em torno das chamadas de ferramentas:

```json
{
  "post_edit": ["cargo fmt -- {path}"],
  "pre_shell": ["./scripts/check-command {command}"]
}
```

- Os comandos de `post_edit` são executados depois de `edit`, `write` ou `delete` alterar um ficheiro do projeto; `{path}` é o ficheiro. O modelo lê se cada hook passou e a saída de um hook que falhou.
- Os comandos de `pre_shell` são executados antes de cada chamada de `shell`; `{command}` é o comando. Um hook que falha bloqueia a chamada, e o modelo lê a sua saída.

Os valores são colocados entre aspas para a shell. Os hooks são executados como as chamadas de `shell`: na sandbox, com a mesma permissão e as mesmas aprovações; a sua aprovação mostra `hook`. Um ficheiro inválido é ignorado com um aviso.

## Agentes

Um agente é um conjunto de instruções com ferramentas e limites próprios. Por predefinição, `planner` responde em Plan e `coder` em Build, e F6 implementa sempre um plano com `coder`. O Chat não usa agente.

| Agente | Modo | Ferramentas | Função |
|---|---|---|---|
| `planner` | Plan | todas | Escreve um plano de implementação em passos, com os ficheiros que cada passo altera. |
| `coder` | Build | todas | Implementa alterações e verifica-as com os testes do projeto. |
| `explorer` | Plan | `read`, `grep`, `glob`, `list` | Responde onde e como algo é feito no código, citando `caminho:linha`. |
| `reviewer` | Build, Só de leitura | `read`, `grep`, `glob`, `list`, `shell` | Revê as alterações Git por confirmar em busca de erros, riscos de segurança e violações do `AGENTS.md`. |
| `packager` | Build | todas | Mantém o empacotamento Arch Linux: `PKGBUILD`, `.SRCINFO`, `makepkg` e `namcap`. |
| `committer` | Build, Só de leitura | `read`, `grep`, `glob`, `list`, `shell` | Escreve uma mensagem Conventional Commit para as alterações preparadas, sem fazer commit. |

Só o `planner` responde com um plano para F6 e F7. `reviewer` e `committer` pedem confirmação antes de cada comando Git que não esteja em `shell_allow`, por exemplo `git diff` e `git status`.

- `/agent NOME` faz o agente responder aos turnos seguintes de Plan e Build e escolhe o modo dele. A conversa guarda o agente e o rodapé mostra-o ao lado do modo. `/agent` sem nome volta a `planner` e `coder`.
- `/agents` lista os agentes com origem e descrição, marca o atual e mostra os ficheiros do projeto que não podem ser usados.
- `#NOME tarefa` envia uma mensagem a um agente. O modelo recebe só a tarefa, e o turno usa o modo do agente ou o da conversa (Plan no Chat). `#` no início do prompt sugere os agentes. Quando NOME não é um agente, a mensagem segue tal como foi escrita.

### Agentes do projeto

Num projeto com `AGENTS.md`, o ficheiro `.agents/agents/NOME.md` acrescenta um agente ou substitui o agente integrado com o mesmo nome. O Ferret lê-o só dentro do projeto, sem seguir ligações simbólicas, até 32 KiB.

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

| Campo | Valores |
|---|---|
| `name` | Obrigatório. O nome do ficheiro sem `.md`: letras, algarismos, `-` e `_`, até 64 caracteres. |
| `description` | Obrigatório. Uma linha; o modelo lê-a para escolher a quem delegar. |
| `tools` | Nomes de ferramentas, incluindo `delegate`, como `[a, b]`, em linhas iniciadas por `- ` ou separados por vírgulas. Sem ele, todas as ferramentas do modo. |
| `mode` | `plan` ou `build`. |
| `permission` | `ask`, `auto`, `full` ou `read_only`. |
| `model` | Nome de um modelo Ollama ou caminho absoluto de um GGUF. Sem ele, o modelo da conversa. |
| `max_steps` | 1 a 1024. |
| `temperature` | 0 a 5. |

O texto a seguir ao frontmatter são as instruções do agente e não pode estar vazio. Os outros campos são ignorados. Um agente nunca recebe mais do que a sessão permite: um agente `plan` nunca altera ficheiros, um turno de Plan continua só de leitura e `permission` só pode tornar o nível de `/permissions` mais restrito. Quando um agente usa outro modelo, o Ferret mostra um aviso e carrega esse modelo para o turno dele.

### Delegação

Com `delegate`, um agente passa uma tarefa completa a outro agente. O agente delegado começa sem a conversa: recebe só as próprias instruções e a tarefa. Corre dentro dos limites do turno que o chamou e do próprio ficheiro, e não pode voltar a delegar. Os passos dele aparecem sob a chamada, os três últimos a menos que Ctrl+T os expanda, e as aprovações começam com o nome dele. Quem chamou recebe a resposta final, até 2 KiB, e os ficheiros alterados com `edit`, `write` e `delete`; os ficheiros alterados por comandos não são listados.

## Teclado

| Tecla | Ação |
|---|---|
| Enter | Enviar |
| Shift+Enter, Alt+Enter, Ctrl+J | Nova linha |
| ↑ / ↓ | Prompts que enviou, de qualquer conversa; ↓ depois do mais recente restaura o rascunho |
| Home / Ctrl+A, End / Ctrl+E | Início ou fim da linha |
| Shift+Tab | Chat / Plan / Build |
| Alt+M | Seletor de modelos |
| Alt+S | Parâmetros de inferência |
| ← | Central de threads: filtre por estado com Tab e agrupe por projeto com g. Abrir, criar ou eliminar aguarda a resposta em curso |
| F2 | Avisos: k manter · Esc dispensar · Ctrl+O copiar |
| F3 | Procurar texto |
| Ctrl+T | Expandir a saída de comandos, ferramentas e raciocínio |
| PgUp / PgDn | Percorrer a conversa |
| Ctrl+O | Copiar a última resposta em Markdown |
| y / n / a / s | Na aprovação de uma ferramenta: permitir, recusar com um motivo opcional, permitir sempre esta ferramenta, parar o turno |
| F6 / F7 | Aprovar ou recusar um plano ou uma operação em ficheiros |
| Esc | Interromper a resposta ou o comando |
| Ctrl+C / Ctrl+C Ctrl+C | Limpar o prompt / sair |
| Ctrl+D × 2 | Eliminar a conversa |
| ? | Atalhos de teclado |

O texto do prompt muda de linha automaticamente, até seis linhas. Escreva `/` para filtrar os comandos e use Tab para completar. A conversa apresenta Markdown formatado com realce de sintaxe; os delimitadores dos blocos e as marcas de título continuam visíveis. Ctrl+O copia o Markdown original, com os delimitadores e a linguagem do bloco.

## Comandos

| Comando | Ação |
|---|---|
| `/chat`, `/plan`, `/build` | Escolhe o modo. |
| `/agent [NOME]`, `/agents` | Escolhe ou lista os agentes, como descrito em Agentes. |
| `/new`, `/clear` | Inicia uma nova conversa em Chat. |
| `/sessions`, `/resume` | Abre a central de threads: Tab/Shift+Tab filtrar · g agrupar · ↑/↓ · Enter · Esc · n nova · Ctrl+D ×2 eliminar. |
| `/rename TÍTULO` | Muda o nome da conversa. |
| `/delete confirm` | Elimina a conversa. |
| `/export FICHEIRO` | Guarda a conversa em Markdown no diretório de trabalho. O ficheiro não pode existir. |
| `/retry`, `/regen` | Gera novamente a última resposta. |
| `/edit TEXTO` | Substitui a sua última mensagem e gera novamente. |
| `/system TEXTO` | Define a mensagem de sistema da conversa. |
| `/compact` | Resume os turnos antigos com o modelo atual, como descrito em Velocidade e contexto. |
| `/undo` | Repõe os ficheiros alterados pelo último turno Build e remove o turno, como descrito em Checkpoints. |
| `/bench` | Mede a velocidade do modelo atual, como descrito em Benchmark. |
| `/model`, `/gguf` | Abre o seletor de modelos e o painel de nível de raciocínio; `/gguf` lista apenas ficheiros GGUF. |
| `/default MODELO` | Guarda o modelo predefinido. |
| `/import CAMINHO` | Adiciona um ficheiro GGUF, por caminho absoluto, ao seletor. |
| `/forget CAMINHO` | Remove do seletor um GGUF importado. O ficheiro é mantido. |
| `/inspect CAMINHO` | Mostra os metadados de um ficheiro GGUF. |
| `/storage DIRETÓRIO` | Altera o diretório de modelos (caminho absoluto). |
| `/devices` | Mostra as versões dos runtimes, os dispositivos do llama.cpp e a memória. |
| `/set`, `/settings` | Parâmetros de inferência, descritos abaixo. |
| `/permissions` | Escolhe o nível de permissão do Build. |
| `/cd [DIRETÓRIO]` | Mostra ou altera o diretório de trabalho. |
| `/workspace DIRETÓRIO` | Abre um diretório de projeto numa nova conversa. |
| `/read CAMINHO` | Mostra um ficheiro do projeto, até 32 KiB. |

Outras entradas:

- `!comando` executa um comando na shell, no diretório de trabalho, por exemplo `!pwd`. O resultado, até 32 KiB, fica recolhido sob o comando, é guardado na conversa e enviado com a mensagem seguinte. Esc interrompe. Não está disponível em Plan.
- `@path/to/file` anexa um ficheiro do projeto à mensagem.
- `#explorer tarefa` envia a mensagem a um agente.
- `$example` usa a skill `.agents/skills/example/SKILL.md`. As sugestões vêm do `AGENTS.md` e da pasta de skills do projeto.

Cada abertura inicia uma conversa nova. Ao retomar uma conversa de outro diretório, Enter muda para o diretório dela e Esc cancela.

### Checkpoints

Antes de cada turno Build, o Ferret regista os ficheiros do projeto e, depois do turno, regista-os de novo. `/undo` repõe os ficheiros alterados pelo turno mais recente que ainda tem checkpoint e remove esse turno e as mensagens seguintes da conversa. Repetir `/undo` recua mais um turno. Um ficheiro alterado depois do turno, por exemplo no seu editor, é mantido e listado. O Ferret guarda os 20 últimos checkpoints de cada conversa.

Num repositório Git, os checkpoints são commits em `refs/ferret/` feitos com um índice separado: o seu índice, os seus branches e o seu stash não mudam. Noutros diretórios, o Ferret copia até 2000 ficheiros e 64 MiB para `$XDG_STATE_HOME/argvus/ferret/checkpoints/`, saltando `.git`, `target` e `node_modules`. Ficheiros alterados por comandos fora do projeto não são repostos.

### Benchmark

`/bench` envia o mesmo prompt ao modelo atual, gera 128 tokens com temperatura 0 e seed 1 e mostra a velocidade do prompt e da geração. Cada execução é guardada com os parâmetros de arranque do modelo, e o resultado mostra as cinco últimas execuções do mesmo modelo com a variação de velocidade, para comparar valores de `/set`.

## Modo headless

`-p TAREFA` executa um turno sem a interface, para scripts e Makefiles:

```bash
argvus ferret -p "Reveja as alterações por submeter" --agent reviewer --permission read-only
git diff | argvus ferret -p - --mode plan
```

| Opção | Valores |
|---|---|
| `-p`, `--prompt` | A tarefa. `-` lê-a da entrada padrão. |
| `--agent` | O nome de um agente. |
| `--mode` | `chat`, `plan` ou `build`. Predefinição: `build`. |
| `--permission` | `ask`, `auto`, `full` ou `read-only`. Predefinição: `ask`. |
| `--model` | Um modelo do Ollama ou um caminho absoluto de GGUF. Predefinição: o modelo predefinido guardado. |
| `--workspace` | O diretório do projeto. Predefinição: o diretório atual. |

A resposta vai para a saída padrão; as chamadas de ferramentas, os passos de agentes delegados e os avisos vão para a saída de erro. Ninguém pode aprovar uma chamada, por isso as chamadas que pediriam confirmação são recusadas e o modelo é informado do motivo; escolha em `--permission` o que a tarefa precisa. A conversa não é guardada. O código de saída é 0 quando o turno termina com uma resposta, 1 quando para ou falha e 2 para opções inválidas ou falta de modelo.

## Parâmetros de inferência

Os valores que não definir usam as predefinições do modelo e do runtime, tal como no `llama-cli` e no `ollama run`, e não são enviados. O Ferret define apenas o contexto: 4096 tokens no Chat e 8192 em Plan e Build, a menos que escolha outro valor.

### O comando /set

```text
/set --temp=0.7 -c=4096            define valores com as flags do llama.cpp
/set temperature=0.7 context=4096  ou com os nomes dos parâmetros
/set reset --temp                  apaga um valor
/set reset all                     apaga todos os valores globais
/set                               abre o ecrã de parâmetros
```

Cada valor precisa de `=`, e uma linha pode definir vários valores. `/set` altera os valores globais e depois mostra o comando equivalente. Com um modelo Ollama, `-c`, `-t`, `-ngl` e `-b` definem `num_ctx`, `num_thread`, `num_gpu` e `num_batch`. `extra_args` recebe o resto da linha, por exemplo `/set extra_args=--no-warmup --mlock`.

A forma posicional `/set Vulkan0 3 4 2048 0.7 512 0.95 40 1.1 -` ainda funciona, mas está obsoleta.

### Ecrã de parâmetros

`Alt+S`, `/settings` ou `/set` sem argumentos abre o ecrã de parâmetros. Cada linha mostra o valor, a respetiva flag e a origem: predefinição do modelo, predefinição do Ferret, global ou este modelo. As linhas que o runtime atual não usa ficam esbatidas. A parte inferior do ecrã mostra o comando equivalente.

| Tecla | Ação |
|---|---|
| ↑ / ↓, PgUp / PgDn, Home / End | Mover |
| Enter | Editar o valor; Enter aplica, Esc cancela e um valor vazio apaga-o |
| ← / → | Escolher entre os valores permitidos ou os dispositivos detetados |
| Del, Backspace | Apagar o valor |
| Tab | Alternar entre os valores globais e os do modelo atual |
| Ctrl+S | Guardar |
| Ctrl+O | Copiar o comando `llama-server` equivalente ou as opções do Ollama |
| Esc | Fechar; com alterações por guardar, Enter descarta-as e qualquer outra tecla continua a edição |

Os valores de um modelo substituem os globais apenas para esse modelo. Os modelos GGUF são identificados pelo caminho e os modelos Ollama pelo nome.

### Parâmetros de arranque (llama.cpp)

São opções do `llama-server`. Uma alteração reinicia o `llama-server` na mensagem seguinte.

| Parâmetro | Flags | Valores | Significado |
|---|---|---|---|
| `device` | `--device`, `-dev` | `none` ou nomes separados por vírgulas, como `Vulkan0` | Dispositivos usados na inferência. `none` usa apenas a CPU. |
| `gpu_layers` | `-ngl`, `--gpu-layers`, `--n-gpu-layers` | número, `auto`, `all` | Camadas do modelo colocadas na GPU. |
| `threads` | `-t`, `--threads` | 1 ou mais | Threads de CPU usadas para gerar. |
| `threads_batch` | `-tb`, `--threads-batch` | 1 ou mais | Threads de CPU usadas para ler o prompt. |
| `context` | `-c`, `--ctx-size` | 256 a 4194304 | Tamanho do contexto em tokens. Predefinição: 4096 no Chat, 8192 em Plan e Build. |
| `batch` | `-b`, `--batch-size` | 1 ou mais | Tamanho lógico do lote ao ler o prompt. |
| `ubatch` | `-ub`, `--ubatch-size` | 1 ou mais | Tamanho físico do lote. |
| `flash_attn` | `-fa`, `--flash-attn` | `on`, `off`, `auto` | Flash attention. |
| `cache_type_k` | `-ctk`, `--cache-type-k` | `f32`, `f16`, `bf16`, `f8_e4m3`, `q8_0`, `q4_0`, `q4_1`, `iq4_nl`, `q5_0`, `q5_1` | Tipo de dados da cache K. Os tipos quantizados usam menos memória. |
| `cache_type_v` | `-ctv`, `--cache-type-v` | os mesmos de `cache_type_k` | Tipo de dados da cache V. |
| `load_mode` | `-lm`, `--load-mode` | `auto`, `none`, `mmap`, `mlock`, `mmap+mlock`, `dio` | Como o ficheiro do modelo é carregado na memória. |
| `extra_args` | — | argumentos do `llama-server` | Outras opções do `llama-server`. |

### Parâmetros de amostragem (llama.cpp e Ollama)

Estes valores seguem com cada pedido e aplicam-se a partir da mensagem seguinte, sem reinício.

| Parâmetro | Flags | Valores | Significado |
|---|---|---|---|
| `temperature` | `--temp`, `--temperature` | 0 a 5 | Aleatoriedade da resposta. Valores menores são mais previsíveis. |
| `top_k` | `--top-k` | 0 a 100000 | Escolhe apenas entre os k tokens mais prováveis. 0 desativa. |
| `top_p` | `--top-p` | 0 a 1 | Escolhe entre os tokens mais prováveis até essa probabilidade total. |
| `min_p` | `--min-p` | 0 a 1 | Descarta tokens menos prováveis do que essa fração do token mais provável. |
| `typical_p` | `--typical`, `--typical-p` | 0 a 1 | Amostragem localmente típica. 1 desativa. |
| `repeat_penalty` | `--repeat-penalty` | 0 a 5 | Penalização de tokens repetidos. 1 desativa. |
| `repeat_last_n` | `--repeat-last-n` | -1 ou mais | Tokens recentes verificados quanto a repetição. -1 usa o contexto inteiro. |
| `presence_penalty` | `--presence-penalty` | -2 a 2 | Penalização de tokens que já apareceram. |
| `frequency_penalty` | `--frequency-penalty` | -2 a 2 | Penalização que cresce com a frequência de um token. |
| `seed` | `-s`, `--seed` | 0 a 4294967295 | Semente aleatória. A mesma semente e os mesmos valores repetem a resposta. |
| `max_tokens` | `-n`, `--n-predict`, `--predict` | 1 ou mais, menor do que o contexto | Tamanho máximo da resposta. Enviado ao Ollama como `num_predict`. |

### Parâmetros do Ollama

| Parâmetro | Flags | Valores | Significado |
|---|---|---|---|
| `num_ctx` | `-c` com um modelo Ollama | 256 a 4194304 | Tamanho do contexto. Predefinição: 4096 no Chat, 8192 em Plan e Build. |
| `num_gpu` | `-ngl` com um modelo Ollama | -1 ou mais | Camadas colocadas na GPU. |
| `num_thread` | `-t` com um modelo Ollama | 1 ou mais | Threads de CPU. |
| `num_batch` | `-b` com um modelo Ollama | 1 ou mais | Tamanho do lote ao ler o prompt. |
| `keep_alive` | — | duração como `5m`, `1h`, `0` ou `-1` | Durante quanto tempo o Ollama mantém o modelo carregado. `-1` mantém-no carregado. |

### Parâmetros do agente (Plan e Build)

| Parâmetro | Flags | Valores | Significado |
|---|---|---|---|
| `max_steps` | — | 1 a 1024 | Passos do modelo que um turno de Plan ou Build pode dar. Predefinição: 16. |

Um turno também para quando o modelo pede a mesma chamada de ferramenta, com os mesmos argumentos, pela terceira vez.

### Parâmetros da shell (Build)

Estes valores são globais: um modelo não os pode substituir.

| Parâmetro | Flags | Valores | Significado |
|---|---|---|---|
| `shell_allow` | — | comandos separados por vírgulas, como `cargo check, cargo test, git status, git diff` | Comandos executados no sandbox sem confirmação: em Automático mesmo com rede, em Só de leitura mesmo que os comandos normalmente perguntem. Um comando corresponde quando as primeiras palavras são uma entrada e não contém `;`, `&`, `\|`, `>`, `<`, acento grave nem `$(`. Vazio por predefinição. |
| `ro_binds` | — | diretórios separados por vírgulas, como `~/.cargo/bin, ~/.rustup` | Diretórios montados só de leitura no sandbox, no mesmo caminho. `~/` é o seu diretório pessoal. Os diretórios `bin` entre eles vêm primeiro no `PATH`. |

No `/set`, uma lista recebe as palavras seguintes até ao parâmetro seguinte, por exemplo `/set shell_allow=cargo check, cargo test`.

### Argumentos controlados pelo Ferret

O Ferret inicia sempre o `llama-server` com o modelo, `--host 127.0.0.1`, uma porta livre, uma chave de API aleatória, `--offline`, `--no-webui`, `--jinja`, `--parallel 1` e `--no-context-shift`. `extra_args` recusa opções que abrem o servidor à rede, ativam a interface web, as ferramentas ou o agente, ou carregam outro modelo, como `--host`, `--port`, `--api-key`, `-m` e `-hf`. Uma opção com parâmetro próprio, como `-c`, é recusada com o nome desse parâmetro.

### Raciocínio

| Parâmetro | Flags | Valores | Significado |
|---|---|---|---|
| `effort` | — | `off`, `on`, `low`, `medium`, `high` | Nível de raciocínio para Ollama e llama.cpp. Defina no grupo Raciocínio das definições ou com `/set effort=high`; `reasoning` e `think` são aliases. |

Alguns modelos, como `qwen3`, raciocinam antes de responder e transmitem primeiro esse raciocínio. O Ferret mostra-o em direto num bloco esbatido "A pensar…" com as últimas seis linhas. Quando a resposta começa, o bloco reduz-se a uma linha, "Raciocínio · N linhas · Ctrl+T", e Ctrl+T expande-o. O Ferret não guarda o raciocínio nem o envia de volta ao modelo. O Plan e o Build mostram-no em cada passo; o raciocínio dos agentes delegados fica oculto. Para respostas mais rápidas de um modelo do Ollama, desative o raciocínio com `/set effort=off` ou nas definições (Alt+S). No modo headless, o Ferret escreve o aviso "A pensar…" no erro padrão quando o modelo começa a raciocinar; o raciocínio em si não é impresso.

Ao escolher um modelo que aceita nível de raciocínio, abre-se o painel «Selecione o nível de raciocínio de <model>». Enter guarda o nível como predefinido desse modelo para todas as conversas e descarta uma escolha feita só para a conversa atual. `s` usa o nível apenas na conversa atual; fica guardado com ela e mantém-se ao retomá-la. Esc volta à lista de modelos. «(predefinido)» marca o predefinido do próprio modelo e «(atual)» o nível em uso. Os modelos sem controlo de raciocínio são selecionados diretamente. Os níveis dependem do modelo: o gpt-oss aceita baixo, médio (predefinido) e alto; os modelos de raciocínio como o qwen3 aceitam desligado e ligado (predefinido ligado); os restantes não recebem nenhuma definição. Um nível não aceite é ajustado: ligado passa a predefinido do modelo, desligado no gpt-oss passa a baixo (o gpt-oss não consegue desligar o raciocínio), e qualquer nível num modelo desligado/ligado passa a ligado. O nível aplicado é a escolha da conversa, depois a definição do modelo e depois a definição global.

### Velocidade e contexto

Depois de cada resposta, a linha de estado mostra `[ Prompt: … t/s | Geração: … t/s ]`, tal como o `llama-cli`, e o contexto em uso. Quando a conversa deixa de caber no contexto, o Ferret deixa os turnos mais antigos fora do pedido e mostra um aviso. Estes continuam na conversa guardada. O Ferret reserva `max_tokens`, ou um quarto do contexto, para a resposta.

Em Plan e Build, o Ferret substitui primeiro os resultados de ferramentas mais antigos por uma nota curta que diz ao modelo como os ler de novo, mantendo inteiro o resultado mais recente; só depois deixa turnos de fora. Quando não define o contexto, Plan e Build usam 8192 tokens. Um valor abaixo de 8192 definido por si mostra um aviso em Plan e Build: Alt+S abre os parâmetros para o aumentar.

`/compact` pede ao modelo atual um resumo de todos os turnos, exceto os dois últimos. Os pedidos seguintes enviam o resumo em vez desses turnos, e um novo `/compact` amplia-o. A conversa guardada mantém todas as mensagens; editar ou regenerar uma mensagem resumida remove o resumo.

## Permissões

`/permissions` escolhe o que o Build pode fazer:

- **Perguntar**: confirma o acesso à rede e fora do projeto. Os comandos são executados num sandbox Bubblewrap sem rede.
- **Automático**: como Perguntar, e executa também os comandos de `shell_allow` com rede sem confirmação.
- **Acesso total**: executa as ferramentas do Build sem confirmação, diretamente na sua conta, exceto para ficheiros fora do diretório de trabalho.
- **Só de leitura**: confirma alterações em ficheiros e comandos. Os comandos veem o projeto só de leitura; os de `shell_allow` são executados sem confirmação.

Eliminar um ficheiro, substituir um ficheiro alterado e qualquer ficheiro fora do diretório de trabalho pedem sempre confirmação. Na aprovação, y ou F6 permite; n recusa e deixa escrever um motivo que o modelo lê (Enter envia, F7 recusa sem motivo); a permite a mesma ferramenta pelo mesmo motivo até iniciar ou abrir outra conversa ou mudar o diretório de trabalho; s para o turno. No sandbox, o diretório pessoal está vazio exceto pelos diretórios de `ro_binds`, o Cargo usa um `CARGO_HOME` temporário, e `/etc/ssl` e `/etc/ld.so.cache` ficam disponíveis. A aprovação de uma edição ou da substituição de um ficheiro mostra a alteração como diff, até 40 linhas. Na conversa, as alterações a ficheiros mostram apenas a operação e o caminho do ficheiro; Ctrl+T mostra os resultados das ferramentas. Mudar o diretório de trabalho repõe a permissão Perguntar.

## Ficheiros e configuração

- Conversas, histórico de prompts (os 1000 mais recentes) e resultados de `/bench` (SQLite): `$XDG_DATA_HOME/argvus/ferret/history.sqlite3` (`~/.local/share/argvus/ferret/history.sqlite3`).
- Checkpoints fora do Git: `$XDG_STATE_HOME/argvus/ferret/checkpoints/` (`~/.local/state/argvus/ferret/checkpoints/`).
- Hooks do projeto: `.agents/hooks.json` num projeto com `AGENTS.md`.
- Modelos geridos: `$XDG_DATA_HOME/argvus/ferret/models/`.
- Configuração do ARGVUS: `~/.config/argvus/config/extensions.json`, em `ferret`:
  - `default_model`: o modelo selecionado ao abrir;
  - `model_directory`: o diretório de modelos;
  - `inference`: os parâmetros de inferência globais;
  - `models`: os valores de cada modelo;
  - `shell`: `allow` e `ro_binds`, os parâmetros da shell;
  - `mcp`: os servidores MCP, cada um com `command`, `args`, `env` e `enabled`.

Os parâmetros guardados por versões antigas são convertidos no arranque seguinte. Os valores iguais às antigas predefinições são removidos, e passam a valer as predefinições do modelo. Os dados em `$XDG_DATA_HOME/argvus/prompt` são movidos para `$XDG_DATA_HOME/argvus/ferret`.

## Resolução de problemas

- **“O ARGVUS Ferret requer o pacote opcional argvus-ai”**: instale-o com `sudo pacman -S argvus-ai`.
- **Nenhuma GPU em `llama-server --list-devices`**: instale `ggml-vulkan` e o controlador Vulkan da sua GPU e verifique com `vulkaninfo --summary`.
- **O `llama-server` não arranca ou fica sem memória**: reduza `-ngl`, o contexto (`-c`) ou use `-ctk=q8_0 -ctv=q8_0`. `--device=none` executa na CPU.
- **Um modelo Ollama não aparece no seletor**: transfira-o com `ollama pull` e confirme que o Ollama é 0.40 ou mais recente com `ollama --version`.
- **“O último turno e a mensagem de sistema excedem o contexto do modelo”**: aumente o contexto com `-c` ou encurte a mensagem.
