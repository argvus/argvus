---
title:
description: Abra o terminal e os perfis de aplicativos TUI.
---

```sh
argvus --terminal
```

`argvus terminal` (um subcomando do `argvus`) fornece a integração e a configuração Kitty. `argvus-app-profiles` fornece perfis para Superfile e Yazi; ele não fornece o dispatcher `argvus`.

O `argvus-config` projeta o tema em `data/generated/terminal/`, e `argvus --yazi` e `argvus --spf` leem sua configuração das árvores projetadas `data/generated/yazi/` e `data/generated/superfile/`, em vez de cópias materializadas na sua pasta pessoal. Um override nativo completo no diretório de configuração do próprio aplicativo ainda tem precedência, então você pode substituir a árvore projetada pela sua configuração.

As trocas de tema regeneram os arquivos derivados do Kitty em `$XDG_CACHE_HOME/argvus/argvus-terminal`. O gerador serializa as atualizações e substitui cada arquivo atomicamente. Se o terminal ainda não abrir, confira o tema ativo e regenere o cache com:

```sh
argvus config get /appearance/theme --raw
argvus terminal --apply
argvus terminal --print-config
```

O terminal lê primeiro o tema e o acento gerenciados em
`$XDG_CONFIG_HOME/argvus/config.json`. Os arquivos legados `.active-theme` e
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
terminal normal mantém suas abas e configurações.

Quando LANG está ausente no ambiente do launcher, `argvus terminal` fornece o locale pessoal de `$XDG_CONFIG_HOME/locale.conf` (inglês por padrão) antes de o Kitty inicializar a composição do teclado. Variáveis de locale existentes são preservadas. Reinicie o Kitty após atualizar: exportar LANG no shell existente não reinicializa a tabela de composição do Kitty.

LC_ALL e LC_CTYPE vazios, herdados da inicialização da sessão, são removidos do ambiente do processo Kitty. Caso contrário, o Kitty trata o locale vazio como explícito e não carrega sua tabela de composição, mesmo com LANG válido. Valores não vazios são preservados. Isso também atende perfis novos e exige reabrir o Kitty após atualizar o launcher. A mesma regra vale para as janelas abertas por `argvus tui-terminal` (aplicativos TUI e a moldura dos agentes de IA) e para o Analisador de uso de disco.

`SUPER + Q` e o × da barra de título seguem a mesma regra. Os aplicativos TUI do ARGVUS, como Control Center, Password Generator, System Monitor, os pop-ups de monitor da barra de tarefas, Snake, Disk Usage Analyzer e cada janela aberta com o perfil `tui-app`, fecham imediatamente, sem a confirmação do Kitty. Terminais comuns, SSH, `argvus keys`, o TUI de Git, agentes de IA e os gerenciadores de arquivos de terminal (Yazi e Superfile) continuam pedindo confirmação enquanto algo estiver em execução, para que uma cópia em andamento não seja interrompida. O launcher passa a opção `confirm_os_window_close=0` por execução apenas para essas janelas dedicadas; ela não é gravada no perfil compartilhado do terminal. `Esc` não mudou: volta ou cancela um nível e fecha a janela na primeira tela.

Janelas de aplicativos abertas pelo ARGVUS no Kitty com o perfil padrão, o de monitor da Taskbar ou o do Password Generator usam no máximo 10% de transparência no fundo para manter o texto legível sobre conteúdo claro ou escuro. Isso inclui o System Monitor, o Password Generator e as janelas próprias do Superfile e do Yazi. O blur segue as configurações existentes. Reabra a janela para aplicar o limite.

Em Floating Windows, o × da barra de título do ARGVUS fecha imediatamente janelas gerenciadas do Kitty que contenham apenas shells ociosos ou aplicativos reconhecidos do ARGVUS. O Kitty pede confirmação se houver um agente de IA, gerenciador de pacotes ou outro comando ativo desconhecido, inclusive em outra aba, divisão ou em segundo plano. Reabra o Kitty após atualizar. Se a integração não conseguir identificar a janela, o Kitty usa sua política de fechamento habitual.
