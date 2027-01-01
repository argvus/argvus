---
title: Configuração do ARGVUS
description: O contrato JSON lógico de configuração usado pelo ARGVUS.
---

O ARGVUS mantém as preferências de utilizador gerenciadas em ficheiros JSON modulares em `$XDG_CONFIG_HOME/argvus/config/` (normalmente `~/.config/argvus/config/`). Esses ficheiros formam o modelo lógico canônico das preferências administradas pelo ARGVUS, e o `argvus-config` é o único componente que escreve ficheiros em `data/generated/`. Ficheiros nativos e gerados continuam como projeções de compatibilidade ou overrides específicos de cada aplicação.

## Guia do utilizador: Início rápido

Para a maioria dos utilizadores, a configuração acontece através do Control Center do ARGVUS ou desta ferramenta de linha de comando:

```sh
# Visualize o local da sua configuração e valide
argvus config path
argvus config validate

# Obtenha um valor específico
argvus config get /appearance/theme
argvus config get /appearance/theme --raw    # Sem formatação JSON

# Defina um valor (deve ser JSON válido)
argvus config set /appearance/theme '"gruvbox-dark"'

# Aplique mudanças para recarregar a sessão
argvus config apply
```

Para administradores e configuração avançada, continue lendo abaixo.

A raiz do utilizador contém somente o documento canônico e os dados gerenciados:

```text
~/.config/argvus/
├── config.json
└── data/
```

O ficheiro é escrito atomicamente, fica privado para o utilizador e é protegido por `.config.lock`, fora da árvore `data/` que pode ser trocada durante uma projeção. Uma versão anterior fica em `data/backups/config.json.bak`.

## Linha de comando

O subcomando `argvus config` é fornecido em processo pelo pacote `argvus`:

```sh
argvus config path
argvus config validate
argvus config ensure
argvus config migrate
argvus config status
argvus config explain /layout/gaps_out
argvus config get /appearance/theme --effective --raw
argvus config set /appearance/accent '\"#61AFEF\"'
argvus config patch appearance-patch.json
argvus config audio volume +5
argvus config audio mute toggle
argvus config apply-theme universe --variant sticky --accent '#EEEEEE' --gtk-mode dark
argvus config apply-theme universe-spaced --variant spaced --accent '#EEEEEE' --gtk-mode dark
argvus config theme-manifest universe-spaced
argvus config unset /appearance/accent
argvus config apply
argvus config rebuild
argvus config project
argvus config project --force
argvus config session-autostart
```

`session-autostart` inicia as unidades de utilizador das entradas ativadas em `~/.config/autostart`. O `argvus-autostart.service` executa-o no arranque da sessão; não altera nenhuma configuração.

`ensure` materializa um novo `config.json` com os defaults do schema ou completa
campos ausentes sem substituir valores explícitos. Ele falha diante de JSON
malformado. `migrate` importa o estado legado de aparência sem substituir
valores já presentes no `config.json`. Antes de aplicar um reload, o
`argvus sessionctl` executa `recover`, `ensure`, `migrate` e `project`:

```sh
argvus sessionctl apply-config
```

`apply` e `rebuild` são aliases para reconstruir todas as projeções a partir do
`config.json`; `project` mantém a forma histórica e aceita `--force`. A geração
ocorre em staging e a árvore `data/` só é trocada depois que todos os
projectors terminam. Assim, apagar `data/generated/` e executar `argvus-config
apply` também delega o reload pós-commit ao `argvus sessionctl`; use
`ARGVUS_NO_RUNTIME=1` durante preparação da sessão ou testes isolados. Esse
rebuild é reproduzível, sem publicar uma sequência parcial de Hyprland ou Taskbar. O comando registra hashes derivados por seção e a decisão
de runtime em `$XDG_STATE_HOME/argvus/config-projection.json` (normalmente
`~/.local/state/argvus/config-projection.json`). Nem o manifesto nem os ficheiros
gerados são fontes de verdade. `apply` faz o reload pós-commit por meio do
`argvus sessionctl`; `project` continua sendo apenas projeção por compatibilidade.

Toda mutation persistente segue a mesma regra: se o documento canônico mudou,
o CLI chama uma única vez o `argvus sessionctl reload` depois do commit. O
resultado fica registrado em `data/internal/last-reload.json`.

Por isso `argvus sessionctl reload` é uma etapa de *apply*, e não de projeção.
Quando o manifesto recebido indica trabalho pendente, ele restaura os
consumidores descritos pelo plano e não chama `argvus config project` de novo;
reprojetar reconstruiria uma árvore idêntica e descartaria o plano que a mutação
acabou de produzir. A migração e a projeção só acontecem quando não existe um
plano commitado, por exemplo durante o startup da sessão.

### Alvos de reload

