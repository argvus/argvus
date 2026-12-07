---
title: Ciclo de vida do runtime
description: Inicialização da sessão e ownership dos serviços.
---

`argvus-session` importa o ambiente, inicia o Hyprland por `argvus start` e inicia `argvus-session.target` quando o compositor está pronto. O target inclui shell, notificações, wallpaper, idle e clipboard. `argvus sessionctl` coordena start, stop, reload, restart, status e logs.

## Inicialização

O entrypoint gráfico é `/usr/share/wayland-sessions/argvus.desktop`, que executa `argvus session`. A sessão importa o ambiente de configuração do ARGVUS e do XDG, sincroniza-o com `systemd --user` e com a ativação por D-Bus e delega o início do compositor ao `argvus start`.

O `argvus start` valida a configuração do Hyprland, aplica o fallback empacotado quando encontra um arquivo gerado padrão ou uma configuração do usuário inválida, detecta compatibilidade com virtualização e inicia o Hyprland. A ponte de prontidão do compositor chama `argvus sessionctl ready`, que inicia o target do ARGVUS com o ambiente Wayland e Hyprland atual.

O target usa uma unidade de preparação one-shot antes de iniciar os componentes persistentes. A preparação aplica configuração gerada, estado de tema e acento, estado dos monitores, integração de aplicativos e ambiente da sessão. Os serviços persistentes pertencem ao `systemd --user`, não a processos iniciados de forma ad hoc em background.

O `argvus start` enfileira o `argvus-config.service` (`--no-block`) logo antes de lançar o Hyprland: a projeção não precisa do compositor, então ela corre junto com a inicialização dele. Depois, o `argvus sessionctl ready` inicia o target, que encontra essa unidade ativa ou espera o job dela, e a configuração canônica continua projetada antes da preparação. Depois que o target sobe, o `sessionctl ready` espera até 1,5 segundo o wallpaper (uma layer surface de fundo) e a barra de tarefas aparecerem na tela antes de remover o overlay de carregamento, porque um serviço simples conta como iniciado antes de desenhar; uma superfície cuja unidade não está rodando não é esperada, e a espera fica no log como `session.desktop-surfaces`, com `session.wallpaper-surface` e `session.taskbar-surface` para o tempo de cada superfície. Uma falha fatal de projeção ou do início do target é registrada e encerra o overlay de carregamento independente, evitando um spinner aparentemente infinito. Consumidores visuais opcionais devem usar um fallback ou reportar uma falha degradada sem substituir o target da sessão.

### Custo do login

Um login sem mudança de configuração não repete trabalho caro:

- A projeção só executa a troca de tema e o adaptador de efeitos quando as seções de aparência ou de efeitos mudaram, ou quando as saídas reais (as cópias de usuário materializadas e `data/state/effects/<tema>.conf`) estão ausentes.
- A preparação só aplica o tema de startup, e o acento por cima dele, quando o carimbo em `$XDG_CACHE_HOME/argvus/session/theme-startup.stamp` deixa de corresponder aos arquivos de tema empacotados e ao marcador de acento. O carimbo verifica o conteúdo dos arquivos, então reinstalar arquivos idênticos não o invalida. Entradas de tema alteradas ou um novo acento o invalidam uma vez. A migração de um carimbo antigo baseado em datas também refaz o tema uma vez. Quando o tema é reaplicado, a preparação também recarrega o Hyprland, que iniciou com os arquivos anteriores.
- As configurações GTK (`gsettings`) são gravadas somente quando o tema de startup foi reaplicado. Entre logins o dconf as mantém, então um login estável não as executa de novo.
- A unidade `argvus-dunst.service` é `Type=dbus`: ela conta como iniciada quando o Dunst assume `org.freedesktop.Notifications`, então o target da sessão não espera a restauração do estado de pausa.
- A preparação roda `spaces-switch.sh` e `borders-switch.sh` (`--apply-static`) lado a lado: eles escrevem arquivos disjuntos (as margens JSONC das barras e a geometria efetiva, e o CSS das barras e o tema do Rofi).
- A projeção regrava um arquivo gerado somente quando o conteúdo mudou. Arquivos inalterados ficam como estão, então um login estável não faz fsync deles de novo.
- A etapa de monitores da preparação (`argvus config display session-prepare`) aplica apenas DPMS e saídas desativadas: ela não projeta de novo nem recarrega o compositor.
- `argvus-session-reload.service` executa `argvus sessionctl reload-desktop --login`, que só recarrega o Hyprland quando o manifesto da projeção lista `hyprland` entre os consumidores afetados. Os componentes do desktop não esperam por ele.
- `argvus-start` verifica um `hyprland.lua` do usuário apenas uma vez, então o mesmo arquivo não é checado uma segunda vez com `Hyprland --verify-config`.
- `sessionctl import-environment` lê `systemctl --user show-environment` uma vez, em vez de uma vez por variável.
- A preparação roda `xdg-user-dirs-update` ao lado das outras etapas e aguarda o resultado no fim. Aplica o tema do btop (`argvus system-monitor`) ao lado de `spaces-switch.sh` e `borders-switch.sh`. As etapas de tempo são `prepare.xdg-user-dirs` e `prepare.system-monitor-theme`.
- O target de sessão não espera pelos serviços que ele quer (`DefaultDependencies=no`). Ele é alcançado quando terminam as unidades de preparação do seu `After=`; o spinner espera, em vez disso, pelas superfícies do wallpaper e da barra de tarefas.

