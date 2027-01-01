---
title: Linha de comando
description: O comando argvus, seus subcomandos, as flags mantidas para atalhos e onde cada um roda.
---

`/usr/bin/argvus` é o ponto de entrada público do ARGVUS. É um único programa Rust, compilado a partir do crate `argvus-cli`. Cada subcomando roda dentro desse programa, roda um executável auxiliar do diretório de comandos, ou roda um script empacotado.

Execute `argvus --help` para ver a lista da sua versão instalada. Os subcomandos são escritos sem o `--` inicial. As formas com `--` existem só onde um atalho do Hyprland ou uma entrada de aplicativo ainda as usa.

## Onde cada comando roda

- **Em processo:** o comando é uma biblioteca do workspace e roda dentro do `argvus`. Não existe executável separado. São `config`, `theme`, `i18n`, `keys`, `gpg`, `projects`, `ssh`, `terminal`, `system-monitor`, `network`, `bluetooth`, `focus status`, `widget-telemetry`, `tui-terminal`, `sensors` e `setup`.
- **Auxiliar:** um executável separado em `/usr/lib/argvus/commands/`, instalado pelo pacote `argvus`. São `control-center` (aplicativo de terminal), `argvus-du` (iniciado com `argvus du`) e os aplicativos GTK 4 `taskbar-calendar`, `removable-devices`, `focus` e `clock`.
- **Executável privado:** um executável que outro pacote instala em `/usr/lib/argvus/commands/`. O `argvus` apenas o inicia. Incluem `session`, `start`, `tty`, `sessionctl`, `launcher`, `snippets`, `git`, `app-profiles-yazi-keymap`, `notifications`, `displayctl`, `firewall`, `accounts`, `taskbar-actions` e os pontos de entrada `greeter-*`.
- **Script:** um script de shell empacotado, executado com `/bin/sh`. São os comandos de script do Hyprland listados abaixo.

`ARGVUS_COMMANDS_DIR` troca o diretório de comandos, para testes e verificações com `DESTDIR`. Um executável privado que não for encontrado ali é procurado no `PATH`.

## Uma janela por aplicativo

A maioria dos aplicativos do ARGVUS mantém uma única janela. Iniciar de novo não abre uma segunda janela. Se a janela já estiver aberta, o Hyprland a foca (trocando para o workspace dela, se estiver em outro) e o novo comando termina sem abrir nada. Isso vale para:

- os seletores de terminal iniciados por `argvus launcher`, `clipboard`, `snippets`, `calculator`, `wallpapers`, `ai-agents` e `weather --tui`;
- os overlays GTK `argvus clipboard --gui` e `argvus weather --gui`. Eles são overlays layer-shell sem workspace próprio, então uma segunda chamada não faz nada: não abre uma cópia e não fecha a primeira. `argvus weather-location` tem trava própria;
- `argvus control-center` e `argvus game-snake`;
- os pacotes independentes `argvus-connect`, `argvus-todo`, `argvus-backup` e `argvus-wellness`, que usam a mesma regra nos seus próprios repositórios.

Fora do Hyprland nenhuma janela pode ser encontrada, então decide o arquivo de trava `argvus-<name>.lock` em `$XDG_RUNTIME_DIR` (ou `/tmp` quando a variável não estiver definida).

Exceções: `argvus ferret` pode abrir várias janelas. `argvus viewer` abre uma nova janela a cada início. `argvus files` também abre uma nova janela a cada início. `argvus terminal`, `argvus spf` e `argvus yazi` não são limitados a uma janela.

## Subcomandos