O `argvus config session-plan` responde ao reload com os alvos das seções que
mudaram, e o `argvus sessionctl` executa só esses. O splash cobre um reload
apenas quando um alvo recria uma superfície: uma barra da Taskbar ou o Control
Panel voltando à ecrã desloca todas as janelas. Todo o resto recarrega no lugar.

| Mudança | Alvos | Splash |
| --- | --- | --- |
| Tema, cor de destaque ou modo GTK | `hyprland`, `consumers`, `wallpaper`, `polkit` | não |
| Só o wallpaper | `wallpaper` (IPC do hyprpaper; o serviço só reinicia com swaybg) | não |
| `effects` (blur, animações, transparência, sombra) | `hyprland`, `consumers` | não |
| `layout` das janelas (gaps, bordas) | `hyprland` | não |
| `layout.taskbar` (posição, margens) | `hyprland`, `taskbar`, `widget_telemetry` | sim |
| `fonts` | `consumers` | não |
| `control_panel` (interruptor, cards) | `control_panel` | sim |
| `default_apps`, `keyboard_shortcuts`, `hyprland`, `displays` | `hyprland` | não |
| `power` | `hypridle` | não |

`consumers` executa `argvus config theme-runtime consumers` (as folhas de
estilo das barras, o Control Panel por IPC, as cores do Hyprland, a recarga
do tema do Dunst, btop e kitty). O Dunst adia a recarga do tema enquanto o
Não Perturbe estiver ativo. `wallpaper` executa `argvus config theme-runtime
wallpaper`, que mostra o `/appearance/wallpaper` efetivo. O hash de
`layout.taskbar` fica separado do layout das janelas no
manifesto de projeção, então mudar um gap não reinicia as barras. O plano
`full`, usado quando não existe plano commitado, reinicia todas as superfícies
sob o splash.

Cada configuração efetiva possui uma generation operacional. Ela fica em
`data/internal/generation.json` e no manifesto em
`$XDG_STATE_HOME/argvus/config-projection.json`; não faz parte dos dotfiles.
Reaplicar uma configuração efetiva inalterada preserva a generation. `status`
compara hash, generation e todos os ficheiros gerados; `apply` corrige uma
projeção ausente ou stale.

`explain /path` usa diretamente o Resolver e mostra valor efetivo, origem, tema
e variante. Ele não interpreta ficheiros gerados nem cria outra regra de precedência.

As projeções de tema e efeitos são implementadas pelo próprio `argvus-config`.
A transação de tema (`argvus theme-switch`, que executa `theme-apply`), `argvus config accent` e `argvus effects-toggle` não projetam: eles
validam, travam, confirmam através desta CLI e então reconciliam
consumidores externos que não conseguem ler o `config.json`.
`argvus effects-toggle` é um delegate fino, sem saída própria. Os helpers de
aparência nunca são chamados pelo projetor e jamais podem escrever em
`data/generated/`.

### Superfícies de projeção

`project_effective` renderiza todos os consumidores do ARGVUS em uma única
árvore de staging antes da publicação:

| Superfície | Saída |
| --- | --- |
| Hyprland | `generated/hypr/`, incluindo perfis de tema, `spaces-effective.conf`, `borders-effective.conf`, `hypridle.conf` e `monitors.lua` |
| Layout/efeitos | `generated/effects/`, `generated/spaces.conf`, `generated/borders.conf` |
| Taskbar | `generated/taskbar/`, incluindo `argvus-taskbar.css` e `argvus-widget-telemetry.{jsonc,css}` |
| Temas de widget-telemetry | `generated/widget-telemetry/` e `generated/taskbar/widget-telemetry-themes/` |
| QuickShell | `generated/quickshell/` |
| Notificações | `generated/notifications/` e `dunstrc` |
| Lock screen | `generated/hypr/hyprlock.conf` e os perfis de tema do Hyprtoolkit |
| GTK | `generated/gtk/` |
| Yazi | `generated/yazi/` |
| Superarquivo | `generated/superfile/` |
| Perfis de terminal e Qt | `generated/terminal/`, `generated/qt6ct/` |
| Fontes | `generated/fonts.conf` e os blocos de fonte gerenciados nos stylesheets do Taskbar |
| Dispositivos removíveis | `generated/removable-devices/theme.css` |
| Wallpaper | `generated/hypr/hyprpaper.conf` e `data/hypr/hyprpaper.conf` |
| Control Panel e defaults | `data/control-panel/`, `data/control-center/defaults.json` |
| Calendário, input, teclado, energia | TOML do calendário, fragmento de input, estado do teclado, marcador keep-awake |

