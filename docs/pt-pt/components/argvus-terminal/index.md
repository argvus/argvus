---
title:
description: Abra o terminal e os perfis de aplicações TUI.
---

```sh
argvus --terminal
```

`argvus terminal` (um subcomando do `argvus`) fornece a integração e a configuração Kitty. `argvus-app-profiles` fornece perfis para Superfile e Yazi; ele não fornece o dispatcher `argvus`.

O `argvus-config` projeta o tema em `data/generated/terminal/`, e `argvus --yazi` e `argvus --spf` leem sua configuração das árvores projetadas `data/generated/yazi/` e `data/generated/superfile/`, em vez de cópias materializadas na sua pasta pessoal. Um override nativo completo no diretório de configuração do próprio aplicação ainda tem precedência, então você pode substituir a árvore projetada pela sua configuração.

As trocas de tema regeneram os ficheiros derivados do Kitty em `$XDG_CACHE_HOME/argvus/argvus-terminal`. O gerador serializa as atualizações e substitui cada ficheiro atomicamente. Se o terminal ainda não abrir, confira o tema ativo e regenere o cache com:

```sh
argvus config get /appearance/theme --raw
argvus terminal --apply
argvus terminal --print-config
```

O terminal lê primeiro o tema e o acento gerenciados em
`$XDG_CONFIG_HOME/argvus/config.json`. Os ficheiros legados `.active-theme` e
`.accent-color` continuam como fallback para instalações antigas.

## Transparência e blur

Em **Control Center → Aparência → Terminal**, ajuste separadamente
**Transparência** e **Blur** de `0%` a `100%`. As alterações são aplicadas pelo
botão **Apply** e regeneram o perfil Kitty em
`$XDG_CACHE_HOME/argvus/argvus-terminal`; janelas Kitty existentes recebem a
atualização por reload da configuração.

`0%` de transparência deixa o fundo opaco e `100%` deixa o fundo totalmente
transparente. O blur usa o raio suportado pelo Kitty e só produz efeito quando
a janela tem transparência.

## Aviso de comando longo

Comandos que rodam por 30 segundos ou mais avisam quando terminam, desde que a
janela do terminal esteja sem foco. O aviso usa `notify_on_cmd_finish` do Kitty
com a integração de shell já ativa, então não é preciso alterar `~/.zshrc` ou
`~/.bashrc`. O limite de 30 segundos é fixo na configuração do Kitty.

## Modo App para TUI

O Control Center e os popups TUI da Taskbar usam `argvus tui-terminal` com um
perfil dedicado do Kitty. Ele herda o tema e a fonte ativos do ARGVUS, atribui
uma classe estável à janela e encerra com o processo filho, sem abrir um shell.
O Control Center oculta as abas e possui valores independentes de Transparência
e Blur; os popups de monitoramento e temperatura da taskbar usam uma barra
inferior com o título localizado `Pressione q para fechar`. O launcher aceita
`--title TÍTULO` para definir um título fixo para a janela e a aba do Kitty. O
terminal normal mantém suas abas e definições.

Quando LANG está ausente no ambiente do launcher, `argvus terminal` fornece o locale pessoal de `$XDG_CONFIG_HOME/locale.conf` (inglês por padrão) antes de o Kitty inicializar a composição do teclado. Variáveis de locale existentes são preservadas. Reinicie o Kitty após atualizar: exportar LANG no shell existente não reinicializa a tabela de composição do Kitty.

LC_ALL e LC_CTYPE vazios, herdados do arranque da sessão, são removidos do ambiente do processo Kitty. Caso contrário, o Kitty trata o locale vazio como explícito e não carrega sua tabela de composição, mesmo com LANG válido. Valores não vazios são preservados. Isso também atende perfis novos e exige reabrir o Kitty após atualizar o launcher. A mesma regra aplica-se às janelas abertas por `argvus tui-terminal` (aplicações TUI e a moldura dos agentes de IA) e ao analisador de utilização do disco.

`SUPER + Q` e o × da barra de título seguem a mesma regra. As aplicações TUI do ARGVUS, como o Control Center, o Gerador de Palavras-passe, o Monitor do Sistema, os pop-ups de monitorização da barra de tarefas, o Snake, o Analisador de Utilização do Disco e cada janela aberta com o perfil `tui-app`, fecham de imediato, sem a confirmação do Kitty. Os terminais normais, o SSH, `argvus keys`, o TUI de Git, os agentes de IA e os gestores de ficheiros de terminal (Yazi e Superfile) continuam a pedir confirmação enquanto algo está em execução, para que uma cópia em curso não seja interrompida. O lançador passa a opção `confirm_os_window_close=0` por execução apenas a essas janelas dedicadas; não é gravada no perfil partilhado do terminal. `Esc` não mudou: volta atrás ou cancela um nível e fecha a janela no primeiro ecrã.

As janelas de aplicações abertas pelo ARGVUS no Kitty com o perfil predefinido, o de monitor da Taskbar ou o do Password Generator usam no máximo 10% de transparência no fundo para manter o texto legível sobre conteúdo claro ou escuro. Isto inclui o System Monitor, o Password Generator e as janelas próprias do Superfile e do Yazi. O desfoque segue as definições existentes. Volte a abrir a janela para aplicar o limite.

Em Floating Windows, o × da barra de título do ARGVUS fecha imediatamente janelas geridas do Kitty que contenham apenas shells inativas ou aplicações reconhecidas do ARGVUS. O Kitty pede confirmação se estiver ativo um agente de IA, gestor de pacotes ou outro comando desconhecido, incluindo noutro separador, divisão ou em segundo plano. Reabra o Kitty após atualizar. Se a integração não identificar a janela, aplica-se a política habitual do Kitty.
