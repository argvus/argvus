---
title: ARGVUS Foco
description: Pomodoro e sessões de foco com pausas, notificações e um histórico local das sessões.
---

O ARGVUS Focus é uma aplicação GTK 4 para trabalhar em sessões de foco separadas por pausas. Ele abre como popup junto à taskbar. Abra-o pelo lançador, clicando no indicador da taskbar, com **SUPER + Shift + F** ou com:

```sh
argvus focus              # abre o popup perto do ponteiro
argvus focus --toggle     # oculta o popup se estiver visível, senão o mostra
argvus focus --toggle --x 1600 --y 30  # abre junto à posição do clique na taskbar
argvus focus --start      # inicia ou retoma a fase atual sem abrir a janela
argvus focus --pause      # pausa a fase em andamento
argvus focus status --taskbar           # imprime um status JSON Taskbar e encerra
argvus focus status --taskbar --follow  # transmite as mudanças de status para Taskbar
```

A barra de título apresenta a marca `ARGVUS` na cor de destaque, ao lado de `Focus`.

A taskbar passa as coordenadas raiz do clique para que o popup use o monitor clicado e se alinhe à barra; ao iniciar sem coordenadas, usa a posição do ponteiro. Se o ponteiro permanecer fora do popup por 5 segundos, ele fecha automaticamente; mover o ponteiro para dentro cancela a contagem. **Esc** na página principal ainda o oculta imediatamente, e **Esc** numa subpágina volta à página anterior. O indicador da taskbar mostra só o ícone quando ocioso e o tempo restante `MM:SS` durante uma fase, com a cor da fase; uma fase pausada mantém o tempo restante e sinaliza a pausa. O comando `status` roda dentro do `argvus`, sem iniciar GTK. `argvus --focus` é um alias. Só uma instância do Focus roda por sessão: uma segunda execução repassa as opções para a que já está aberta.

ARGVUS Focus, ARGVUS Clock e o Control Panel compartilham a mesma lateral do ecrã. Ao abrir o Focus, o Clock e o Control Panel são fechados primeiro; ao abrir qualquer uma dessas outras superfícies, o Focus é fechado.

## Sessões

- O modo **Pomodoro** alterna foco e pausas curtas e fecha cada ciclo com uma pausa longa. As durações padrão são 25, 5 e 15 minutos, com pausa longa após 4 sessões de foco.
- O modo **Sessão única** roda uma sessão de foco com duração própria (45 minutos por padrão), sem pausas.
- A janela mostra a fase (foco, pausa curta, pausa longa, cada uma com sua cor), o tempo restante dentro de um anel de progresso, a posição no ciclo e o total do dia.
- **Iniciar foco / Iniciar pausa**, **Pausar**, **Retomar**, **Cancelar sessão** (abandona a fase sem registrar nada) e **Concluir agora** (encerra a sessão de foco antes e registra o tempo realmente usado). Durante uma pausa, **Pular pausa** volta ao foco.
- Quando uma fase termina, a próxima espera por você, a menos que **Iniciar pausas automaticamente** ou **Iniciar o foco automaticamente após a pausa** esteja ligado.

Teclado: **Espaço** inicia ou pausa, **Ctrl+,** abre as definições, **Ctrl+H** o histórico, **Esc** volta, **Ctrl+W** oculta a janela e **Ctrl+Q** sai.

## Definições

As predefinições (Clássico 25/5/15, Estendido 50/10/30, Trabalho profundo 90/20/30) preenchem as durações, que continuam editáveis. As definições também têm as sessões antes da pausa longa, os inícios automáticos, a notificação ao fim de cada fase e os **sons da sessão**: um sino curto com volume próprio e o botão **Testar som**. Esses sons são independentes dos sons de alarme do [ARGVUS Clock](/pt/docs/components/argvus-clock/).

## Histórico

Cada sessão de foco concluída é registrada com início, fim e tempo usado; pausas e sessões canceladas não são registradas. A página de histórico mostra as sessões e os minutos de hoje, os totais e as sessões recentes. Registros com mais de 365 dias são descartados. **Limpar histórico** pede confirmação.

## Janela, segundo plano e suspensão

- Fechar a janela durante um ciclo apenas a oculta: a sessão continua e avisa quando a fase termina. Sem nada em andamento, fechar encerra a aplicação.
- Se o sistema for suspenso durante uma fase, ela é pausada no momento da suspensão e uma mensagem informa por quanto tempo o sistema ficou suspenso. O tempo suspenso não conta como foco.
- A sessão é salva a cada mudança e a cada 30 segundos. Se o ARGVUS Focus for fechado durante uma fase (logout, falha, **Ctrl+Q**), ela volta pausada nesse ponto na próxima abertura; a aplicação nunca finge que o timer continuou enquanto não podia avisar.
- O tempo é medido no relógio de boot do sistema, então mudar a hora ou o fuso não encurta nem alonga uma fase.

## Caminhos

| Caminho | Conteúdo |
| --- | --- |
| `$XDG_CONFIG_HOME/argvus/data/focus/settings.json` | Definições |
| `$XDG_DATA_HOME/argvus/focus/history.json` | Sessões concluídas |
| `$XDG_STATE_HOME/argvus/focus/session.json` | Checkpoint da sessão atual |
| `/usr/share/argvus/sounds/argvus-bell.oga` | Sino da sessão |

Os ficheiros são gravados de forma atômica. Um ficheiro que não pode ser lido é renomeado para `<nome>.corrupt-<hora>` e os padrões são usados; uma mensagem diz para onde ele foi.

As cores seguem o tema e a cor de destaque ativos do ARGVUS (consumidor de tema `time`). Os textos vêm dos domínios de tradução `focus` e `time`.

O calendário da taskbar, ARGVUS Focus, ARGVUS Clock e Control Panel são exclusivos entre si: abrir um fecha os demais.

Os textos das aplicações seguem Applications Font em Control Center → Appearance → Desktop Style → Fonts. As aplicações GTK herdam gtk-font-name; os tamanhos específicos de números e títulos são mantidos. O lançador lê apps_family gerado e acompanha alterações.

## Pré-visualização na barra de tarefas

Focus, Clock e Calendar estão integrados na Taskbar por predefinição. Passe o ponteiro sobre a hora para abrir o Clock. Os painéis seguem o tema da barra e as preferências da aplicação. Os comandos sem coordenadas usam o monitor ativo. Se a ligação falhar, é utilizada a janela GTK. A janela GTK não tem as funções descritas abaixo.

O painel de Focus integrado tem também:

- **+5 min** prolonga a fase em curso ou em pausa em 5 minutos. Uma fase não pode ultrapassar a duração máxima.
- O cartão **Últimos 7 dias** mostra os minutos de foco por dia, o progresso do objetivo diário e a sequência. A sequência é o número de dias seguidos com pelo menos uma sessão. Hoje, sem sessão ainda, não interrompe a sequência.
- O objetivo diário define-se na página Definições do painel: de 0 a 12 sessões, por omissão 4. Com 0 fica desligado. É guardado como `daily_goal` em `settings.json`.