A camada de tema também é espelhada fora da raiz generated:
`data/taskbar/argvus-taskbar.{jsonc,css}`,
`data/taskbar/argvus-widget-telemetry.{jsonc,css}`, `data/foot/`, `data/qt6ct/`, `data/hypr/hyprtoolkit.conf` e
`data/hypr/application-style.conf`. Essas cópias são substituídas pelos defaults
empacotados quando a seção de aparência muda, e o projetor então reescreve apenas
seus blocos gerenciados delimitados — o bloco de fonte nos stylesheets do Taskbar
e os blocos `ARGVUS_TELEMETRY_*` no perfil de telemetria — então texto fora dos
marcadores não sobrevive a uma troca de tema. `fonts.targets` e
`control_panel.widget_telemetry_blocks` continuam canônicos: o Control Center os
persiste e nunca escreve esses ficheiros por conta própria.

A seleção de blocos de widget-telemetry é canônica em
`/control_panel/widget_telemetry_blocks`, um array com os sete nomes de bloco
(`system`, `cpu_gpu`, `memory`, `storage`, `processes`, `network`, `keys`). O ficheiro
legado `$XDG_STATE_HOME/argvus/widget-telemetry-blocks` é lido apenas como
fallback de migração e nunca é escrito. `argvus widget-telemetry-toggle blocks
set` e `blocks all` aplicam o array canônico em uma única escrita atômica, e
`apply-state` pressupõe que a seleção já foi persistida por quem o chamou.

O estado de accent e do modo GTK usa a mesma fronteira Rust. Use `argvus-config
accent COLOR` ou `argvus config accent --theme-default` para controlar o
accent, e `argvus config mode toggle|set dark|light` para o modo GTK. Os
scripts históricos de accent e modo são apenas wrappers de compatibilidade;
`.accent-color`, `.accent-custom` e `.gtk-mode` servem somente para migração ou
projeção.

As preferências de espaçamento e bordas do Hyprland seguem a mesma fronteira.
Os comandos argvus config spaces e argvus config borders (e os wrappers
históricos de compatibilidade) atualizam /layout; o Rust gera
data/generated/spaces-effective.conf e data/generated/borders-effective.conf
e controla validação e aplicação live via hyprctl. .spaces e .borders são
apenas estado de migração e nunca são a fonte de verdade.

Caminhos lógicos do ARGVUS também são resolvidos por `argvus config paths`. O
ficheiro legado `paths.sh` apenas expõe funções de compatibilidade; overrides
nativos, dados do utilizador, dados gerados e fallback de sistema são resolvidos
pelo modelo de paths Rust.

`audio` altera o sink de saída padrão e grava o resultado em `/audio` em um único passo: `argvus config audio volume <N|+N|-N> [--limit PERCENT]` e `argvus config audio mute <on|off|toggle>`. Ele escreve no store sem recarregar a configuração, porque o PipeWire já está no valor. O módulo de volume da Taskbar, as teclas de mídia do Hyprland e o Control Panel o usam, então `argvus config project`, que projeta `/audio` no sink, nunca restaura um volume antigo. Um volume acima de 100% (as teclas do Hyprland permitem até 150%) é gravado como 100.

`patch` aplica um objeto JSON cujas chaves são JSON pointers em uma única
operação protegida por lock. `apply-theme` executa a transação atômica do tema
e substitui as seções de aparência gerenciadas pelo perfil visual opcional do
tema ou pelos padrões empacotados. Os defaults de
tema ficam no manifesto de cada tema (`themes/<tema>/theme.toml`): o accent padrão
(`palette.accent`), o esquema de cores do GTK e o wallpaper. CSS, Lua, Rasi e Qt são
renderizados a partir dele no build do tema.

Trocar de tema, inclusive entre claro e escuro, volta a cor de destaque ao padrão do tema, mesmo
quando o utilizador escolheu uma cor própria: a cor personalizada só é mantida até a próxima troca de
tema. Use `argvus config accent` depois da troca para definir a cor novamente. Aplicar um tema com `argvus config
theme-apply` grava `/appearance/accent` e `/appearance/gtk_mode` a partir do manifesto, e
`argvus config accent` grava a cor escolhida com `accent_custom` ligado, em um único comando. Mutations constroem um `NextUserConfig`, resolvem um
`EffectiveConfig`, geram todos os projectors em staging e só então publicam o
JSON canônico. O marker operacional `.config-transaction.json` permite que
`argvus config recover` reprojete a configuração anterior após uma queda entre
a publicação de `data/` e do JSON.

`apply-theme` recebe a variante explicitamente como `--variant sticky|spaced` e
resolve o nome pedido através do manifesto, então um pedido nunca pode resolver
para os assets da outra variante. `theme-manifest THEME` expõe essa mesma
resolução somente-leitura: imprime a entrada do manifesto junto com o
`asset_id` e o `layout_variant` resolvidos, que é o que um chamador precisa para
endereçar os assets empacotados. Sticky é o id sem sufixo e apenas Spaced carrega
o sufixo `-spaced`, então `dracula-sticky` e `argvus-dark-dracula-sticky` são
aceitos e normalizam para `dracula`.