O indicador da sessão (o helper do handoff em modo Wayland) fica visível desde a troca de compositor até `argvus sessionctl ready` ter iniciado o target, então um único spinner cobre todo o início. Ele não tem `PartOf=`, porque recriar o target num novo login não pode derrubá-lo; o `sessionctl` o encerra explicitamente, e `RuntimeMaxSec=30` o encerra se nenhum stop chegar.

Cada etapa da preparação, do reload e dos adaptadores da projeção grava sua duração no log da sessão como `<epoch-ms> timing <etapa> <N>ms`; veja [problemas no início da sessão](/pt/docs/user-guide/troubleshooting/session-startup/).

A resolução de paths, a preparação da sessão e o plano de reload do Hyprland
pertencem ao Rust. `argvus config session-prepare` e `argvus config
session-reload-config` executam as etapas de startup e de reload; o script legado
`hypr-init.sh` foi removido.

## Serviços e encerramento

O target normalmente possui `argvus-control-panel.service`, `argvus-taskbar.service`, `argvus-widget-telemetry.service` quando habilitado, `argvus-wallpaper.service`, `argvus-dunst.service`, `argvus-hypridle.service`, watchers de clipboard, notificações de layout do teclado e integração do PolicyKit. O overlay de carregamento da sessão é iniciado pelo `argvus start`, não pelo target. A falha de um serviço opcional não substitui toda a sessão.

Os serviços que precisam de uma conexão cliente Wayland, incluindo o Control Panel e o gerenciador de ociosidade, aguardam um runtime Hyprland utilizável antes de iniciar o cliente. Isso evita iniciar o Quickshell ou o hypridle contra um socket antigo durante a troca do compositor; se o Hyprland for substituído, o systemd pode iniciar o componente novamente quando o novo runtime estiver disponível.

Uma troca de tema serializa o commit, o build, a projeção e as recargas dos consumidores como uma única operação de ciclo de vida, sob o lock do tema. Ela não recarrega o `argvus-config.service` nem reinicia serviços: a projeção que ela roda só grava arquivos e deixa o tema para a troca enquanto o lock está mantido, e os consumidores em execução recarregam no lugar (veja [Aparência e temas](/pt/docs/developer-guide/subsystems/appearance-and-themes/)).

Quando o Hyprland encerra, o `argvus start` para `argvus-session.target` e os serviços ligados a ele. Isso impede que taskbar, shell, notificações, idle e clipboard sobrevivam ao logout.

## Reload

```sh
argvus sessionctl reload
```

O reload importa novamente o ambiente gráfico e, em seguida, **aplica** uma geração já confirmada quando um comando de domínio anterior — como `apply-theme`, `accent`, `set`/`patch` ou uma alteração em um bloco de telemetria de widgets — já projetou a mudança. Nesse caso, restaura os consumidores indicados no plano do manifesto e não executa `argvus config project` novamente, pois uma nova projeção reconstruiria a mesma árvore e descartaria o plano. A projeção, a migração e `ensure` só são executadas quando não há um plano pendente válido: ao iniciar a sessão ou depois que `argvus config recover` precisar restaurar o documento anterior. Um no-op só é considerado válido quando as projeções e o ambiente de execução gerenciado estão atualizados. Se o estado canônico não mudou, mas um socket do compositor, serviço ou consumidor está desatualizado, o reload o reconcilia em vez de encerrar antes da hora. Conforme o manifesto de projeção, a propagação normal abrange Hyprland, a barra de tarefas, a telemetria de widgets, o Painel de Controle, as notificações, o papel de parede e o gerenciamento de inatividade; consumidores opcionais sem alterações permanecem intactos. Nesse ponto, `argvus-config` já gravou todos os arquivos em `data/generated/`, portanto a sessão não renderiza o tema novamente por conta própria. Em seguida, o reload executa `theme-adapters.sh` para reconciliar consumidores que não conseguem ler por conta própria o documento canônico ou a projeção publicada. Esses adaptadores leem apenas a geração confirmada: gravam seus próprios arquivos e caches, mas nunca o documento canônico nem `data/generated/`. Assim, uma única ação do usuário continua exigindo uma mutação, uma projeção, uma publicação e um reload. Use `argvus sessionctl restart <componente>` somente quando for necessário reiniciar explicitamente um serviço isolado. Consulte a [referência de serviços](/pt/docs/reference/services/) para conferir os nomes exatos das unidades.

As operações de projeção e reload são serializadas por um lock no runtime do usuário. Para uma medição temporária, defina `ARGVUS_SESSION_PERF=1` antes do reload e consulte `~/.local/state/argvus/session.log`; o trace registra as fronteiras das etapas sem alterar o comportamento normal.
