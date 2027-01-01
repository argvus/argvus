---
title: ARGVUS Capture
description: Capturas de ecrã, gravação do ecrã, leitura de texto e de códigos QR, imagens afixadas e histórico de capturas, tudo a partir do teclado ou do rato.
---

O ARGVUS Capture tira imagens do ecrã e grava o ecrã. Também lê texto e códigos QR de uma imagem. Substitui o antigo script `hyprshot`. Funciona para uma região, uma janela, um monitor ou todos os monitores.

Abra-o com **Print**, ou execute:

```sh
argvus capture                 # open the overlay in Image mode
argvus capture image window    # take the focused window now
argvus capture video toggle    # start or pause the recording of the focused monitor
argvus capture text region     # select a region and read its text
argvus capture history --gui   # open the history as a window
```

A sobreposição cobre o ecrã. Escolha um modo e um âmbito e prima **Enter** ou faça duplo clique na seleção.

## Comandos

```text
argvus capture
argvus capture image [region|window|monitor|all] [--delay SECONDS] [--cursor] [--copy|--save|--annotate]
argvus capture video [toggle|stop|status] [region|window|monitor]
argvus capture text [region|window|monitor] [--lang LANGUAGE] [--stdout]
argvus capture history [--gui|--tui]
```

- `image` sem âmbito, ou com `region`, abre a sobreposição. Com `window`, `monitor` ou `all`, captura de imediato.
- `--delay` aceita `0`, `3`, `5` ou `10` segundos. Antes, é apresentada uma contagem decrescente.
- `--cursor` inclui o ponteiro na imagem.
- `--copy`, `--save` e `--annotate` escolhem a ação apenas para esta captura. Sem eles, uma captura imediata (`window`, `monitor` ou `all`) é guardada e copiada. Uma região na sobreposição usa a ação definida nas Preferências.
- `video toggle` sem âmbito grava o monitor em foco. `video region` abre a sobreposição no modo Vídeo. `video window` grava a janela em foco. `all` não está disponível para gravações.
- `video stop` para a gravação e guarda o ficheiro.
- `video status` imprime uma linha de estado. `video status --taskbar --follow` imprime uma linha JSON sempre que o estado muda. A barra de tarefas usa esta forma.
- `text` lê o texto da área escolhida. `--lang` aceita um código de idioma, por exemplo `por`. `--stdout` imprime o texto em vez de o mostrar.
- `history` lista as capturas. A interface segue a preferência definida em Aspeto. Veja [Histórico](#histórico).

`argvus capture --help` mostra a utilização.

## Atalhos de teclado

Os atalhos predefinidos estão listados em [Atalhos de teclado](/pt/docs/argvus-hyprland/keyboard-shortcuts/).

| Atalho | Ação |
| --- | --- |
| `Print` | Abrir o ARGVUS Capture |
| `SHIFT + Print` | Abrir o histórico de capturas (`argvus capture history`) |
| `SUPER + Print` | Capturar a janela em foco (sem necessidade de clique) |
| `SUPER + Shift + Print` | Capturar o monitor em foco |
| `SUPER + Ctrl + Print` | Ler texto (`argvus ocr`, veja [Texto e códigos QR](#texto-e-códigos-qr)) |
| `SUPER + G` | Iniciar, pausar ou retomar uma gravação do ecrã |
| `SUPER + Shift + G` | Parar e guardar a gravação |

## Teclas na sobreposição

Cada tecla funciona nos modos indicados. Uma tecla que não aparece para um modo não faz nada nele.

| Tecla | Ação | Modos |
| --- | --- | --- |
| `1` | Modo Imagem | Todos |
| `2` | Modo Vídeo | Todos |
| `3` | Modo Texto | Todos |
| `R` | Região | Todos |
| `W` | Janela | Todos |
| `M` | Monitor | Todos |
| `A` | Todos os monitores | Imagem |
| `D` | Atraso: alterna entre 0, 3, 5 e 10 segundos | Todos |
| `K` | Incluir o ponteiro | Imagem |
| `O` | Som do sistema na gravação | Vídeo |
| `N` | Microfone na gravação | Vídeo |
| `L` | Idioma do texto | Texto |
| `C` | Copiar a imagem | Imagem |
| `S` | Guardar e copiar a imagem | Imagem |
| `E` | Anotar | Imagem |
| `T` | Extrair o texto | Imagem |
| `Q` | Ler um código QR | Imagem, Texto |
| `P` | Afixar a imagem no ecrã | Imagem |
| `H` | Abrir o histórico | Todos |
| `?` ou `F1` | Mostrar a ajuda | Todos |
| `Esc` | Voltar | Todos |
| `Enter` | Executar a ação principal do modo | Todos |
| Setas | Mover a mira, a seleção ou o alvo | Todos |
| `Ctrl` + Setas | Mover um pixel | Todos |
| `Shift` + Setas | Redimensionar a seleção | Todos |
| `Espaço` | Definir o primeiro canto e depois o segundo | Todos |
| `Tab` | Próxima janela, monitor ou controlo | Todos |

As letras funcionam em maiúsculas ou minúsculas. Se **Depois de selecionar uma região** estiver em **Esperar pela tecla de uma ação**, prima uma das teclas de ação (`C`, `S`, `E`, `T`, `Q` ou `P`) depois de selecionar uma região. No modo Texto, `Enter` lê o texto. No modo Vídeo, `Enter` inicia a gravação.

## Rato

O rato faz o mesmo trabalho que o teclado.

- Mova o ponteiro para realçar uma janela ou um monitor.
- Arraste para selecionar uma região. Arraste dentro de uma seleção para a mover, ou arraste as margens para a redimensionar.
- Faça duplo clique para confirmar a área realçada.
- Faça clique com o botão direito para voltar.

## Imagens

- **Copiar** coloca a imagem na área de transferência.
- **Guardar e copiar** guarda um ficheiro PNG e copia-o. Se o ficheiro não puder ser guardado, a imagem fica na área de transferência e uma mensagem indica-o.
- **Anotar** guarda a imagem e abre-a no editor de anotações (`satty`). O ficheiro original não é alterado. A cópia anotada é guardada ao lado, com `- annotated` no nome.
- **Extrair texto** e **Ler código QR** são descritos mais abaixo.
- **Afixar** guarda a imagem e mostra-a numa pequena janela acima das outras janelas. Veja [Afixar](#afixar).
- **Atraso** espera antes da captura, com contagem decrescente. Voltar a iniciar o ARGVUS Capture durante a contagem cancela-a. Um clique na contagem também a cancela.

Cada imagem guardada é seguida de uma notificação. Oferece **Abrir**, **Abrir pasta** e **Anotar**.

## Gravação

- Premir `2` abre o modo Vídeo. Selecione uma região e prima **Enter**. Uma margem fina assinala a área gravada.
- **SUPER + G** grava o monitor em foco. Prima de novo para pausar, e outra vez para retomar.
- **SUPER + Shift + G** para a gravação e guarda o ficheiro. Segue-se uma notificação, com **Abrir** e **Abrir pasta**.
- As gravações são escritas com `gpu-screen-recorder`. Continuam a correr quando o comando que as iniciou termina.
- O som e o microfone são misturados numa única faixa de áudio. Active-os ou desative-os com `O` e `N` na sobreposição, ou nas Preferências.

**Limitação conhecida:** a gravação de uma janela regista o local onde a janela está. Não acompanha a janela quando esta é movida.

O indicador da barra de tarefas mostra o estado da gravação. A sua sugestão também indica quando o microfone está a ser gravado.

## Texto e códigos QR

- **Texto** requer o pacote opcional `argvus-assistive-tools` e pelo menos um idioma do Tesseract. Sem eles, a sobreposição mostra: "Install argvus-assistive-tools and a Tesseract language to extract text".
- Sem `--stdout`, o texto é mostrado pelo `argvus ocr`. Com `--stdout`, é impresso.
- Prima `L` no modo Texto, ou use `--lang`, para escolher outro idioma instalado numa única captura. O idioma guardado não muda.
- **SUPER + Ctrl + Print** executa `argvus ocr`. A seleção da região abre o ARGVUS Capture no modo Texto. O atalho só é criado quando as ferramentas de assistência estão instaladas.
- **Códigos QR:** `Q` lê os códigos da imagem. Os códigos são mostrados como texto numa janela. Nunca são abertos, porque um código pode conter qualquer endereço. Se nenhum código for encontrado, uma notificação indica-o.

## Afixar

Uma imagem afixada é uma janela normal com a sua própria classe. O Hyprland torna-a flutuante e afixada, por isso os atalhos habituais de janela também funcionam nela.

Na janela afixada:

| Tecla | Ação |
| --- | --- |
| Setas | Mover a imagem |
| `+` ou `-` | Aumentar ou diminuir |
| `C` | Copiar a imagem |
| `E` | Anotar a imagem |
| `Esc` ou `Q` | Fechar a janela afixada |

## Histórico

`argvus capture history` lista as imagens e as gravações das duas pastas, da mais recente para a mais antiga. Prima **SHIFT + Print** para o abrir. A interface define-se em Centro de Controlo → Aspeto → Estilo de aplicação → Interfaces das aplicações → **ARGVUS Capture**.

- **Gráfica** abre uma janela. Fica acima de todas as outras janelas e fecha quando um ficheiro é aberto.
- **Terminal** (predefinido) abre uma janela de terminal. Fica aberta após **Enter** ou **F**, e a aplicação abre como uma janela flutuante à frente dela.

O histórico lista todas as imagens e gravações que estão diretamente dentro das duas pastas de capturas. As subpastas e outras pastas não são listadas. Se uma preferência de pasta mudar, as capturas antigas continuam no disco, mas não são listadas.

As teclas são as mesmas nas duas interfaces:

| Tecla | Ação | Funciona para |
| --- | --- | --- |
| `Enter` | Abrir o ficheiro na aplicação predefinida para o seu tipo (visualizador de imagens ou leitor de vídeo, definido em Centro de Controlo → Aplicações Predefinidas) | Imagens e gravações |
| `F` | Abrir a respetiva pasta | Imagens e gravações |
| `C` | Copiar a imagem | Apenas imagens |
| `E` | Anotar a imagem | Apenas imagens |
| `P` | Afixar a imagem no ecrã | Apenas imagens |
| `Delete` | Mover o ficheiro para o lixo, após confirmação | Imagens e gravações |
| `/` | Pesquisar por nome ou data | Todos |
| `N` | Iniciar uma nova captura | Todos |
| `1` | Mostrar todas as capturas | Todos |
| `2` | Mostrar apenas imagens | Todos |
| `3` | Mostrar apenas gravações | Todos |
| `Esc` | Limpar primeiro a pesquisa; outro **Esc** fecha o histórico | Todos |

`C`, `E` e `P` não fazem nada para uma gravação, e o histórico mostra uma mensagem. **Delete** pede confirmação nas duas interfaces. Na janela, **Esc** cancela primeiro a confirmação. No terminal, as setas, `Page Up`, `Page Down`, `Home` e `End` percorrem a lista.

**/** inicia uma pesquisa. Pesquisa pelo nome ou pela data. Escreva um dia no formato `AAAA-MM-DD`; a hora não é pesquisada. Todas as palavras escritas têm de corresponder. Uma seta volta à lista e mantém a pesquisa.

**N** fecha primeiro o histórico e depois inicia uma nova captura. O histórico não aparece na imagem.

Os filtros, a pesquisa e as sugestões de teclas podem ser clicados nas duas interfaces. No terminal, um clique seleciona uma linha, um clique na linha selecionada abre-a, e a roda do rato move a seleção. Na janela, um duplo clique abre o ficheiro.

## Preferências

As preferências estão em **Centro de Controlo → Ferramentas e Diagnóstico → Capture**, ou execute `argvus control-center capture`. A página tem dois grupos: **Imagens** e **Gravações**. Cada alteração é guardada de imediato. São armazenadas na configuração em `/extensions/capture`.

| Rótulo na página | Chave guardada | Predefinição | Opções (valor guardado) |
| --- | --- | --- | --- |
| Depois de selecionar uma região | `region_action` | Anotar | Anotar (`annotate`), Guardar e copiar (`save`), Copiar (`copy`), Esperar pela tecla de uma ação (`ask`) |
| Incluir o ponteiro nas imagens | `show_cursor` | Desativado | Ativado (`true`), Desativado (`false`) |
| Atraso | `delay` | Sem atraso | Sem atraso (`0`), 3, 5 ou 10 segundos (`3`, `5`, `10`) |
| Pasta das imagens | `image_directory` | Pasta Imagens → `Screenshots` | Caminho absoluto ou `~/...` |
| Taxa de fotogramas | `video_fps` | 60 | `30`, `60` |
| Formato do ficheiro | `video_format` | MKV | `mkv`, `mp4` |
| Gravar o som do sistema | `system_audio` | Ativado | `true`, `false` |
| Gravar o microfone | `microphone` | Quando não estiver silenciado | Quando não estiver silenciado (`auto`), Sempre (`on`), Nunca (`off`) |
| Pasta das gravações | `video_directory` | Pasta Vídeos → `Screen recordings` | Caminho absoluto ou `~/...` |

- **Quando não estiver silenciado** grava o microfone quando existe uma entrada predefinida e esta não está silenciada. **Sempre** grava-o quando existe uma entrada predefinida. **Nunca** não o grava.
- Uma preferência de pasta vazia ou relativa é ignorada, e usa-se a pasta predefinida.
- Um valor inválido volta à predefinição. As restantes preferências continuam a aplicar-se.
- Uma preferência de pasta altera apenas o local dos novos ficheiros. Os ficheiros existentes não são movidos.

## Ficheiros e pastas

Sem pasta escolhida, os ficheiros vão para as pastas de utilizador XDG:

| Tipo | Pasta (nome em inglês) | Nome do ficheiro |
| --- | --- | --- |
| Imagem | `Pictures/Screenshots` | `Screenshot 2026-12-26_13-00-00.png` |
| Imagem anotada | Mesma pasta | `Screenshot 2026-12-26_13-00-00 - annotated.png` |
| Gravação | `Videos/Screen recordings` | `Screen recording 2026-12-26_13-00-00.mkv` (ou `.mp4`) |

- Os nomes das pastas vêm das traduções e aqui são mostrados em inglês. Quando uma pasta não existe, é criada.
- Um ficheiro nunca é substituído. Um nome já utilizado recebe um número, por exemplo `Screenshot 2026-12-26_13-00-00 (2).png`.
- O ficheiro só aparece quando está completo.
- O estado da gravação fica na cache, em `$XDG_CACHE_HOME/argvus/hypr` (ou `~/.cache/argvus/hypr`). A barra de tarefas lê-o. Não edite estes ficheiros.

## Compatibilidade com hypr-screenshot

O `argvus hypr-screenshot` continua a funcionar. Chama o `argvus capture`:

| Opção antiga | Agora |
| --- | --- |
| `--image-region` | `argvus capture image region` |
| `--image-window` | `argvus capture image window` |
| `--image-full` | `argvus capture image monitor` |
| `--video-full` | `argvus capture video toggle` |
| `--video-full-stop` | `argvus capture video stop` |
| `--video-full-status` | `argvus capture video status` |
| `status --taskbar --follow` | `argvus capture video status --taskbar --follow` |

Uma cópia de `hypr-screenshot.sh` na sua configuração de utilizador substitui apenas esta rota. Os atalhos predefinidos e a barra de tarefas não usam essa cópia. Chamam diretamente o `argvus capture`.

## Pacotes

O ARGVUS Capture usa estes programas:

- `grim` tira as imagens.
- `satty` edita as anotações.
- `gpu-screen-recorder` grava o ecrã.
- `wl-clipboard` (`wl-copy`) preenche a área de transferência.
- `xdg-user-dirs` fornece as pastas das imagens e das gravações.
- `libnotify` (`notify-send`) mostra as notificações.
- `libpulse` (`pactl`) verifica o microfone.

O pacote `argvus` depende de `grim`, `satty`, `gpu-screen-recorder`, `xdg-user-dirs`, `libnotify` e `libpulse`. O pacote `argvus-desktop` depende de `wl-clipboard`. O `argvus-assistive-tools` é opcional e só é necessário para a leitura de texto.

## Resolução de problemas

- **A sobreposição não abre, ou mostra um erro sobre o layer shell.** O ARGVUS Capture precisa de um compositor com suporte a layer-shell. O Hyprland oferece esse suporte.
- **Nenhuma imagem é tirada.** Verifique se o `grim` está instalado e se o Hyprland está em execução.
- **Anotar não faz nada.** Verifique se o `satty` está instalado.
- **A leitura de texto pede para instalar o argvus-assistive-tools.** Instale o pacote opcional e um idioma do Tesseract. Depois execute `argvus ocr languages` para listar os idiomas instalados.
- **Uma gravação não começa.** O gravador tem de abrir o seu ficheiro em 10 segundos. Se o ecrã for desenhado pelo processador (renderização por software, como `llvmpipe`), o ARGVUS indica que a gravação precisa de uma GPU. É típico de uma máquina virtual sem aceleração 3D: ative a aceleração 3D nas definições da máquina virtual. Verifique se o `gpu-screen-recorder` está instalado e execute `argvus capture video status` para ver o estado.
- **Uma gravação indica que não foi guardada.** Verifique o espaço livre da pasta. Parar uma gravação longa pode demorar até dois minutos.
- **O microfone não é gravado.** Verifique **Gravar o microfone** nas Preferências. Com **Quando não estiver silenciado**, a entrada predefinida tem de existir e não estar silenciada. Verifique a sugestão da barra de tarefas.
- **Uma imagem afixada não fecha.** Clique na janela afixada e prima **Esc** ou **Q**.
- **Uma preferência não se aplica.** O valor pode ser inválido. Um valor inválido volta à predefinição. Defina a preferência novamente no Centro de Controlo.

## Relacionado

- [Atalhos de teclado](/pt/docs/argvus-hyprland/keyboard-shortcuts/)
- [Barra de tarefas](/pt/docs/argvus-shell/taskbar/)
- [Linha de comandos](/pt/docs/reference/command-line/)
- [Centro de Controlo](/pt/docs/components/argvus-control-center/)
