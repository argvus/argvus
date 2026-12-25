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

O greeter não autentica utilizadores. A autenticação é feita pelo greetd através do PAM. O
lançador abre o greeter com `argvus tui-terminal`, então o greeter não precisa de um
programa de terminal separado.

Os ficheiros de configuração do greeter são instalados em `/etc/argvus`. Use
`argvus greeter-setup --help` para ver as opções de configuração que o pacote oferece. `--enable` e `--now` reinstalam `/etc/greetd/config.toml`, mas mantêm uma secção `[initial_session]` existente (o início de sessão automático definido em **System Administration > Users & Groups > Users**) e apresentam `Kept automatic login from the previous greetd config`.
Para o fluxo de login, consulte [Sessões](/docs/user-guide/sessions/).

As sessões são detetadas em `/usr/share/wayland-sessions` e `/usr/share/xsessions`. As sessões X11 só aparecem quando `startx` (pacote `xorg-xinit`) e `Xorg` (pacote `xorg-server`) estão ambos instalados, e são iniciadas através de `startx`. Os diretórios e entradas de sessão que não podem ser lidos são ignorados e registados, pelo que um ficheiro `.desktop` com defeito não oculta os restantes. `XDG_CURRENT_DESKTOP` recebe todos os `DesktopNames` da sessão unidos por `:`, e `XDG_SESSION_DESKTOP` recebe o primeiro.

O valor `default` na secção `[session]` de `greeter.toml` seleciona exatamente uma sessão: primeiro pelo id (o nome do ficheiro `.desktop`), depois pelo nome e, por fim, pelo `DesktopNames`. Por exemplo, `default = "hyprland"` seleciona o Hyprland simples, e não o ARGVUS. Se `default` for `argvus` e a sessão ARGVUS não estiver instalada, é selecionada outra sessão Hyprland.

Um `greeter.toml` inválido ou ilegível não impede o início de sessão: o greeter usa os valores predefinidos e mostra um aviso na linha de estado. Os catálogos de tradução em falta recorrem ao inglês incorporado. Se o ecrã de início de sessão fechar inesperadamente, é reaberto. Após cinco falhas consecutivas, o compositor do greeter termina e o greetd volta a iniciar o greeter; um ecrã de início de sessão que esteve ativo pelo menos 60 segundos reinicia a contagem.

O socket de handoff do login autoriza cada cliente pelas credenciais fornecidas pelo kernel. Apenas root, o dono do helper e a conta autenticada pelo greetd podem enviar comandos de controle. Outras contas locais são recusadas, embora o socket permita conexões entre utilizadores. Um quadro DRM preparado permanece vinculado ao descritor original; o helper aguarda esse descritor antes de assumir o ecrã.

Quando o campo de autenticação está focado, caracteres imprimíveis (incluindo `j` e `k`) entram na resposta. Tab e Shift-Tab movem o foco; Backspace remove o último caractere. Isso se aplica a prompts secretos e não secretos.

Esc apaga o texto escrito. Sem texto escrito, Esc cancela a tentativa de início de sessão em curso, mesmo enquanto o PAM ainda está a trabalhar, e move o foco para a lista de contas. Depois de a sessão começar a iniciar, a tentativa já não pode ser cancelada. Escolher outra conta ou outra sessão com uma tentativa aberta cancela essa tentativa, para que uma palavra-passe nunca seja enviada à conta selecionada anteriormente.

Ctrl+U limpa o campo de autenticação; as outras combinações com Ctrl, Alt ou Super não escrevem nada. As mensagens do PAM, como conta bloqueada e os minutos que faltam para desbloquear, continuam visíveis junto com o resultado da tentativa. Os erros comuns do PAM (conta bloqueada ou expirada, palavra-passe expirada, demasiadas tentativas e início de sessão não permitido) são traduzidos.

A lista de contas rola para manter a conta selecionada visível durante a navegação e o redimensionamento do terminal.
