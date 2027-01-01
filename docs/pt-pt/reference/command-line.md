---
title: Linha de comando
description: O comando argvus, seus subcomandos, as flags mantidas para atalhos e onde cada um roda.
---

`/usr/bin/argvus` é o ponto de entrada público do ARGVUS. É um único programa Rust, compilado a partir do crate `argvus-cli`. Cada subcomando roda dentro desse programa, roda um executável auxiliar do diretório de comandos, ou roda um script empacotado.

Execute `argvus --help` para ver a lista da sua versão instalada. Os subcomandos são escritos sem o `--` inicial. As formas com `--` existem só onde um atalho do Hyprland ou uma entrada de aplicação ainda as usa.

## Onde cada comando roda

- **Em processo:** o comando é uma biblioteca do workspace e roda dentro do `argvus`. Não existe executável separado. São `config`, `theme`, `i18n`, `keys`, `gpg`, `projects`, `ssh`, `terminal`, `system-monitor`, `network`, `bluetooth`, `focus status`, `widget-telemetry`, `tui-terminal`, `sensors` e `setup`.
- **Auxiliar:** um executável separado em `/usr/lib/argvus/commands/`, instalado pelo pacote `argvus`. São `control-center` (aplicação de terminal), `argvus-du` (iniciado com `argvus du`) e as aplicações GTK 4 `taskbar-calendar`, `removable-devices`, `focus` e `clock`.
- **Executável privado:** um executável que outro pacote instala em `/usr/lib/argvus/commands/`. O `argvus` apenas o inicia. Incluem `session`, `start`, `tty`, `sessionctl`, `launcher`, `snippets`, `git`, `app-profiles-yazi-keymap`, `notifications`, `displayctl`, `firewall`, `accounts`, `taskbar-actions` e os pontos de entrada `greeter-*`.
- **Script:** um script de shell empacotado, executado com `/bin/sh`. São os comandos de script do Hyprland listados abaixo.

`ARGVUS_COMMANDS_DIR` troca o diretório de comandos, para testes e verificações com `DESTDIR`. Um executável privado que não for encontrado ali é procurado no `PATH`.

## Uma janela por aplicação

A maioria das aplicações ARGVUS mantém uma única janela. Iniciar novamente não abre uma segunda janela. Se a janela já estiver aberta, o Hyprland foca-a (mudando para o respetivo workspace, se estiver noutro) e o novo comando termina sem abrir nada. Isto aplica-se a:

- os seletores de terminal iniciados por `argvus launcher`, `clipboard`, `snippets`, `calculator`, `wallpapers`, `ai-agents` e `weather --tui`;
- os overlays GTK `argvus clipboard --gui` e `argvus weather --gui`. São overlays layer-shell sem workspace próprio, pelo que uma segunda chamada não faz nada: não abre uma cópia nem fecha a primeira. `argvus weather-location` tem bloqueio próprio;
- `argvus control-center` e `argvus game-snake`;
- os pacotes independentes `argvus-connect`, `argvus-todo`, `argvus-backup` e `argvus-wellness`, que aplicam a mesma regra nos respetivos repositórios.

Fora do Hyprland não é possível encontrar nenhuma janela, pelo que decide o ficheiro de bloqueio `argvus-<name>.lock` em `$XDG_RUNTIME_DIR` (ou `/tmp` quando a variável não está definida).

Exceções: `argvus ferret` pode abrir várias janelas. `argvus viewer` abre uma nova janela a cada arranque. `argvus files` também abre uma nova janela a cada arranque. `argvus terminal`, `argvus spf` e `argvus yazi` não estão limitados a uma janela.

## Subcomandos