Com `--raw`, valores string são impressos sem aspas JSON, enquanto objetos e arrays continuam sendo valores JSON. O projetor não grava mais dot-files de tema ou layout; `config.json` permanece a única fonte persistente dessas preferências. Se a projeção falhar, o reload da sessão é interrompido antes de reiniciar as superfícies do desktop, evitando apresentar um tema antigo parcialmente aplicado como se fosse o atual.

## Exportar e importar

O mesmo modelo lógico é usado na troca de perfis:

```sh
argvus config export --scope appearance --output appearance.json
argvus config import --scope appearance appearance.json
```

Use `--scope desktop` para o modelo completo gerenciado do desktop. Campos ausentes usam os defaults do ARGVUS; ficheiros gerados não devem ser editados diretamente.

Exportar e importar tema no Control Center trocam o tema e seu perfil visual: o ficheiro contém um diretório schema 2 (`<id>/theme.toml`, `appearance.json` e `effects.conf` opcionais, `overrides/`, wallpaper) instalado em `$XDG_DATA_HOME/argvus/themes/`. O perfil guarda aparência, geometria, efeitos visuais, fontes e apresentação dos painéis. Áudio, teclado, rede e outras preferências não visuais ficam fora dos temas. Use o escopo `appearance` acima para levar toda a configuração de aparência, e `desktop` para um backup completo.

O schema atual agrupa preferências em `appearance`, `layout`, `effects`, `fonts`, `control_panel`, `default_apps`, `keyboard_shortcuts`, `hyprland`, `displays`, `power`, `session`, `calendar` e `removable_devices`. `default_apps` é a única fonte persistente das preferências de aplicações, e `keyboard_shortcuts` usa chaves estáveis, em inglês e independentes do locale, com strings ou `null` para atalhos desativados.

O Control Center lê os valores canônicos de aparência ao abrir uma página de Aparência e grava as alterações através do `argvus-config`. Os ficheiros nativos de estado continuam como projeções usadas pelos scripts de aparência e por instalações antigas.

O Control Panel usa `control_panel.cards` para a ordem e a visibilidade dos cards, e `control_panel.enabled` para o interruptor geral do painel. Os ficheiros `control-panel/cards.json` e `state/control-panel` continuam sendo mantidos como projeções de compatibilidade. Assim, as alterações feitas no Control Panel fazem parte do escopo de exportação `desktop`.

As preferências de fontes usam `fonts.targets` para família, estilo e tamanho dos alvos taskbar, telemetry, Control Panel, sistema, aplicações, terminal e navegador. `fonts.rendering` armazena antialiasing, hinting, ordem de subpixel e DPI. `fonts.conf`, a regra do fontconfig, as definições do desktop e os blocos de fonte gerenciados dentro dos stylesheets do Taskbar são projeções: o Control Center persiste `/fonts/targets/*` através do `argvus-config`, e o projetor reescreve apenas o bloco delimitado.

As preferências do Hyprland usam `keyboard_shortcuts` para atalhos, `hyprland.input` para rato e touchpad e `hyprland.keyboard` para layout, variante e opções XKB. O ID do binding é mapeado para uma `config_key` estável (por exemplo `window.close` → `close_window` e `window.drag_mouse` → `drag_window__floating_window_only`). As preferências de monitores usam `displays.monitors`, `displays.workspaces` e `displays.primary_monitor`. Os ficheiros TOML nativos e Lua gerados em `data/generated/` continuam sendo projeções consumidas pelo Hyprland.

