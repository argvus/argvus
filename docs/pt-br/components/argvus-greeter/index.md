---
title: Saudação
description: O greeter de login que o greetd inicia, distribuído no pacote argvus.
---

`argvus-greeter` é o greeter de login do greetd. É uma interface de terminal, operada
pelo teclado, que descobre as sessões Wayland instaladas, mostra as contas com os
avatares e aplica o tema ARGVUS ativo para a conta selecionada.

É parte do pacote `argvus`, o único pacote do desktop. O código-fonte fica em
`crates/argvus-greeter` do repositório `argvus`, como membro do workspace Cargo raiz, e é
compilado junto com o restante do `argvus`.

O greeter não autentica usuários. A autenticação é feita pelo greetd através do PAM. O
lançador abre o greeter com `argvus tui-terminal`, então o greeter não precisa de um
programa de terminal separado.

Os arquivos de configuração do greeter são instalados em `/etc/argvus`. Use
`argvus greeter-setup --help` para ver as opções de configuração que o pacote oferece. `--enable` e `--now` reinstalam `/etc/greetd/config.toml`, mas mantêm uma seção `[initial_session]` existente (o login automático definido em **System Administration > Users & Groups > Users**) e exibem `Kept automatic login from the previous greetd config`.
Para o fluxo de login, consulte [Sessões](/docs/user-guide/sessions/).

As sessões são descobertas em `/usr/share/wayland-sessions` e `/usr/share/xsessions`. As sessões X11 só aparecem quando `startx` (pacote `xorg-xinit`) e `Xorg` (pacote `xorg-server`) estão instalados, e são iniciadas por meio de `startx`. Diretórios e entradas de sessão que não podem ser lidos são ignorados e registrados, então um arquivo `.desktop` com defeito não esconde os outros. `XDG_CURRENT_DESKTOP` recebe todos os `DesktopNames` da sessão unidos por `:`, e `XDG_SESSION_DESKTOP` recebe o primeiro.

O valor `default` na seção `[session]` de `greeter.toml` seleciona exatamente uma sessão: primeiro pelo id (o nome do arquivo `.desktop`), depois pelo nome e, por fim, pelo `DesktopNames`. Por exemplo, `default = "hyprland"` seleciona o Hyprland comum, e não o ARGVUS. Se `default` for `argvus` e a sessão ARGVUS não estiver instalada, outra sessão Hyprland é selecionada.

Um `greeter.toml` inválido ou ilegível não impede o login: o greeter usa os padrões e mostra um aviso na linha de status. Catálogos de tradução ausentes voltam ao inglês embutido. Se a tela de login fechar inesperadamente, ela é reaberta. Depois de cinco falhas seguidas, o compositor do greeter termina e o greetd inicia o greeter novamente; uma tela de login que ficou ativa por pelo menos 60 segundos reinicia a contagem.

O socket de handoff do login autoriza cada cliente pelas credenciais fornecidas pelo kernel. Apenas root, o dono do helper e a conta autenticada pelo greetd podem enviar comandos de controle. Outras contas locais são recusadas, embora o socket permita conexões entre usuários. Um quadro DRM preparado é compartilhado com o descritor que adquire o master; o helper aguarda esse descritor antes de assumir a tela. O spinner é exibido em todos os monitores ativos.

Quando o campo de autenticação está focado, caracteres imprimíveis (incluindo `j` e `k`) entram na resposta. Tab e Shift-Tab movem o foco; Backspace remove o último caractere. Isso se aplica a prompts secretos e não secretos.

Esc apaga o texto digitado. Sem texto digitado, Esc cancela a tentativa de login em andamento, inclusive enquanto o PAM ainda trabalha, e move o foco para a lista de contas. Depois que a sessão começa a iniciar, a tentativa não pode mais ser cancelada. Escolher outra conta ou outra sessão com uma tentativa aberta cancela essa tentativa, para que uma senha nunca seja enviada à conta selecionada antes.

Ctrl+U limpa o campo de autenticação; as outras combinações com Ctrl, Alt ou Super não digitam nada. As mensagens do PAM, como conta bloqueada e os minutos restantes para desbloquear, continuam visíveis junto com o resultado da tentativa. Os erros comuns do PAM (conta bloqueada ou expirada, senha expirada, tentativas demais e login não permitido) são traduzidos.

Ao iniciar, a tela de login aplica ao compositor o teclado configurado no sistema. As configurações do teclado vêm primeiro dos valores `XKB*` de `/etc/vconsole.conf`, depois de `/etc/X11/xorg.conf.d/00-keyboard.conf` e, por fim, do `KEYMAP` de `/etc/vconsole.conf` convertido com `/usr/share/systemd/kbd-model-map`. Isso acontece apenas enquanto `/etc/argvus/hyprland-argvus-greeter.lua` ainda tiver `kb_layout = "us"` sem variante. Outro layout, ou uma variante definida ali, é mantido. Se nada estiver configurado no sistema ou a aplicação falhar, o layout permanece como está e o login continua. Para mudar o teclado do login, execute, por exemplo, `localectl set-x11-keymap br abnt2`; o novo teclado é usado na próxima vez que a tela de login iniciar.

O campo de senha mostra um ícone de teclado e o nome do layout ativo no canto inferior direito, por exemplo `Portuguese (Brazil)`. Com o Caps Lock ligado, o aviso "Caps Lock ativado" substitui o nome do layout ao lado do ícone. A indicação se atualiza em cerca de meio segundo. Se o compositor não informar nenhum teclado, nada é exibido.

A lista de contas rola para manter a conta selecionada visível durante a navegação e o redimensionamento do terminal.