| Comando | Roda | Observações |
| --- | --- | --- |
| `argvus config ...` | Em processo | Modelo de configuração e ferramentas. Também usado por `theme-switch` e `effects-toggle`. |
| `argvus theme ...` | Em processo | `apply ID` é a troca de tema (o mesmo que `theme-switch`). Builds de tema: `list` lista os temas instalados, `check DIRETÓRIO` confere um tema contra os templates instalados, `render ID [--variant sticky\|spaced] [--accent #RRGGBB] [--output DIRETÓRIO]`. Veja [Aparência e temas](/pt/docs/developer-guide/subsystems/appearance-and-themes/). |
| `argvus i18n ...` | Em processo | Traduções: `get DOMAIN KEY [nome=valor...]`, `locale`, `list`, `validate [LOCALE]`. |
| `argvus keys ...` | Em processo | Gestor de chaves SSH. `gpg` é um atalho para os subcomandos GPG. |
| `argvus gpg ...` | Em processo | Chaves GPG: `list`, `status`, `generate`, `export-public`, `export-private`, `import`, `import-private`, `delete`, `edit`, `keyserver`. |
| `argvus projects ...` | Em processo | Seletor de projetos, na interface escolhida para ARGVUS Projects (`--gui` ou `--tui` para uma execução). |
| `argvus ssh ...` | Em processo | Seletor de anfitriões SSH, na interface escolhida para ARGVUS SSH: `[--gui\|--tui]`, `open HOST`, `list`. Exceto `list`, requer o serviço SSH (`sshd.service` ou `sshd.socket`) em execução. |
| `argvus terminal ...` | Em processo | O perfil de terminal do ARGVUS. |
| `argvus system-monitor ...` | Em processo | O monitor btop; `--gpu` seleciona apenas as caixas de GPU, e `--panel [--cpu|--mem|--gpu]` o embute na moldura TUI ARGVUS. |
| `argvus du` | Auxiliar (aplicação de terminal) | Abre o ARGVUS Disk Usage Analyzer em uma janela Kitty dedicada e executa o ncdu. |
| `argvus network ...` | Em processo | Estado e controles do NetworkManager (`networkctl` continua como alias). |
| `argvus bluetooth ...` | Em processo | Estado e controles do Bluetooth (`bluetoothctl` continua como alias). |
| `argvus widget-telemetry block ...` | Em processo | O bloco de telemetria da Taskbar. É o caminho quente da barra. |
| `argvus widget-telemetry toggle ...` | Em processo | Liga e desliga os blocos de telemetria, e a ordem deles. |
| `argvus game-snake` | Executável privado | O jogo Snake no terminal, do projeto independente `argvus-game-snake`, um pacote opcional. Fora de um terminal, abre um. |
| `argvus connect` | Executável privado | O ARGVUS Connect, Google Drive como pasta de leitura e escrita, do pacote independente `argvus-connect`, um pacote opcional. Quando não está instalado, o comando termina e mostra como instalá-lo (`sudo pacman -S argvus-connect`). Formas: `argvus connect [--gui\|--tui\|status\|login\|logout\|mount\|unmount\|sync]`. |
| `argvus todo` | Executável privado | O ARGVUS TODO, gestor de tarefas local (projetos, secções e tarefas) com janela GTK e TUI, do pacote independente `argvus-todo`, um pacote opcional. Quando não está instalado, o comando termina e mostra como instalá-lo (`sudo pacman -S argvus-todo`). Formas: `argvus todo [--gui\|--tui\|quick-add\|backup\|backups\|verify\|restore\|export-json\|import-json]`. Todos os argumentos são transmitidos sem alteração. |
| `argvus backup` | Executável privado | O ARGVUS Backup, ferramenta de cópias de segurança baseada em restic com janela GTK e TUI, do pacote independente `argvus-backup`, um pacote opcional. Quando não está instalado, o comando termina e mostra como instalá-lo (`sudo pacman -S argvus-backup`). Formas: `argvus backup [--gui\|--tui\|quick\|presets\|run\|snapshots\|restore\|status]`. Todos os argumentos são transmitidos sem alteração. |
| `argvus wellness` | Executável privado | O ARGVUS Wellness, lembretes de pausas para os olhos, de água e de movimento, com janela GTK e TUI, do pacote independente `argvus-wellness`, um pacote opcional. Quando não está instalado, o comando termina e mostra como instalá-lo (`sudo pacman -S argvus-wellness`). Formas: `argvus wellness [--gui\|--tui\|status\|hydration\|break\|done\|snooze\|skip\|pause\|resume\|stats]`. Todos os argumentos são transmitidos sem alteração. |
| `argvus viewer` | Executável privado | ARGVUS Viewer, visualizador de imagens e PDF com janela GTK, do pacote independente `argvus-viewer`, que o `argvus` instala como dependência. Quando não está instalado, o comando termina e mostra como o instalar (`sudo pacman -S argvus-viewer`). Formas: `argvus viewer [--fullscreen] [--slideshow] [--page NUMBER] [PATH...]`. Todos os argumentos são transmitidos sem alteração. |
| `argvus files` | Executável privado | ARGVUS Files, gestor de ficheiros com janela GTK 4, do pacote independente `argvus-files`, que o `argvus` instala como dependência. Quando não está instalado, o comando para e mostra como o instalar (`sudo pacman -S argvus-files`). Formas: `argvus files [--select] [--split] [PATH...]`. Todos os argumentos são transmitidos sem alterações. |
| `argvus wallpapers [--gui\|--tui]` | Despachante → janela GTK ou galeria do terminal | ARGVUS Wallpapers, a galeria de fundos de ecrã. Sem opção, abre a interface escolhida para o ARGVUS Wallpapers em Interfaces das aplicações (por predefinição, a galeria do terminal); `--tui` abre a galeria do terminal e `--gui` a janela GTK, apenas nesta execução. |
| `argvus firewall` | Executável privado | ARGVUS Firewall, a firewall deste computador, com janela GTK e TUI, do pacote `argvus-firewall`. Sem comando, abre a interface escolhida para o ARGVUS Firewall. Formas: `argvus firewall [--gui\|--tui]`, `on [--yes]`, `off`, `status [--json]`, `rules`, `apply FILE [--yes]`, `export`. |
| `argvus control-center [página]` | Auxiliar (aplicação de terminal) | Abre o Centro de Controle, ou foca a janela que já está aberta. |
| `argvus welcome [--if-needed]` | Dispatcher → Central de Controle | Abre a página integrada de Boas-vindas na Central de Controle. `--if-needed` abre uma vez, salvo quando o progresso do utilizador registra abertura anterior, conclusão ou dispensa. |
| `argvus taskbar-calendar [args]` | Auxiliar GTK 4 | O padrão é `toggle`. |
| `argvus removable-devices [args]` | Auxiliar GTK 4 | O padrão é `menu`. |
| `argvus focus [--toggle] [--start\|--pause] [--x X --y Y] [--bar-bottom PX --bar-right PX]` | Aplicação GTK 4 | Popup do ARGVUS Focus. Uma instância por sessão. |
| `argvus focus status --taskbar [--follow]` | Em processo | Emite o indicador da taskbar em JSON Taskbar; `--follow` transmite mudanças sem carregar GTK. |
| `argvus capture ...` | Executáveis privados | Capturas do ecrã, gravação do ecrã, leitura de texto e histórico de capturas. Veja [ARGVUS Capture](#argvus-capture). |
| `argvus clock [--toggle] [--background] [--page PÁGINA] [--x X --y Y] [--bar-bottom PX --bar-right PX]` | Aplicação GTK 4 | Popup do ARGVUS Clock. Uma instância por sessão; `--background` mantém alarmes ativos sem popup. |
| `argvus loading-theme ...` | `splash` empacotado em `/usr/lib/argvus/loading-theme/splash` | O overlay dos reloads diretos da sessão; a troca de tema não o usa. |
| `argvus session`, `start`, `tty`, `sessionctl` | Executáveis privados | Pontos de entrada da sessão e o controlador da sessão. |
| `argvus greeter`, `greeter-session`, `greeter-tui`, `greeter-setup` | Executáveis privados | Pontos de entrada do greeter. |
| `argvus accounts` | Executáveis privados | Ferramentas de contas. |
| `argvus launcher`, `snippets`, `git` | Executáveis privados | Ferramentas de lançador e seletor. |
| `argvus tui-terminal` | Em processo | Wrapper de terminal para aplicações TUI. |
| `argvus sensors` | Em processo | Painel ao vivo de temperaturas usando `sensors -j`. |
| `argvus virtualization [environment]` | Em processo | Mostra o hipervisor desta máquina, ou `none` em hardware físico. `environment` mostra as variáveis de sessão para máquinas virtuais (`ARGVUS_VIRTUALIZATION`, `ARGVUS_VM_RENDERER`, `AQ_NO_MODIFIERS` e, com renderização por software, `LIBGL_ALWAYS_SOFTWARE` e `ARGVUS_LOW_POWER`). Veja [Máquinas virtuais](/pt/docs/user-guide/virtual-machines/). |
| `app-profiles-yazi-keymap` | Executável privado | Auxiliar de keymap. |
| `argvus notifications`, `displayctl`, `taskbar-actions` | Executáveis privados | Notificações, controles de display e ações da barra. |
| `argvus setup [opções]` | Em processo | Copia os padrões empacotados para a configuração do utilizador. Veja abaixo. |

O indicador de notificações acompanha o modo Não incomodar do Dunst com `argvus notifications taskbar --follow`. Quando a monitorização por eventos está indisponível, a barra de tarefas usa o comando de estado existente de dois em dois segundos.

O indicador de gravação recebe o estado de `argvus capture video status --taskbar --follow`, uma linha JSON por cada alteração. Quando a monitorização por eventos está indisponível, a barra de tarefas executa `argvus capture video status` a cada segundo.

Os argumentos são repassados sem alteração, inclusive espaços e valores vazios. Entrada padrão, saída, erro, sinais e código de saída pertencem ao comando que roda. Um nome desconhecido falha com uma dica para executar `argvus --help`. Um comando que roda em processo recusa um argumento que não seja UTF-8 válido (código de saída 2) em vez de repassar um valor alterado; comandos que rodam um programa separado recebem os bytes sem alteração.

## Flags e aliases

Esses nomes existem para que atalhos do Hyprland, entradas de aplicações e scripts antigos continuem funcionando. Prefira a forma de subcomando em código novo.

| Flag ou alias | Equivalente |
| --- | --- |
| `--control-center`, `--about`, `--default-apps` | `control-center` (com as páginas `about` e `apps`) |
| página `--displays`, `--monitors` | `control-center displays` |
| `--network-interfaces` | `control-center network interfaces` |
| `--printers` (`argvus printers`) | `control-center printers` |
| `--system-monitor`, `--terminal`, `--game-snake` | `system-monitor`, `terminal`, `game-snake` |
| `--calendar`, `--removable-devices`, `--storage` | `taskbar-calendar`, `removable-devices` |
| `--focus`, `--clock` | `focus`, `clock` |
| `--spf`, `--superfile` | o gestor de ficheiros (`spf`) |
| `--yazi`, `--yazy` | o navegador de ficheiros (`yazi`) |
| `--setup` | `setup` |
| `--start-desktop` | inicia `tty` (nenhum argumento é repassado) |
| `--version`, `-V`, `version` | imprime `ARGVUS <versão>` |
| `help`, `--help`, `-h` | imprime o uso |
| `networkctl`, `bluetoothctl` | `network`, `bluetooth` |
| `widget-telemetry-toggle`, `widget-telemetry-block` | `widget-telemetry toggle`, `widget-telemetry block` |
| `theme-switch` | `config theme-apply` |
| `effects-toggle` | `config effects` |

O Centro de Controle aceita flags de página antigas como primeiro argumento e as converte em nomes de página. Exemplos: `--apps` vira `apps`, `--keyboard-layout` vira `locale` e `--hostname` vira `system`.

## Comandos de script do Hyprland

Estes executam scripts empacotados e são usados pela configuração do Hyprland:

`scratchpad`, `spaces-switch`, `toggle-sidebar`, `brightness-switch`, `toggle-mode`, `keep-awake [status|status-json|on|off|toggle]`, `hypr-power-menu`.

`argvus hypr-screenshot` é o nome anterior do `argvus capture`, e as suas opções são traduzidas para `argvus capture`. Uma cópia do utilizador de `hypr-screenshot.sh` substitui apenas esta rota. Veja [ARGVUS Capture](#argvus-capture).

Um script na configuração do utilizador substitui o empacotado. Ordem de pesquisa: a cópia da configuração do utilizador, depois a cópia de dados do ARGVUS, depois a cópia de estado, depois a cópia gerada, e só então o ficheiro empacotado em `/usr/share/argvus`.

## ARGVUS Emoji

`.desktop`: `/usr/share/applications/argvus-emoji.desktop` · `Exec=argvus emoji-picker` · `Icon=argvus-emoji`.

`argvus emoji-picker` (`Super + .`). ←↑↓→  Tab   / Pesquise por nome ou palavra-chave   Enter Inserir   Ctrl+C Copiar   Ctrl+D Favoritos   Esc.

O seletor abre no separador Todos. As setas esquerda e direita mudam de categoria. Na versão de terminal (`--tui`), Tab percorre o foco pela lista, Inserir, Copiar e Favorito; Shift+Tab percorre no sentido inverso. Enter executa o botão em foco; na lista, insere o emoji. Com um botão em foco, as setas esquerda e direita escolhem o tom de pele. As setas para cima e para baixo percorrem a lista de emojis.

## Exemplos

```sh
argvus control-center displays
argvus taskbar-calendar toggle
argvus widget-telemetry block header system
argvus widget-telemetry toggle status
argvus i18n get widget-telemetry label.device
argvus config get /appearance/theme
argvus network status
argvus bluetooth status
argvus gpg list
```

## Configuração

`argvus setup` copia os padrões empacotados de `/usr/share/argvus/<app>` para `~/.config/argvus/data/<app>`, para que você possa personalizá-los. Nunca edita os ficheiros empacotados.

```sh
argvus setup --copy <app>          # copia um app empacotado
argvus setup --copy-all            # copia todos os diretórios de apps empacotados
argvus setup --copy <app> --force  # faz backup do destino existente antes
argvus setup --copy <app> --dry-run
```

Um destino que já existe é informado e mantido, a menos que `--force` seja usado. Com `--force`, o diretório existente é renomeado para `<nome>.bak-<timestamp>` antes da cópia.

O app `argvus` é especial: copia o conteúdo do seu diretório empacotado para a raiz da configuração. Como a raiz já existe quando o setup roda, `--copy argvus` precisa de `--force` no código atual.

O setup valida todas as opções antes de alterar qualquer coisa. Nomes de app inválidos (vazios, começando com `.` ou contendo `/`) são recusados.

## Sessão e recarga

`SUPER + SHIFT + R` executa `argvus sessionctl reload`. O controlador da sessão aplica a configuração gerada e reinicia só os componentes de que é responsável. Ele não copia `/usr/share/argvus` para o diretório pessoal, e não substitui um JSON malformado.

## Luz noturna

Abra **ambiente de trabalho e entrada > Monitores > Luz noturna** ou execute `argvus control-center displays night-light`. Configure temperatura, ativação manual e horários locais por `argvus config display night-light`. Veja [Luz noturna](/pt/docs/user-guide/night-light/) para comandos, estado e requisitos de runtime.

`argvus tui-terminal --frame TITULO RODAPE COMANDO [ARG...]` executa um comando interativo na moldura ARGVUS. Ctrl+E fecha a moldura; o chamador fornece o rodapé traduzido. Use dentro de um terminal ou como comando de `argvus tui-terminal --term kitty -- ...`. A moldura captura sempre o rato e mantém 10.000 linhas de histórico. Quando o comando pede o relatório do rato, a moldura encaminha cliques, arrastos e eventos da roda. Caso contrário, a roda percorre o histórico da moldura de um comando no ecrã principal (o cabeçalho mostra “↑ N”, o número de linhas recuadas), e envia teclas de seta a um comando de ecrã completo. Um arrasto com o botão esquerdo seleciona texto na área de conteúdo e copia-o para a área de transferência ao soltar o botão. Escrever uma tecla ou colar volta ao ecrã em direto.

`argvus tui-terminal --term kitty --profile ai-agents` usa uma configuração Kitty dedicada com abas ocultas e somente atalhos de clipboard. O chamador fornece o comando e o título; a regra Hyprland da classe `argvus-ai` controla o posicionamento.

## Launcher e Pesquisa

`argvus control-center launcher` · `argvus launcher`

`argvus config get /launcher --effective`

Configurar pesquisa: Favoritos, Mostrar ficheiros recentes, Indexar nomes de ficheiros, Pasta indexada, Pasta excluída, Pausar indexação, Incluir ficheiros ocultos, Reduzir animações.

`argvus launcher-engine serve`: JSON Lines. `argvus control-center --search-catalog`: JSON. `argvus control-center --search-id ID`. `argvus projects list --resolved`.

Abra no lançador de aplicações: **ARGVUS Theme Selector** · **ARGVUS Layout Mode**.

**ARGVUS Layout Mode** (`argvus layout-mode-menu`) (SUPER + Shift + M). Escolha o modo, o tipo de janela e a posição da barra de tarefas. **Tab**: Sticky / Spaced ⇄ Tile / Floating · Top / Bottom. **↑ / ↓ / ← / →**: Selecionar. **Enter**: Aplicar. **Esc**: Fechar. Aplicar um esquema mantém o papel de parede atual.

As aplicações iniciadas pelos seletores de temas e modos mostram o progresso no próprio seletor, sem splash da sessão. As mudanças de modo preparam a posição final da taskbar antes de recarregar; os reinícios necessários são agrupados numa transação do systemd.

`argvus-lifecycle` · `SUPER + Esc`

`argvus lock` · Hyprlock

O ARGVUS Lifecycle segue o arredondamento efetivo das janelas e o desfoque global do Hyprland. Utiliza sempre o estilo de transição gradual quando as animações estão ativas.

Enquanto o Lifecycle está aberto, bloqueia cliques e deslocamento no ambiente de trabalho em todos os monitores e suspende os atalhos comuns do Hyprland.

## ARGVUS Keybindings

`argvus keybindings` · `SUPER + Shift + ?`

`↑ / ↓` Navegar · `Tab` Mudar de painel · `/` Pesquisar · `Esc` Fechar

Os cantos do painel seguem o arredondamento definido no Centro de Controlo ou no seletor de modo.

## ARGVUS Clipboard

No modo gráfico (`--gui`), use **Limpar histórico** ou pressione **Delete** na lista e confirme. No modo terminal (`--tui`), prima **Ctrl+D** ou selecione **Limpar histórico** na pré-visualização e confirme. Clicar numa linha seleciona-a, a roda do rato move a seleção e clicar num botão executa-o. A limpeza preserva a seleção atual da área de transferência.

**ARGVUS Área de transferência** · `argvus clipboard` · `Super + H` · `↑` `↓` (Navegar) · `/` (Pesquisar) · `Enter` (Copiar) · `Delete` (Limpar histórico) · `Esc` (Fechar)

**ARGVUS Área de transferência (TUI)** · `argvus clipboard --tui` · `↑` `↓` (Navegar) · Escrever (Pesquisar) · `Enter` (Copiar) · `Ctrl+D` (Limpar histórico) · `Esc` (Fechar)

**ARGVUS Tempo de bloqueio** · `argvus idle-timeout` · `Super + Shift + L` · `↑` `↓` (Navegar) · `Enter` (Selecionar) · `Esc` (Fechar)

**ARGVUS Tempo** · `argvus weather` · `Super + Shift + W` · Agora · Próximas 24 horas · 7 dias

- `argvus weather --gui` · Por hora / Diária · Tab Separadores · ←/→ Navegar · R Atualizar · L Localização · U Unidade de temperatura · Esc Fechar
- `argvus weather --tui` · Agora / Próximas 24 horas / 7 dias · `Tab` / `← →` Separadores · `↑ ↓` Deslocar · `R` Atualizar · `L` Localização · `Esc` Fechar

Localização · `argvus weather-location`

**Ações** → **Unidade de temperatura** · `Enter` · °C ↔ °F

## ARGVUS Gerador de Palavras-passe

**ARGVUS Gerador de Palavras-passe** · `argvus password-generator` · `Super + Shift + P` · Lançador → **ARGVUS Password Generator**

Control Center → Aparência → Estilo de Aplicação → Interfaces das aplicações → ARGVUS Password Generator · TUI (Padrão) / GTK

- **Aleatória** · 8–100 caracteres · Números · Símbolos
- **Palavras** · 3–20 partes · Começar por maiúscula · Usar palavras completas
- **PIN** · 3–12

`↑` `↓` / `Tab` Navegar · `←` `→` Escolha o tipo de palavra-passe / Caracteres / Partes · `Enter` / `Space` Alternar

`C` **Copiar palavra-passe** · `R` **Atualizar palavra-passe** · `Esc` Fechar

A cópia marca a seleção da área de transferência como sensível para que fique fora do histórico do ARGVUS Clipboard. A palavra-passe pode ser colada até a seleção ser substituída.

### ARGVUS Emoji / ARGVUS Clipboard

```sh
argvus emoji-picker --tui
argvus emoji-picker --gui
argvus clipboard --tui
argvus clipboard --gui
```

### ARGVUS Launcher (TUI)

```sh
argvus launcher --tui
argvus launcher --gui
```

### ARGVUS AI Agents / ARGVUS Removable Devices (TUI)

```sh
argvus ai-agents --tui
argvus-ai uninstall --tui
argvus removable-devices --tui
argvus removable-devices --tui devices
```

Enter abre o agente numa janela separada e fecha o seletor.

### ARGVUS Calculator (TUI)

```sh
argvus calculator --tui
argvus calculator --gui
```

- `F2` · ⚙
- `F3` · Histórico

### ARGVUS Snippets (TUI)

```sh
argvus snippets --tui
argvus snippets --gui
```

### ARGVUS Wallpapers (TUI)

```sh
argvus wallpapers --tui
argvus wallpapers --gui
```

As setas movem a seleção; `/` ou escrever pesquisa; `Enter` seleciona; `Tab` alterna entre pesquisa e grelha; `Esc` limpa a pesquisa, volta atrás e depois fecha.

### ARGVUS TUI

As aplicações TUI do ARGVUS abrem em janelas flutuantes centradas e sem separadores. O Launcher desfoca o fundo quando a transparência e o desfoque estão ativos.

**ARGVUS Emoji (TUI)** · 110 × 28 células

`Enter` Inserir · `Ctrl+C` Copiar

Clique numa categoria, num emoji, na estrela ou num botão; a roda do rato desloca a lista.

## ARGVUS Capture

```text
argvus capture
argvus capture image [region|window|monitor|all] [--delay SECONDS] [--cursor] [--copy|--save|--annotate]
argvus capture video [toggle|stop|status] [region|window|monitor]
argvus capture text [region|window|monitor] [--lang LANGUAGE] [--stdout]
argvus capture history [--gui|--tui]
argvus capture video status --taskbar --follow
```

O `argvus capture` abre a sobreposição. Uma `region` abre a sobreposição no modo correspondente. `window`, `monitor` e `all` atuam de imediato: `image` tira a imagem, `video toggle` inicia ou pausa a gravação, e `text` lê o texto. `video stop` guarda a gravação. `video status` imprime uma linha de estado, e `video status --taskbar --follow` transmite o estado para a barra de tarefas. `history` abre o histórico de capturas na interface escolhida em Aspeto, salvo se for usado `--gui` ou `--tui`.

`--delay` aceita `0`, `3`, `5` ou `10` segundos. `argvus capture --help` mostra a utilização. Teclas, preferências e ficheiros são descritos em [ARGVUS Capture](/pt/docs/components/argvus-capture/).

## OCR · Tesseract

```text
argvus ocr
argvus ocr --active-window --stdout
argvus ocr --lang por
argvus ocr --region '0,0 800x600' --stdout
argvus ocr languages
argvus ocr languages --json
argvus ocr language por
```

Use `--lang` com o código do modelo para uma única captura, sem alterar a preferência guardada.

`tesseract` · `tesseract-data-eng` · `tesseract-data-por` · `grim`

`argvus ocr` sem `--active-window` nem `--region` pede ao ARGVUS Capture a área. A área é selecionada no ARGVUS Capture no modo Texto. O `slurp` não é usado.

## Orca · AT-SPI

```text
argvus accessibility reader
argvus accessibility reader start
argvus accessibility scale
argvus accessibility scale MONITOR VALUE
argvus accessibility contrast on
argvus accessibility contrast off
argvus accessibility motion on
argvus accessibility motion off
argvus accessibility motion
```

## Ditado · whisper.cpp


```text
argvus dictation language pt
argvus dictation toggle
argvus dictation stop
argvus dictation cancel
argvus dictation status
```

`auto` · `en` · `pt`

`argvus dictation model import FILE`

**Reconhecimento de fala** · GTK / TUI. Escolha a interface da transcrição em Interfaces de aplicações. O indicador de gravação usa sempre GTK.

- GTK · `Enter` Parar · `Esc` Cancelar
- GTK / TUI · `Enter` Copiar · `Esc` Fechar
  > Ainda não copiou o texto transcrito. Pretende mesmo fechar a janela?

O microfone está silenciado. Reative-o para utilizar o ditado.

### Ferramentas de acessibilidade · `argvus-assistive-tools`

- Leitor de ecrã (Orca) · `Super+Ctrl+S` · `argvus screen-reader toggle`
- Reconhecimento de fala (Whisper) · `Super+Ctrl+D` · `argvus dictation toggle`

Se o Orca estiver ativo, reinicia automaticamente ao alterar o idioma da interface do ARGVUS.