Toda chave de `effects` vem ativada por padrão (animações, blur, widget telemetry e cada superfície de transparência), inclusive em máquinas virtuais e sessões de baixo consumo; a sombra das janelas (`shadow_enabled`) e o Wobble (`wobble_enabled`) vêm desligados. As preferências de efeitos usam `effects` para a chave mestra de Animações (`animations`, aplicada ao `hyprland.lua` a partir do `hypr/state.lua` projetado, independente da chave de Efeitos, que é `blur_global_enabled` mais o `transparency_<superfície>_enabled` de `taskbar`, `control-panel`, `widget-telemetry`, `terminal` e `launchers`, e aparece como ativa quando qualquer um deles está; `argvus effects-toggle animations|effects` alternam cada uma), o controle global de blur (`blur_global_enabled`), os parâmetros de blur do Hyprland (`blur_size`, `blur_passes`, `blur_brightness`, `blur_noise`, `blur_contrast`, `blur_vibrancy`, `blur_vibrancy_darkness`), a sombra das janelas (`shadow_enabled`, `shadow_sharp`, `shadow_color`, `shadow_range`, `shadow_render_power`, `shadow_offset_x`, `shadow_offset_y`, `shadow_scale`), os valores de Animações (`animation_<leaf>_speed`, `_curve`, `_style`, `_popin` e `_enabled` para cada animação, além de `animation_bezier_x1` até `animation_bezier_y2` e `animation_spring_mass`, `animation_spring_stiffness` e `animation_spring_dampening` para as curvas personalizadas) e os valores de transparência por superfície. Effects pertencem ao tema, não à variante: Sticky e Spaced usam o mesmo ficheiro `<theme>.conf`, enquanto as projeções de layout diferem. As superfícies atuais incluem `taskbar`, `control-panel` e `widget-telemetry`; os valores de transparência são percentuais de `0` a `100` (as superfícies do Control Center e do lançador usam `15` por padrão; as demais usam `50`), os parâmetros de blur são números dentro das faixas declaradas em `schema.json`, e os estados de habilitação são booleanos. Os valores de Animações também são validados pelo `argvus-config`: velocidades são números de `1` a `10` (decimais são aceitos), porcentagens de pop-in são números inteiros de `1` a `100`, curvas devem ser nomes da página de Animações, estilos devem ser nomes da página de Animações e aceitos pela própria leaf da animação (por exemplo, `popin` é recusado em `animation_workspace_in_style`, `gnomed` só é aceito na abertura e no fechamento de janelas, e as variantes de slide são recusadas nas leaves de janela e de camada), os pontos Y da Bézier ficam entre `-1` e `2`, a faixa que o Hyprland 0.56.2 aceita, e os demais parâmetros de curva ficam dentro das faixas documentadas. As leaves `layers` e `switching` não existem mais, então definições salvas antes da remoção perdem as chaves `animation_layers_enabled`, `animation_layers_speed`, `animation_layers_curve` e `animation_switching_*` ao carregar. Estilos fora do conjunto atual são descartados e pontos Y fora de `-1` a `2` são limitados, e os padrões empacotados voltam a valer para o que foi removido.

As preferências de energia usam `power.screen_off_minutes`, `power.lock_minutes`, `power.keep_awake` e as políticas da tampa e do botão de energia. As formas projetadas são `data/generated/hypr/hypridle.conf` e o marcador `data/power/keep-awake`; `.keep-awake` é apenas entrada de migração. `session.language` foi desativado: valores existentes são ignorados, novas gravações são recusadas e nenhum ficheiro de compatibilidade de idioma é projetado. Use `LANG` no `locale.conf` do utilizador. As preferências do calendário usam `calendar` e são projetadas para o TOML de utilizador do taskbar-calendar. As preferências de dispositivos removíveis usam `removable_devices`; a aplicação de dispositivos removíveis trata essa seção como override de utilizador sobre os defaults empacotados.

`migrate` importa os ficheiros antigos e as seções legadas uma vez, preservando o valor canônico existente. `defaults.json`, `/defaults`, `/hyprland/keybindings`, `keybindings.toml`, dot-files, `generated/` e diretórios de componentes antigos são movidos para `data/`; reloads repetidos não recriam o layout antigo. Selecionar novamente o tema atual é idempotente: quando o estado canônico e as projeções já coincidem, o plano informa nenhuma seção alterada e a sessão não abre splash nem reinicia serviços.

Power segue o mesmo contrato de projeção: o Control Center grava `/power` em `config.json`, `argvus config project` renderiza atomicamente `data/hypr/hypridle.conf` e somente depois `argvus sessionctl` pode reiniciar `argvus-hypridle.service`. Apagar esse ficheiro é recuperável com `argvus config project`; o valor `0` remove o timeout correspondente e significa Nunca.

A aparência do ecrã de bloqueio é projetada pelo Rust a partir do tema,
accent, efeitos, wallpaper e fontes canônicos para `data/hypr/hyprlock.conf`.
O antigo `hyprlock-theme.sh` permanece apenas por compatibilidade e delega a
`argvus config lock apply`; `--invalidate` invalida somente o cache derivado do
wallpaper desfocado.

As alterações de timeout usam `/power/lock_minutes` e
`/power/screen_off_minutes` como fonte de verdade. `argvus config project`
reutiliza o renderer Hypridle existente, e `idle-timeout.sh` é apenas um
adaptador de compatibilidade; o restart do serviço continua delegado ao
`argvus sessionctl`.

A aparência das notificações é derivada do tema, accent e efeitos canônicos em
`data/notifications/dunstrc`. O antigo `theme.sh` de notifications expõe
somente funções de compatibilidade que chamam `argvus config notifications`; ele
não faz parsing nem mutação da configuração do Dunst.