| Comando | Roda | Observações |
| --- | --- | --- |
| `argvus config ...` | Em processo | Modelo de configuração e ferramentas. Também usado por `theme-switch` e `effects-toggle`. |
| `argvus theme ...` | Em processo | `apply ID` é a troca de tema (o mesmo que `theme-switch`). Builds de tema: `list` lista os temas instalados, `check DIRETÓRIO` confere um tema contra os templates instalados, `render ID [--variant sticky\|spaced] [--accent #RRGGBB] [--output DIRETÓRIO]`. Veja [Aparência e temas](/pt/docs/developer-guide/subsystems/appearance-and-themes/). |
| `argvus i18n ...` | Em processo | Traduções: `get DOMAIN KEY [nome=valor...]`, `locale`, `list`, `validate [LOCALE]`. |
| `argvus keys ...` | Em processo | Gerenciador de chaves SSH. `gpg` é um atalho para os subcomandos GPG. |
| `argvus gpg ...` | Em processo | Chaves GPG: `list`, `status`, `generate`, `export-public`, `export-private`, `import`, `import-private`, `delete`, `edit`, `keyserver`. |
| `argvus projects ...` | Em processo | Seletor de projetos, na interface escolhida para ARGVUS Projects (`--gui` ou `--tui` para uma execução). |
| `argvus ssh ...` | Em processo | Seletor de hosts SSH, na interface escolhida para ARGVUS SSH: `[--gui\|--tui]`, `open HOST`, `list`. Exceto `list`, exige o serviço SSH (`sshd.service` ou `sshd.socket`) em execução. |
| `argvus terminal ...` | Em processo | O perfil de terminal do ARGVUS. |
| `argvus system-monitor ...` | Em processo | O monitor btop; `--gpu` seleciona apenas as caixas de GPU, e `--panel [--cpu|--mem|--gpu]` o embute na moldura TUI ARGVUS. |
| `argvus du` | Auxiliar (aplicativo de terminal) | Abre o ARGVUS Disk Usage Analyzer em uma janela Kitty dedicada e executa o ncdu. |
| `argvus network ...` | Em processo | Estado e controles do NetworkManager (`networkctl` continua como alias). |
| `argvus bluetooth ...` | Em processo | Estado e controles do Bluetooth (`bluetoothctl` continua como alias). |
| `argvus widget-telemetry block ...` | Em processo | O bloco de telemetria da Taskbar. É o caminho quente da barra. |
| `argvus widget-telemetry toggle ...` | Em processo | Liga e desliga os blocos de telemetria, e a ordem deles. |
| `argvus game-snake` | Executável privado | O jogo Snake no terminal, do projeto independente `argvus-game-snake`, um pacote opcional. Fora de um terminal, abre um. |
| `argvus connect` | Executável privado | O ARGVUS Connect, Google Drive como pasta com leitura e escrita, do pacote independente `argvus-connect`, um pacote opcional. Quando não está instalado, o comando para e mostra como instalá-lo (`sudo pacman -S argvus-connect`). Formas: `argvus connect [--gui\|--tui\|status\|login\|logout\|mount\|unmount\|sync]`. |
| `argvus todo` | Executável privado | O ARGVUS TODO, gerenciador de tarefas local (projetos, seções e tarefas) com janela GTK e TUI, do pacote independente `argvus-todo`, um pacote opcional. Quando não está instalado, o comando para e mostra como instalá-lo (`sudo pacman -S argvus-todo`). Formas: `argvus todo [--gui\|--tui\|quick-add\|backup\|backups\|verify\|restore\|export-json\|import-json]`. Todos os argumentos são repassados sem alteração. |
| `argvus backup` | Executável privado | O ARGVUS Backup, ferramenta de cópias de segurança baseada em restic com janela GTK e TUI, do pacote independente `argvus-backup`, um pacote opcional. Quando não está instalado, o comando para e mostra como instalá-lo (`sudo pacman -S argvus-backup`). Formas: `argvus backup [--gui\|--tui\|quick\|presets\|run\|snapshots\|restore\|status]`. Todos os argumentos são repassados sem alteração. |
| `argvus wellness` | Executável privado | O ARGVUS Wellness, lembretes de pausas para os olhos, de água e de movimento, com janela GTK e TUI, do pacote independente `argvus-wellness`, um pacote opcional. Quando não está instalado, o comando para e mostra como instalá-lo (`sudo pacman -S argvus-wellness`). Formas: `argvus wellness [--gui\|--tui\|status\|hydration\|break\|done\|snooze\|skip\|pause\|resume\|stats]`. Todos os argumentos são repassados sem alteração. |
| `argvus viewer` | Executável privado | ARGVUS Viewer, visualizador de imagens e PDF com janela GTK, do pacote independente `argvus-viewer`, que o `argvus` instala como dependência. Quando não está instalado, o comando para e mostra como instalá-lo (`sudo pacman -S argvus-viewer`). Formas: `argvus viewer [--fullscreen] [--slideshow] [--page NUMBER] [PATH...]`. Todos os argumentos são repassados sem alteração. |
| `argvus files` | Executável privado | ARGVUS Files, gerenciador de arquivos com janela GTK 4, do pacote independente `argvus-files`, que o `argvus` instala como dependência. Quando não está instalado, o comando para e mostra como instalá-lo (`sudo pacman -S argvus-files`). Formas: `argvus files [--select] [--split] [PATH...]`. Todos os argumentos são repassados sem alteração. |
| `argvus wallpapers [--gui\|--tui]` | Despachante → janela GTK ou galeria do terminal | ARGVUS Wallpapers, a galeria de papéis de parede. Sem opção, abre a interface escolhida para o ARGVUS Wallpapers em Interfaces dos aplicativos (por padrão, a galeria do terminal); `--tui` abre a galeria do terminal e `--gui` a janela GTK, apenas nesta execução. |
| `argvus firewall` | Executável privado | ARGVUS Firewall, o firewall deste computador, com janela GTK e TUI, do pacote `argvus-firewall`. Sem comando, abre a interface escolhida para o ARGVUS Firewall. Formas: `argvus firewall [--gui\|--tui]`, `on [--yes]`, `off`, `status [--json]`, `rules`, `apply FILE [--yes]`, `export`. |
| `argvus control-center [página]` | Auxiliar (aplicativo de terminal) | Abre o Centro de Controle, ou foca a janela que já está aberta. |
| `argvus welcome [--if-needed]` | Dispatcher → Central de Controle | Abre a página integrada de Boas-vindas na Central de Controle. `--if-needed` abre uma vez, salvo quando o progresso do usuário registra abertura anterior, conclusão ou dispensa. |
| `argvus taskbar-calendar [args]` | Auxiliar GTK 4 | O padrão é `toggle`. |
| `argvus removable-devices [args]` | Auxiliar GTK 4 | O padrão é `menu`. |
| `argvus focus [--toggle] [--start\|--pause] [--x X --y Y] [--bar-bottom PX --bar-right PX]` | Aplicativo GTK 4 | Popup do ARGVUS Focus. Uma instância por sessão. |
| `argvus focus status --taskbar [--follow]` | Em processo | Emite o indicador da taskbar em JSON Taskbar; `--follow` transmite mudanças sem carregar GTK. |
| `argvus capture ...` | Executáveis privados | Capturas de tela, gravação de tela, leitura de texto e histórico de capturas. Veja [ARGVUS Capture](#argvus-capture). |
| `argvus clock [--toggle] [--background] [--page PÁGINA] [--x X --y Y] [--bar-bottom PX --bar-right PX]` | Aplicativo GTK 4 | Popup do ARGVUS Clock. Uma instância por sessão; `--background` mantém alarmes ativos sem popup. |
| `argvus loading-theme ...` | `splash` empacotado em `/usr/lib/argvus/loading-theme/splash` | O overlay dos reloads diretos da sessão; a troca de tema não o usa. |
| `argvus session`, `start`, `tty`, `sessionctl` | Executáveis privados | Pontos de entrada da sessão e o controlador da sessão. |
| `argvus greeter`, `greeter-session`, `greeter-tui`, `greeter-setup` | Executáveis privados | Pontos de entrada do greeter. |
| `argvus accounts` | Executáveis privados | Ferramentas de contas. |
| `argvus launcher`, `snippets`, `git` | Executáveis privados | Ferramentas de lançador e seletor. |
| `argvus tui-terminal` | Em processo | Wrapper de terminal para aplicativos TUI. |
| `argvus sensors` | Em processo | Painel ao vivo de temperaturas usando `sensors -j`. |
| `argvus virtualization [environment]` | Em processo | Mostra o hipervisor desta máquina, ou `none` em hardware físico. `environment` mostra as variáveis de sessão para máquinas virtuais (`ARGVUS_VIRTUALIZATION`, `ARGVUS_VM_RENDERER`, `AQ_NO_MODIFIERS` e, com renderização por software, `LIBGL_ALWAYS_SOFTWARE` e `ARGVUS_LOW_POWER`). Veja [Máquinas virtuais](/pt/docs/user-guide/virtual-machines/). |
| `app-profiles-yazi-keymap` | Executável privado | Auxiliar de keymap. |
| `argvus notifications`, `displayctl`, `taskbar-actions` | Executáveis privados | Notificações, controles de display e ações da barra. |
| `argvus setup [opções]` | Em processo | Copia os padrões empacotados para a configuração do usuário. Veja abaixo. |

O indicador de notificações acompanha o modo Não Perturbe do Dunst com `argvus notifications taskbar --follow`. Quando o monitoramento por eventos está indisponível, a barra usa o comando de status existente a cada dois segundos.

O indicador de gravação recebe o estado de `argvus capture video status --taskbar --follow`, uma linha JSON a cada mudança. Quando o monitoramento por eventos está indisponível, a barra executa `argvus capture video status` a cada segundo.

Os argumentos são repassados sem alteração, inclusive espaços e valores vazios. Entrada padrão, saída, erro, sinais e código de saída pertencem ao comando que roda. Um nome desconhecido falha com uma dica para executar `argvus --help`. Um comando que roda em processo recusa um argumento que não seja UTF-8 válido (código de saída 2) em vez de repassar um valor alterado; comandos que rodam um programa separado recebem os bytes sem alteração.

## Flags e aliases

Esses nomes existem para que atalhos do Hyprland, entradas de aplicativos e scripts antigos continuem funcionando. Prefira a forma de subcomando em código novo.

| Flag ou alias | Equivalente |
| --- | --- |
| `--control-center`, `--about`, `--default-apps` | `control-center` (com as páginas `about` e `apps`) |
| página `--displays`, `--monitors` | `control-center displays` |
| `--network-interfaces` | `control-center network interfaces` |
| `--printers` (`argvus printers`) | `control-center printers` |
| `--system-monitor`, `--terminal`, `--game-snake` | `system-monitor`, `terminal`, `game-snake` |
| `--calendar`, `--removable-devices`, `--storage` | `taskbar-calendar`, `removable-devices` |
| `--focus`, `--clock` | `focus`, `clock` |
| `--spf`, `--superfile` | o gerenciador de arquivos (`spf`) |
| `--yazi`, `--yazy` | o navegador de arquivos (`yazi`) |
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

`argvus hypr-screenshot` é o nome anterior do `argvus capture`, e suas opções são traduzidas para o `argvus capture`. Uma cópia do usuário de `hypr-screenshot.sh` substitui apenas essa rota. Veja [ARGVUS Capture](#argvus-capture).

Um script na configuração do usuário substitui o empacotado. Ordem de busca: a cópia da configuração do usuário, depois a cópia de dados do ARGVUS, depois a cópia de estado, depois a cópia gerada, e só então o arquivo empacotado em `/usr/share/argvus`.

## ARGVUS Emoji

`.desktop`: `/usr/share/applications/argvus-emoji.desktop` · `Exec=argvus emoji-picker` · `Icon=argvus-emoji`.

`argvus emoji-picker` (`Super + .`). ←↑↓→  Tab   / Busque por nome ou palavra-chave   Enter Inserir   Ctrl+C Copiar   Ctrl+D Favoritos   Esc.

O seletor abre na aba Todos. As setas esquerda e direita trocam de categoria. Na versão de terminal (`--tui`), Tab percorre o foco pela lista, Inserir, Copiar e Favoritar; Shift+Tab volta no sentido contrário. Enter executa o botão em foco; na lista, insere o emoji. Com um botão em foco, as setas esquerda e direita escolhem o tom de pele. As setas para cima e para baixo percorrem a lista de emojis.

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

`argvus setup` copia os padrões empacotados de `/usr/share/argvus/<app>` para `~/.config/argvus/data/<app>`, para que você possa personalizá-los. Nunca edita os arquivos empacotados.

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

Abra **Área de trabalho e entrada > Monitores > Luz noturna** ou execute `argvus control-center displays night-light`. Configure temperatura, ativação manual e horários locais por `argvus config display night-light`. Veja [Luz noturna](/pt/docs/user-guide/night-light/) para comandos, estado e requisitos de runtime.

`argvus tui-terminal --frame TITULO RODAPE COMANDO [ARG...]` executa um comando interativo na moldura ARGVUS. Ctrl+E fecha a moldura; o chamador fornece o rodapé traduzido. Use dentro de um terminal ou como comando de `argvus tui-terminal --term kitty -- ...`. A moldura sempre captura o mouse e mantém 10.000 linhas de histórico. Quando o comando solicita o relatório do mouse, a moldura repassa cliques, arrastos e eventos da roda. Caso contrário, a roda rola o histórico da moldura de um comando na tela principal (o cabeçalho mostra “↑ N”, o número de linhas roladas para trás), e envia teclas de seta a um comando em tela cheia. Um arrasto com o botão esquerdo seleciona texto na área de conteúdo e o copia para a área de transferência ao soltar o botão. Digitar uma tecla ou colar volta para a tela ao vivo.

`argvus tui-terminal --term kitty --profile ai-agents` usa uma configuração Kitty dedicada com abas ocultas e somente atalhos de clipboard. O chamador fornece o comando e o título; a regra Hyprland da classe `argvus-ai` controla o posicionamento.

## Launcher e Pesquisa

`argvus control-center launcher` · `argvus launcher`

`argvus config get /launcher --effective`

Configurar pesquisa: Favoritos, Mostrar arquivos recentes, Indexar nomes de arquivos, Pasta indexada, Pasta excluída, Pausar indexação, Incluir arquivos ocultos, Reduzir animações.

`argvus launcher-engine serve`: JSON Lines. `argvus control-center --search-catalog`: JSON. `argvus control-center --search-id ID`. `argvus projects list --resolved`.

Abra pelo lançador de aplicativos: **ARGVUS Theme Selector** · **ARGVUS Layout Mode**.

**ARGVUS Layout Mode** (`argvus layout-mode-menu`) (SUPER + Shift + M). Escolha o modo, o tipo de janela e a posição da barra de tarefas. **Tab**: Sticky / Spaced ⇄ Tile / Floating · Top / Bottom. **↑ / ↓ / ← / →**: Selecionar. **Enter**: Aplicar. **Esc**: Fechar. Aplicar um layout mantém o papel de parede atual.

Aplicações iniciadas pelos seletores de temas e modos mostram o progresso no próprio seletor, sem splash da sessão. Mudanças de modo preparam a posição final da taskbar antes da recarga; os reinícios necessários são agrupados em uma transação do systemd.

Abra o **ARGVUS Lifecycle** com `SUPER + Esc`, o botão de energia da barra de tarefas ou `argvus-lifecycle`. Use as setas ou o mouse para selecionar uma ação. Clique ou pressione Enter para ativá-la, ou Esc para cancelar. Sair, reiniciar e desligar exigem confirmação. A suspensão aguarda o Hyprland confirmar o bloqueio. Use `argvus-lifecycle --preview` para testar a interface sem executar ações.

`argvus lock` · Hyprlock

O ARGVUS Lifecycle segue o arredondamento efetivo das janelas e o desfoque global do Hyprland. Usa sempre o estilo fade quando as animações estão habilitadas.

Enquanto o Lifecycle está aberto, cliques e rolagem no desktop ficam bloqueados em todos os monitores, e os atalhos comuns do Hyprland ficam suspensos.

## ARGVUS Keybindings

`argvus keybindings` · `SUPER + Shift + ?`

`↑ / ↓` Navegar · `Tab` Trocar painel · `/` Buscar · `Esc` Fechar

Os cantos do painel seguem o arredondamento definido no Control Center ou no seletor de modo.

## ARGVUS Clipboard

No modo gráfico (`--gui`), use **Limpar histórico** ou pressione **Delete** na lista e confirme. No modo terminal (`--tui`), pressione **Ctrl+D** ou selecione **Limpar histórico** na prévia e confirme. Clicar em uma linha a seleciona, a roda do mouse move a seleção e clicar em um botão o executa. A limpeza preserva a seleção atual da área de transferência.

**ARGVUS Clipboard** · `argvus clipboard` · `Super + H` · `↑` `↓` (Navegar) · `/` (Buscar) · `Enter` (Copiar) · `Delete` (Limpar histórico) · `Esc` (Fechar)

**ARGVUS Clipboard (TUI)** · `argvus clipboard --tui` · `↑` `↓` (Navegar) · Digitar (Buscar) · `Enter` (Copiar) · `Ctrl+D` (Limpar histórico) · `Esc` (Fechar)

**ARGVUS Tempo de bloqueio** · `argvus idle-timeout` · `Super + Shift + L` · `↑` `↓` (Navegar) · `Enter` (Selecionar) · `Esc` (Fechar)

**ARGVUS Clima** · `argvus weather` · `Super + Shift + W` · Agora · Próximas 24 horas · 7 dias

- `argvus weather --gui` · Por hora / Diária · Tab Abas · ←/→ Navegar · R Atualizar · L Local · U Unidade de temperatura · Esc Fechar
- `argvus weather --tui` · Agora / Próximas 24 horas / 7 dias · `Tab` / `← →` Abas · `↑ ↓` Rolar · `R` Atualizar · `L` Local · `Esc` Fechar

Local · `argvus weather-location`

**Ações** → **Unidade de temperatura** · `Enter` · °C ↔ °F

## ARGVUS Gerador de Senhas

**ARGVUS Gerador de Senhas** · `argvus password-generator` · `Super + Shift + P` · Lançador → **ARGVUS Password Generator**

Control Center → Aparência → Estilo dos aplicativos → Interfaces dos aplicativos → ARGVUS Password Generator · TUI (Padrão) / GTK

- **Aleatória** · 8–100 caracteres · Números · Símbolos
- **Palavras** · 3–20 partes · Iniciar com maiúscula · Usar palavras completas
- **PIN** · 3–12

`↑` `↓` / `Tab` Navegar · `←` `→` Escolha o tipo de senha / Caracteres / Partes · `Enter` / `Space` Alternar

`C` **Copiar senha** · `R` **Atualizar senha** · `Esc` Fechar

A cópia marca a seleção da área de transferência como sensível para que ela fique fora do histórico do ARGVUS Clipboard. A senha pode ser colada até a seleção ser substituída.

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

Enter abre o agente em uma janela separada e fecha o seletor.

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

As setas movem a seleção; `/` ou digitar busca; `Enter` seleciona; `Tab` alterna entre busca e grade; `Esc` limpa a busca, volta e depois fecha.

### ARGVUS TUI

As aplicações TUI do ARGVUS abrem em janelas flutuantes centralizadas e sem abas. O Launcher desfoca o fundo quando a transparência e o desfoque estão ativos.

**ARGVUS Emoji (TUI)** · 110 × 28 células

`Enter` Inserir · `Ctrl+C` Copiar

Clique em uma categoria, em um emoji, na estrela ou em um botão; a roda do mouse rola a lista.

## ARGVUS Capture

```text
argvus capture
argvus capture image [region|window|monitor|all] [--delay SECONDS] [--cursor] [--copy|--save|--annotate]
argvus capture video [toggle|stop|status] [region|window|monitor]
argvus capture text [region|window|monitor] [--lang LANGUAGE] [--stdout]
argvus capture history [--gui|--tui]
argvus capture video status --taskbar --follow
```

O `argvus capture` abre a sobreposição. Uma `region` abre a sobreposição no modo correspondente. `window`, `monitor` e `all` agem na hora: `image` tira a foto, `video toggle` inicia ou pausa a gravação, e `text` lê o texto. `video stop` salva a gravação. `video status` imprime uma linha de status, e `video status --taskbar --follow` transmite o estado para a taskbar. `history` abre o histórico de capturas na interface escolhida em Aparência, a menos que `--gui` ou `--tui` seja usado.

`--delay` aceita `0`, `3`, `5` ou `10` segundos. `argvus capture --help` mostra o uso. Teclas, preferências e arquivos são descritos em [ARGVUS Capture](/pt/docs/components/argvus-capture/).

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

Para usar outro idioma em uma única captura, passe o código do modelo com `--lang`. A preferência salva continua valendo para as próximas capturas.

`tesseract` · `tesseract-data-eng` · `tesseract-data-por` · `grim`

`argvus ocr` sem `--active-window` ou `--region` pede ao ARGVUS Capture a área. A área é selecionada no ARGVUS Capture no modo Texto. O `slurp` não é usado.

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

**Reconhecimento de fala** · GTK / TUI. Escolha a interface da transcrição em Interfaces de aplicativos. O indicador de gravação sempre usa GTK.

- GTK · `Enter` Parar · `Esc` Cancelar
- GTK / TUI · `Enter` Copiar · `Esc` Fechar
  > Você não copiou o texto transcrito. Quer realmente sair?

O microfone está silenciado. Tire-o do mudo para usar o ditado.

### Ferramentas assistivas · `argvus-assistive-tools`

- Leitor de tela (Orca) · `Super+Ctrl+S` · `argvus screen-reader toggle`
- Reconhecimento de fala (Whisper) · `Super+Ctrl+D` · `argvus dictation toggle`

Se o Orca estiver ativo, ele reinicia automaticamente ao mudar o idioma da interface do ARGVUS.
