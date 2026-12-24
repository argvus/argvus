---
title: Calendário
description: Use o calendário da taskbar ARGVUS.
---

```sh
argvus --calendar
argvus taskbar-calendar toggle
argvus taskbar-calendar status
```

`argvus-taskbar-calendar` é o popup GTK4 com eventos locais, lembretes e importação/exportação ICS. O serviço é `argvus-taskbar-calendar.service`.

O calendário acompanha o tema ativo do ARGVUS, incluindo as variantes Sticky e Spaced. A mudança é aplicada pelo cache gerado do utilizador; use `argvus taskbar-calendar reload` se um popup já aberto precisar de atualização explícita.

Quando aberto pelo módulo de data da taskbar, o popup fica preso à borda da barra: abre abaixo da taskbar no topo e acima da taskbar na parte inferior, alinhado à borda direita do módulo de data. Execuções diretas sem geometria da taskbar usam o ponteiro ou o fallback do monitor.

## Comandos

```bash
argvus taskbar-calendar                 abre o calendário
argvus taskbar-calendar toggle          mostra ou oculta (o módulo de data da Taskbar usa isto)
argvus taskbar-calendar show | hide
argvus taskbar-calendar config          abre a configuração do sistema para edição (sudo)
argvus taskbar-calendar config-path    mostra o caminho da configuração
argvus taskbar-calendar reload
argvus taskbar-calendar import arquivo.ics
argvus taskbar-calendar export --output calendario.ics
argvus taskbar-calendar sync
argvus taskbar-calendar status
argvus taskbar-calendar service
```

## Eventos e lembretes

Os eventos começam desativados. Ative-os no popup em **Definições > Eventos**; a
escolha fica no diretório de estado e também ativa e inicia o
`argvus-taskbar-calendar.service`, que mostra os lembretes. Ao desativar, o serviço para.
- **+ EVENTO** (ou `n`) abre o editor no dia selecionado. Eventos podem ser criados e
  alterados a partir de hoje; um evento de um dia passado ainda pode ser aberto e excluído.
- Um evento novo começa às 09:00 e dura o tempo padrão definido nas Definições. Mudar a
  hora inicial mantém a duração; uma hora final menor que a inicial significa que o evento
  termina no dia seguinte.
- Todo evento mostra uma notificação com som no início, independentemente das caixas
  **Lembrete** e **Repetir**. Um evento salvo depois de começar (um evento de dia inteiro
  criado durante o dia, por exemplo) avisa em até 30 segundos.
- **Lembrete** acrescenta um aviso antecipado, o tempo escolhido antes do início (no início,
  se esse horário já passou).
- Num evento de dia inteiro o campo de hora vira **AVISAR ÀS**: o evento ocupa o dia todo e
  avisa nesse horário (00:00 avisa no começo do dia). O horário é mantido ao reabrir o evento.
- Em eventos de dia inteiro, **Repetir** avisa de novo no intervalo escolhido a partir desse
  horário.
- Editar um evento sem mudar o início não repete lembretes já mostrados.
- As notificações seguem o idioma do calendário (Definições > Idioma).
- Um dia mostra um ponto (`•`) quando há evento nele, incluindo todos os dias de um evento
  que atravessa a noite ou dura vários dias. Os dias seguem o fuso horário local.
- Eventos locais são removidos automaticamente 10 minutos depois de terminarem. Se um evento
  já terminou quando é salvo, ele permanece disponível por pelo menos 10 minutos após o salvamento.

Ficheiros `.ics` importados mantêm datas, fusos horários (`TZID`) e alarmes (`VALARM`).
Eventos importados também avisam no início, além dos próprios alarmes. Eventos recorrentes (`RRULE`) são
guardados e exportados, mas só a primeira ocorrência aparece e gera lembrete. Depois de uma atualização do pacote, o serviço de lembretes sai e o systemd inicia a versão
nova em até 30 segundos. `sync` apenas
informa os calendários remotos configurados; a sincronização CalDAV ainda não existe.

## Caminhos

- Configuração: `/etc/argvus/taskbar/calendar/config.toml` (válida para o sistema; um padrão é instalado pelo pacote).
- Estilos: `style.css` e `theme.css` no mesmo diretório; as cores do tema ativo do ARGVUS vêm do build do tema, pelo cache abaixo.
- Estado: `$XDG_STATE_HOME/argvus/taskbar/calendar/` (ou `~/.local/state/...`); a chave de eventos fica ali.
- Cache: `$XDG_CACHE_HOME/argvus-taskbar-calendar/` (ou `~/.cache/argvus-taskbar-calendar/`).

Os eventos são guardados em `$XDG_CONFIG_HOME/argvus/config/calendar-events.db` (`~/.config/argvus/config/calendar-events.db`). Se o ficheiro não existir, o calendário migra automaticamente a base de dados antiga. Faça a cópia de segurança e restaure toda a pasta `argvus/config/` com a janela fechada e o serviço de lembretes parado. Após restaurar numa instalação nova, volte a ativar Eventos nas definições do calendário. A limpeza habitual também remove os eventos locais expirados sem repetição deste ficheiro.

A cor de destaque é lida de `~/.config/argvus/data/.accent-color` e aplicada em tempo de execução,
por cima das cores do tema.

A seleção automática de idioma segue o `locale.conf` do utilizador, com inglês como padrão. Preferências explícitas de idioma do calendário continuam substituindo a seleção automática.

O calendário da taskbar, ARGVUS Focus, ARGVUS Clock e Control Panel são exclusivos entre si: abrir um fecha os demais.

Falhas de leitura do calendário são exibidas separadamente de uma agenda vazia. A abertura do banco, a consulta dos eventos do dia e a consulta dos indicadores mensais têm mensagens distintas. Selecione um dia novamente para tentar outra vez. Uma atualização com falha preserva dados já carregados apenas para o mesmo dia ou mês; resultados válidos da outra consulta continuam disponíveis.

## Catálogos compartilhados

A interface usa os catálogos de `argvus-i18n` nos dez idiomas. Os textos ficam em `resources/locales/<locale>/taskbar-calendar.json` no workspace principal e são instalados por `argvus`. O inglês é o fallback; novos idiomas não exigem dicionário bilíngue local.

Os textos das aplicações seguem Applications Font em Control Center → Appearance → Desktop Style → Fonts. As aplicações GTK herdam gtk-font-name; os tamanhos específicos de números e títulos são mantidos. O lançador lê apps_family gerado e acompanha alterações.

`appearance.font_family` → `gtk-font-name`.

## Morphing Tooltips

`argvus taskbar-calendar tooltip`

## Pré-visualização na barra de tarefas

Focus, Clock e Calendar estão integrados na Taskbar por predefinição. Passe o ponteiro sobre a hora para abrir o Clock. Os painéis seguem o tema da barra e as preferências da aplicação. Os comandos sem coordenadas usam o monitor ativo. Se a ligação falhar, é utilizada a janela GTK. A janela GTK não tem as funções descritas abaixo.

- Até três pontos sob um dia indicam quantos eventos tem.
- O cartão **Próximos 7 dias** lista os eventos posteriores ao dia selecionado. Clique num deles para ir ao seu dia.
- Eliminar um evento pede confirmação. **Cancelar** recebe primeiro o foco, e **Esc** cancela.

Passar o ponteiro sobre a data abre o calendário integrado; clicar na data alterna a sua apresentação. O painel fecha cinco segundos depois de o ponteiro sair do botão e do painel. No modo Sticky, os elementos têm cantos retos, exceto quando a definição global de arredondamento do Control Center ativa cantos arredondados.