Adaptadores voltados a hardware, como descoberta de monitores e controle de
Bluetooth, não fazem parte dessas projeções: continuam sob o owner do
componente até receberem um boundary Rust próprio para estado de runtime e
ciclo de vida dos dispositivos.
O domínio Rust de display também importa a saída do `nwg-displays`; o programa
externo é apenas um adapter e `/displays` continua sendo a fonte canônica,
enquanto `data/generated/hypr/monitors.lua` é derivado. As ferramentas de display
alteraram o layout com `argvus config monitor-set`, `monitor-primary`, `monitor-workspaces` e `monitor-remove`; os comandos de display são `argvus config display status|list-modes|set|apply|apply-nwg|migrate-nwg|nwg-import|nwg-apply`. O ficheiro
do Hyprland é projetado a partir de `/displays`; nenhum script Shell o grava mais.
Seleção de wallpaper,
modo do grupo utilitário da taskbar e consulta de aplicações padrão usam APIs
de `argvus-config`; os entrypoints Shell históricos são wrappers de UI ou
compatibilidade. Keep Awake é a preferência persistente `/power/keep_awake`, projetada no marcador `data/power/keep-awake`,
enquanto lock-DPMS é estado de sessão em `$XDG_CACHE_HOME/argvus/lock-dpms`.
O layout de teclado agora é de responsabilidade do
helper Rust `argvus-keyboard-layout`: a ordem configurada vem da projeção de
input do Hyprland ou do fallback de locale, enquanto o layout ativo continua
sendo estado de sessão descoberto pelo Hyprland. O entrypoint de ciclo e o
daemon de layout são apenas wrappers de compatibilidade; a unit executa o
daemon Rust diretamente e `argvus sessionctl keyboard-layout cycle` é o comando
estável para callers.

O estado de runtime do Bluetooth segue a fronteira de adapter externo, mas não
faz parte do `argvus-config`: `argvus bluetooth` concentra o parsing e
a validação tipados sobre o `bluetoothctl`, retries limitados, verificação do
serviço do sistema e estado do RFKill. `argvus bluetoothctl` é o entrypoint. Energia
do adapter, dispositivos pareados e conexões continuam sendo estado externo
do BlueZ, não estado canônico JSON; a validação live depende do hardware
disponível.

## Identidade do runtime e reconciliação

Use `argvus config status --verbose` para consultar o binário, identidade do
build, raiz de configuração, raiz de ficheiros gerados, raiz de assets, fonte do
manifesto e generation ativa. Ele informa os estados `synchronized`, `stale`,
`incomplete`, `legacy` e `pending-transaction`.

`argvus config --version` informa versão, revisão do build quando fornecida e
perfil. Testes de desenvolvimento devem injetar explicitamente binário e
assets; não devem usar `argvus config` ou `~/.config/argvus`
silenciosamente. `apply` normaliza com segurança identificadores legados como
`argvus-dark-spaced` para theme e variant separados antes de reconstruir as
projeções. A identidade dos assets empacotados não é registrada em manifesto nesta versão.

## Luz noturna

Abra **ambiente de trabalho e entrada > Monitores > Luz noturna** ou execute `argvus control-center displays night-light`. Configure temperatura, ativação manual e horários locais por `argvus config display night-light`. Veja [Luz noturna](/pt/docs/user-guide/night-light/) para comandos, estado e requisitos de runtime.

### Definições do Wobble (Hyprland 0.57+)

O Wobble, assim como a sombra de janelas, começa desativado. As chaves
`effects.wobble_enabled`, `wobble_stiffness`, `wobble_damping`, `wobble_mass`,
`wobble_intensity` e `wobble_mesh` são projetadas em `hypr/state.lua`.
Leia com `argvus effects-toggle wobble-settings get` ou grave com
`argvus effects-toggle wobble-settings set enabled=enabled stiffness=100 damping=10 mass=1 intensity=1 mesh=8`.
Use `enabled=disabled` para desativar o efeito.

O Control Center compartilha o rascunho de Animações: `animations-settings get`
também retorna as entradas `wobble_*`, e `animations-settings set` aceita esses
nomes completos junto dos argumentos de animação. A gravação usa um único patch
validado e solicita uma única recarga. Exemplo:

```sh
argvus effects-toggle animations-settings set enabled=enabled wobble_enabled=true wobble_intensity=0 wobble_mesh=8
```

O `enabled` global controla animações; `wobble_enabled` é sua preferência
independente. Desativar animações desativa o efeito em Lua sem apagar essa
preferência. Valores inválidos recusam o patch inteiro. Chaves ausentes recebem
os padrões ARGVUS sem substituir escolhas existentes. Consulte [Aparência](/pt/docs/user-guide/appearance/#wobble-das-janelas)
para os limites e padrões.


### Atalhos de teclado criados pelo utilizador

`/keyboard_shortcuts` mantém os valores string ou null das ações oficiais do manifesto. Os atalhos globais personalizados usam um objeto separado `/hyprland/custom_shortcuts`, salvo em `config/hyprland.json`. Os IDs estáveis com prefixo `custom_` independem da descrição e do idioma. Cada registro tem `description`, `keys`, `enabled` e uma `action` tipada:

```json
{
  "custom_editor": {
    "description": "Abrir meu editor",
    "keys": "SUPER + CTRL + E",
    "enabled": true,
    "action": { "type": "command", "command": "editor --new-window" }
  },
  "custom_float": {
    "description": "Alternar janela flutuante",
    "keys": "SUPER + CTRL + F",
    "enabled": false,
    "action": {
      "type": "dispatcher",
      "dispatcher": "window.float",
      "arguments": { "action": "toggle" }
    }
  }
}
```

O exemplo é o valor de `/hyprland/custom_shortcuts`, não um documento de configuração completo. Os nomes de dispatcher vêm das factories Lua suportadas; os argumentos são um objeto JSON opcional ou `null`, nunca código avaliado. Os personalizados não têm submap, binding do rato nem flags avançadas. A projeção grava `data/generated/hypr/custom-shortcuts.lua` como tabela de dados com escape, incluindo uma tabela vazia quando o último registro é removido. A projeção completa e `project --only keyboard_shortcuts` geram esse ficheiro. O Hyprland registra entradas ativas com `hl.bind`; falhas no ficheiro opcional ou no registro de um atalho são contidas e registradas no log.

O Control Center cria/edita registros e desativa conflitos confirmados em uma transação `argvus config patch`. A gravação precede a aplicação pelo serviço de configuração existente. Uma falha de aplicação não desfaz a gravação bem-sucedida. Restaurar os padrões oficiais preserva os registros personalizados e é recusado se houver colisão com um personalizado ativo. Descrições do utilizador permanecem texto literal em todos os idiomas e no ARGVUS Keybindings efetivo gerado.

## Modo global de janelas

Abra **Control Center → Desktop e entrada → Hyprland → Janelas → Modo** e escolha **Janelas em mosaico (padrão)** ou **Janelas flutuantes**. O mesmo seletor está disponível pelo ícone de modo de janelas no grupo de utilitários da taskbar.

A preferência vale para todos os monitores e workspaces e permanece após encerrar a sessão. O modo flutuante converte janelas existentes de aplicações e novas janelas. O modo mosaico restaura apenas as janelas convertidas pela política; diálogos e outras janelas que já eram flutuantes permanecem assim. Uma janela explicitamente fixada durante o modo flutuante também permanece flutuante para preservar sua fixação. O layout em mosaico é recalculado; a árvore exata de divisões anterior não é restaurada.

`SUPER + SHIFT + Space` mantém o comportamento individual no modo mosaico. No modo flutuante, não coloca uma janela em mosaico. Painéis, taskbar e notificações são superfícies layer-shell e não são afetados. Ecrã cheia e maximização continuam seguindo o comportamento do Hyprland.

A preferência canônica é `/hyprland/window_mode`, em `$XDG_CONFIG_HOME/argvus/config/hyprland.json`. A projeção gerada é `data/generated/hypr/window-mode.lua`; não edite esse ficheiro. O registro de restauração por janela fica em `$XDG_RUNTIME_DIR/argvus`, separado por instância do compositor, e sobrevive ao reload da configuração. Ele não é reutilizado em uma nova sessão.

Se a aplicação estiver pendente ou falhar, a interface distingue esse estado da preferência salva. Selecione novamente a opção para tentar outra vez. Sem compositor, a preferência fica salva para o próximo login.

```sh
argvus config window-mode get
argvus config window-mode status --json
argvus config window-mode set floating
argvus config window-mode set tile
argvus config window-mode toggle
```

## Botões de janela e barra de aplicações

O modo flutuante adiciona uma barra de título ARGVUS com **Minimizar**, **Maximizar / Restaurar** e **Fechar** às janelas normais de aplicações. O clique duplo na barra alterna a maximização. A decoração adicional fica oculta em mosaico e ecrã cheia. Aplicações que desenham seus próprios controles podem exibir as duas barras; os controles ARGVUS uniformes são intencionais.

Uma segunda Taskbar aparece em cada monitor, na borda oposta à taskbar principal. Ela lista apenas as janelas do workspace atual daquele monitor, incluindo as minimizadas desse workspace. Um workspace especial aberto tem prioridade. Janelas fixadas permanecem visíveis; abas ocultas de grupos não criam entradas extras, e um grupo minimizado tem uma entrada de recuperação. Abas internas das aplicações não são enumeradas separadamente. As minimizadas mantêm a associação ao monitor e workspace originais. Clique em uma janela sem foco para ativá-la, na janela ativa para minimizá-la ou em uma minimizada para restaurá-la; o menu de contexto oferece restaurar, minimizar, maximizar/restaurar e fechar. Ícones de aplicações desconhecidos usam um símbolo de janela. A ativação e a restauração pela lista preservam a posição do ponteiro. A barra secundária usa o CSS efetivo da principal (cores, fontes, borda e arredondamento), com altura e margens espelhadas na borda oposta.

`SUPER + Alt + seta para cima` coloca a barra principal no topo e a barra de janelas no rodapé. `SUPER + Alt + seta para baixo` faz o inverso. Repetir a direção mantém as posições. Em mosaico existe apenas a barra principal. Voltar ao mosaico restaura todas as minimizadas antes de remover a barra de janelas e então preserva a política original de janelas tiled/flutuantes.

O modo de janelas flutuantes é experimental.

O ícone do modo de janela está oculto por predefinição. Ative-o em Control Center → Appearance → Taskbar → Icons → Optional modules.

A minimização usa o workspace reservado `special:argvus-minimized`. Não use esse workspace manualmente. O processo `argvus windows service` registra identidade, workspace/monitor de origem, geometria, ecrã cheia/maximização e fixação em um registro de runtime separado por instância do compositor, em `$XDG_RUNTIME_DIR/argvus`. Os registros sobrevivem ao reinício do serviço ou reload da configuração, mas não atravessam sessões do compositor. Fechar uma janela remove seu registro. Se um monitor desaparecer, a restauração usa uma saída disponível. Uma barra de recuperação ausente ou com falha impede novas minimizações; falhas de restauração preservam o registro e a barra de recuperação.

A sessão gerencia `argvus-windows.service` e `argvus-window-bar.service`. O segundo mantém sua Taskbar inativa em mosaico. O plugin hyprbars é distribuído por `argvus-hyprland`, compilado para a ABI do Hyprland 0.57.0 em x86_64; não é compilado no diretório pessoal do utilizador. Recompile o plugin ao atualizar a ABI do compositor.

Comandos: `argvus windows list --json`, `watch --json`, `position top|bottom`, `restore-all` e `minimize|restore|activate|maximize|close ADDRESS`. Os endereços das janelas vêm da listagem. `position top --persist` salva/projeta a preferência sem reiniciar a barra principal. Detalhes de erros vão para o journal; falhas de ações visíveis também exibem uma notificação traduzida.

No modo **Spaced + Floating**, as janelas respeitam os espaços externos e as áreas reservadas pelas duas barras. O cálculo inclui a borda e o título, que fica dentro da mesma borda da janela. Maximizar pelos controles ARGVUS ocupa essa área com margens; restaurar recupera a geometria anterior, inclusive após reiniciar o serviço. Ecrã cheia continua usando o monitor inteiro. Janelas flutuantes podem se sobrepor; os espaços internos do mosaico não separam essas janelas.

As margens internas reservadas pelas barras não são somadas duas vezes aos espaços externos das janelas. Com espaçamento simétrico, a distância visível entre a janela e as barras superior e inferior é igual, inclusive após inverter a posição das barras.

`SUPER + Alt + Espaço` alterna o modo global entre mosaico e flutuante, usando a mesma preferência da taskbar e do Control Center. O comando equivalente é `argvus config window-mode toggle`. Acionamentos simultâneos são serializados; a alternância considera a preferência salva, mesmo quando sua aplicação está pendente. O atalho pode ser alterado ou desativado em Atalhos de teclado; `SUPER + Shift + Espaço` mantém a ação individual.

### Navegação de workspaces por monitor

Seguinte/anterior percorre os workspaces existentes apenas no monitor em foco: primeiro os numéricos, depois os nomeados e projetos por nome nativo, regressando ao início no final. A deslocação na barra usa o monitor sob o ponteiro. Workspaces especiais são excluídos e suspendem o ciclo enquanto abertos. Atalhos numéricos mantêm IDs globais. As associações permanecem em `/displays/workspaces`.

`argvus config workspace-cycle next|previous [--monitor focused|cursor]`

## Launcher e Pesquisa

`argvus control-center launcher` · `argvus launcher`

`argvus config get /launcher --effective`

Modo de apresentação: `/launcher/display_mode` aceita `classic`, `windowed_grid` (predefinição) ou `fullscreen_grid`.

Configurar pesquisa: Favoritos, Mostrar ficheiros recentes, Indexar nomes de ficheiros, Pasta indexada, Pasta excluída, Pausar indexação, Incluir ficheiros ocultos, Reduzir animações.

`argvus launcher-engine serve`: JSON Lines. `argvus control-center --search-catalog`: JSON. `argvus control-center --search-id ID`. `argvus projects list --resolved`.

- `Super + Shift + B` / `argvus brightness-switch` · GTK 4 · ±5%, ±10%, 10%, 25%, 50%, 75%, 90%, 100% · Night Light
- `Super + Shift + A` / `argvus config accent` · **ARGVUS Cor do sotaque** · GTK 4 · Cor hexadecimal (`#RRGGBB`) · Matiz · Saturação e valor
- **Pesquisar opções** · `↑` `↓` · `Enter` (Aplicar) · `Esc`
