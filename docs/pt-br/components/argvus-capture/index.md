---
title: ARGVUS Capture
description: Capturas de tela, gravação de tela, leitura de texto e códigos QR, imagens fixadas e histórico de capturas, tudo pelo teclado ou pelo mouse.
---

O ARGVUS Capture tira fotos da tela e grava a tela. Ele também lê texto e códigos QR de uma imagem. Substitui o antigo script `hyprshot`. Funciona para uma região, uma janela, um monitor ou todos os monitores.

Abra-o com **Print**, ou execute:

```sh
argvus capture                 # open the overlay in Image mode
argvus capture image window    # take the focused window now
argvus capture video toggle    # start or pause the recording of the focused monitor
argvus capture text region     # select a region and read its text
argvus capture history --gui   # open the history as a window
```

A sobreposição cobre a tela. Escolha um modo e um escopo e pressione **Enter** ou clique duas vezes na seleção.

## Comandos

```text
argvus capture
argvus capture image [region|window|monitor|all] [--delay SECONDS] [--cursor] [--copy|--save|--annotate]
argvus capture video [toggle|stop|status] [region|window|monitor]
argvus capture text [region|window|monitor] [--lang LANGUAGE] [--stdout]
argvus capture history [--gui|--tui]
```

- `image` sem escopo, ou com `region`, abre a sobreposição. Com `window`, `monitor` ou `all`, captura na hora.
- `--delay` aceita `0`, `3`, `5` ou `10` segundos. Antes, é exibida uma contagem regressiva.
- `--cursor` inclui o ponteiro na imagem.
- `--copy`, `--save` e `--annotate` escolhem a ação apenas para esta captura. Sem eles, uma captura imediata (`window`, `monitor` ou `all`) é salva e copiada. Uma região na sobreposição usa a ação definida nas Preferências.
- `video toggle` sem escopo grava o monitor em foco. `video region` abre a sobreposição no modo Vídeo. `video window` grava a janela em foco. `all` não está disponível para gravações.
- `video stop` para a gravação e salva o arquivo.
- `video status` imprime uma linha de status. `video status --taskbar --follow` imprime uma linha JSON cada vez que o status muda. A taskbar usa esta forma.
- `text` lê o texto da área escolhida. `--lang` aceita um código de idioma, por exemplo `por`. `--stdout` imprime o texto em vez de mostrá-lo.
- `history` lista as capturas. A interface segue a preferência definida em Aparência. Veja [Histórico](#histórico).

`argvus capture --help` mostra o uso.

## Atalhos de teclado

Os atalhos padrão estão listados em [Atalhos de teclado](/pt/docs/argvus-hyprland/keyboard-shortcuts/).

| Atalho | Ação |
| --- | --- |
| `Print` | Abrir o ARGVUS Capture |
| `SHIFT + Print` | Abrir o histórico de capturas (`argvus capture history`) |
| `SUPER + Print` | Capturar a janela em foco (sem precisar de clique) |
| `SUPER + Shift + Print` | Capturar o monitor em foco |
| `SUPER + Ctrl + Print` | Ler texto (`argvus ocr`, veja [Texto e códigos QR](#texto-e-códigos-qr)) |
| `SUPER + G` | Iniciar, pausar ou retomar uma gravação de tela |
| `SUPER + Shift + G` | Parar e salvar a gravação |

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
| `S` | Salvar e copiar a imagem | Imagem |
| `E` | Anotar | Imagem |
| `T` | Extrair o texto | Imagem |
| `Q` | Ler um código QR | Imagem, Texto |
| `P` | Fixar a imagem na tela | Imagem |
| `H` | Abrir o histórico | Todos |
| `?` ou `F1` | Mostrar a ajuda | Todos |
| `Esc` | Voltar | Todos |
| `Enter` | Executar a ação principal do modo | Todos |
| Setas | Mover a mira, a seleção ou o alvo | Todos |
| `Ctrl` + Setas | Mover um pixel | Todos |
| `Shift` + Setas | Redimensionar a seleção | Todos |
| `Espaço` | Definir o primeiro canto e depois o segundo | Todos |
| `Tab` | Próxima janela, monitor ou controle | Todos |

As letras funcionam em maiúsculas ou minúsculas. Se **Depois de selecionar uma região** estiver em **Esperar a tecla de uma ação**, pressione uma das teclas de ação (`C`, `S`, `E`, `T`, `Q` ou `P`) depois de selecionar uma região. No modo Texto, `Enter` lê o texto. No modo Vídeo, `Enter` inicia a gravação.

## Mouse

O mouse faz o mesmo trabalho que o teclado.

- Mova o ponteiro para destacar uma janela ou um monitor.
- Arraste para selecionar uma região. Arraste dentro de uma seleção para movê-la, ou arraste as bordas para redimensioná-la.
- Clique duas vezes para confirmar a área destacada.
- Clique com o botão direito para voltar.

## Imagens

- **Copiar** coloca a imagem na área de transferência.
- **Salvar e copiar** salva um arquivo PNG e o copia. Se o arquivo não puder ser salvo, a imagem permanece na área de transferência e uma mensagem avisa.
- **Anotar** salva a imagem e a abre no editor de anotações (`satty`). O arquivo original não muda. A cópia anotada é salva ao lado, com `- annotated` no nome.
- **Extrair texto** e **Ler código QR** são descritos abaixo.
- **Fixar** salva a imagem e a mostra em uma janela pequena acima das outras janelas. Veja [Fixar](#fixar).
- **Atraso** espera antes da captura, com contagem regressiva. Iniciar o ARGVUS Capture de novo durante a contagem cancela a captura. Um clique na contagem também a cancela.

Cada imagem salva é seguida de uma notificação. Ela oferece **Abrir**, **Abrir pasta** e **Anotar**.

## Gravação

- Pressionar `2` abre o modo Vídeo. Selecione uma região e pressione **Enter**. Uma borda fina marca a área gravada.
- **SUPER + G** grava o monitor em foco. Pressione de novo para pausar, e outra vez para retomar.
- **SUPER + Shift + G** para a gravação e salva o arquivo. Uma notificação aparece, com **Abrir** e **Abrir pasta**.
- As gravações são feitas com `gpu-screen-recorder`. Elas continuam rodando quando o comando que as iniciou termina.
- Som e microfone são misturados em uma única faixa de áudio. Ative ou desative com `O` e `N` na sobreposição, ou nas Preferências.

**Limitação conhecida:** a gravação de uma janela registra o lugar onde a janela está. Ela não acompanha a janela quando ela é movida.

O indicador da taskbar mostra o estado da gravação. A dica dele também informa quando o microfone está sendo gravado.

## Texto e códigos QR

- **Texto** precisa do pacote opcional `argvus-assistive-tools` e de pelo menos um idioma do Tesseract. Sem eles, a sobreposição mostra: "Install argvus-assistive-tools and a Tesseract language to extract text".
- Sem `--stdout`, o texto é mostrado pelo `argvus ocr`. Com `--stdout`, ele é impresso.
- Pressione `L` no modo Texto, ou use `--lang`, para escolher outro idioma instalado em uma captura. O idioma salvo não muda.
- **SUPER + Ctrl + Print** executa `argvus ocr`. A seleção da região abre o ARGVUS Capture no modo Texto. O atalho só é criado quando as ferramentas de assistência estão instaladas.
- **Códigos QR:** `Q` lê os códigos da imagem. Os códigos são mostrados como texto em uma janela. Eles nunca são abertos, porque um código pode conter qualquer endereço. Se nenhum código for encontrado, uma notificação avisa.

## Fixar

Uma imagem fixada é uma janela normal com a própria classe. O Hyprland a deixa flutuante e fixada, então os atalhos comuns de janela também funcionam nela.

Na janela fixada:

| Tecla | Ação |
| --- | --- |
| Setas | Mover a imagem |
| `+` ou `-` | Aumentar ou diminuir |
| `C` | Copiar a imagem |
| `E` | Anotar a imagem |
| `Esc` ou `Q` | Fechar a janela fixada |

## Histórico

`argvus capture history` lista as imagens e as gravações das duas pastas, da mais recente para a mais antiga. Pressione **SHIFT + Print** para abri-lo. A interface é definida em Central de Controle → Aparência → Estilo dos aplicativos → Interfaces dos aplicativos → **ARGVUS Capture**.

- **Gráfica** abre uma janela. Ela fica acima de todas as outras janelas e fecha quando um arquivo é aberto.
- **Terminal** (padrão) abre uma janela de terminal. Ela continua aberta após **Enter** ou **F**, e o aplicativo abre como uma janela flutuante na frente dela.

O histórico lista todas as imagens e gravações que estão diretamente dentro das duas pastas de capturas. Subpastas e outras pastas não são listadas. Se uma preferência de pasta mudar, as capturas antigas continuam no disco, mas não são listadas.

As teclas são as mesmas nas duas interfaces:

| Tecla | Ação | Funciona para |
| --- | --- | --- |
| `Enter` | Abrir o arquivo no aplicativo padrão do seu tipo (visualizador de imagens ou player de vídeo, definido em Central de Controle → Aplicativos padrão) | Imagens e gravações |
| `F` | Abrir a pasta dele | Imagens e gravações |
| `C` | Copiar a imagem | Somente imagens |
| `E` | Anotar a imagem | Somente imagens |
| `P` | Fixar a imagem na tela | Somente imagens |
| `Delete` | Mover o arquivo para a lixeira, após confirmação | Imagens e gravações |
| `/` | Pesquisar por nome ou data | Todos |
| `N` | Iniciar uma nova captura | Todos |
| `1` | Mostrar todas as capturas | Todos |
| `2` | Mostrar somente imagens | Todos |
| `3` | Mostrar somente gravações | Todos |
| `Esc` | Limpar a pesquisa primeiro; outro **Esc** fecha o histórico | Todos |

`C`, `E` e `P` não fazem nada para uma gravação, e o histórico mostra uma mensagem. **Delete** pede confirmação nas duas interfaces. Na janela, **Esc** cancela primeiro a confirmação. No terminal, as setas, `Page Up`, `Page Down`, `Home` e `End` percorrem a lista.

**/** inicia uma pesquisa. Ela procura pelo nome ou pela data. Digite um dia no formato `AAAA-MM-DD`; o horário não é pesquisado. Todas as palavras digitadas precisam corresponder. Uma seta volta para a lista e mantém a pesquisa.

**N** fecha primeiro o histórico e depois inicia uma nova captura. O histórico não aparece na imagem.

Os filtros, a pesquisa e as dicas de teclas podem ser clicados nas duas interfaces. No terminal, um clique seleciona uma linha, um clique na linha selecionada a abre, e a roda do mouse move a seleção. Na janela, um clique duplo abre o arquivo.

## Preferências

As preferências ficam em **Central de Controle → Ferramentas e diagnóstico → Capture**, ou execute `argvus control-center capture`. A página tem dois grupos: **Imagens** e **Gravações**. Cada alteração é salva na hora. Elas são armazenadas na configuração em `/extensions/capture`.

| Rótulo na página | Chave salva | Padrão | Opções (valor salvo) |
| --- | --- | --- | --- |
| Depois de selecionar uma região | `region_action` | Anotar | Anotar (`annotate`), Salvar e copiar (`save`), Copiar (`copy`), Esperar a tecla de uma ação (`ask`) |
| Incluir o ponteiro nas imagens | `show_cursor` | Desativado | Ativado (`true`), Desativado (`false`) |
| Atraso | `delay` | Sem atraso | Sem atraso (`0`), 3, 5 ou 10 segundos (`3`, `5`, `10`) |
| Pasta das imagens | `image_directory` | Pasta Imagens → `Screenshots` | Caminho absoluto ou `~/...` |
| Taxa de quadros | `video_fps` | 60 | `30`, `60` |
| Formato do arquivo | `video_format` | MKV | `mkv`, `mp4` |
| Gravar o som do sistema | `system_audio` | Ativado | `true`, `false` |
| Gravar o microfone | `microphone` | Quando não estiver mudo | Quando não estiver mudo (`auto`), Sempre (`on`), Nunca (`off`) |
| Pasta das gravações | `video_directory` | Pasta Vídeos → `Screen recordings` | Caminho absoluto ou `~/...` |

- **Quando não estiver mudo** grava o microfone quando existe uma entrada padrão e ela não está mutada. **Sempre** grava quando existe uma entrada padrão. **Nunca** não grava.
- Uma preferência de pasta vazia ou relativa é ignorada, e a pasta padrão é usada.
- Um valor inválido volta ao padrão. As outras preferências continuam valendo.
- Uma preferência de pasta muda apenas onde os novos arquivos são salvos. Os arquivos existentes não são movidos.

## Arquivos e pastas

Sem pasta escolhida, os arquivos vão para as pastas de usuário XDG:

| Tipo | Pasta (nome em inglês) | Nome do arquivo |
| --- | --- | --- |
| Imagem | `Pictures/Screenshots` | `Screenshot 2026-12-26_13-00-00.png` |
| Imagem anotada | Mesma pasta | `Screenshot 2026-12-26_13-00-00 - annotated.png` |
| Gravação | `Videos/Screen recordings` | `Screen recording 2026-12-26_13-00-00.mkv` (ou `.mp4`) |

- Os nomes das pastas vêm das traduções e aqui são mostrados em inglês. Quando uma pasta não existe, ela é criada.
- Um arquivo nunca é substituído. Um nome já usado recebe um número, por exemplo `Screenshot 2026-12-26_13-00-00 (2).png`.
- O arquivo só aparece quando está completo.
- O estado da gravação fica no cache, em `$XDG_CACHE_HOME/argvus/hypr` (ou `~/.cache/argvus/hypr`). A taskbar o lê. Não edite esses arquivos.

## Compatibilidade com hypr-screenshot

O `argvus hypr-screenshot` continua funcionando. Ele chama o `argvus capture`:

| Opção antiga | Agora |
| --- | --- |
| `--image-region` | `argvus capture image region` |
| `--image-window` | `argvus capture image window` |
| `--image-full` | `argvus capture image monitor` |
| `--video-full` | `argvus capture video toggle` |
| `--video-full-stop` | `argvus capture video stop` |
| `--video-full-status` | `argvus capture video status` |
| `status --taskbar --follow` | `argvus capture video status --taskbar --follow` |

Uma cópia de `hypr-screenshot.sh` na sua configuração de usuário substitui só essa rota. Os atalhos padrão e a taskbar não usam essa cópia. Eles chamam `argvus capture` diretamente.

## Pacotes

O ARGVUS Capture usa estes programas:

- `grim` tira as imagens.
- `satty` edita as anotações.
- `gpu-screen-recorder` grava a tela.
- `wl-clipboard` (`wl-copy`) preenche a área de transferência.
- `xdg-user-dirs` fornece as pastas de imagens e gravações.
- `libnotify` (`notify-send`) mostra as notificações.
- `libpulse` (`pactl`) verifica o microfone.

O pacote `argvus` depende de `grim`, `satty`, `gpu-screen-recorder`, `xdg-user-dirs`, `libnotify` e `libpulse`. O pacote `argvus-desktop` depende de `wl-clipboard`. O `argvus-assistive-tools` é opcional e só é necessário para a leitura de texto.

## Solução de problemas

- **A sobreposição não abre, ou mostra um erro sobre o layer shell.** O ARGVUS Capture precisa de um compositor com suporte a layer-shell. O Hyprland oferece esse suporte.
- **Nenhuma imagem é tirada.** Verifique se o `grim` está instalado e se o Hyprland está em execução.
- **Anotar não faz nada.** Verifique se o `satty` está instalado.
- **A leitura de texto pede para instalar o argvus-assistive-tools.** Instale o pacote opcional e um idioma do Tesseract. Depois execute `argvus ocr languages` para listar os idiomas instalados.
- **Uma gravação não começa.** O gravador precisa abrir o arquivo em até 10 segundos. Se a tela for desenhada pelo processador (renderização por software, como `llvmpipe`), o ARGVUS informa que a gravação precisa de uma GPU. Isso é típico de uma máquina virtual sem aceleração 3D: ative a aceleração 3D nas configurações da máquina virtual. Verifique se o `gpu-screen-recorder` está instalado e execute `argvus capture video status` para ver o estado.
- **Uma gravação diz que não foi salva.** Verifique o espaço livre da pasta. Parar uma gravação longa pode levar até dois minutos.
- **O microfone não é gravado.** Verifique **Gravar o microfone** nas Preferências. Com **Quando não estiver mudo**, a entrada padrão precisa existir e não estar mutada. Verifique a dica da taskbar.
- **Uma imagem fixada não fecha.** Clique na janela fixada e pressione **Esc** ou **Q**.
- **Uma preferência não é aplicada.** O valor pode ser inválido. Um valor inválido volta ao padrão. Defina a preferência de novo na Central de Controle.

## Relacionado

- [Atalhos de teclado](/pt/docs/argvus-hyprland/keyboard-shortcuts/)
- [Taskbar](/pt/docs/argvus-shell/taskbar/)
- [Linha de comando](/pt/docs/reference/command-line/)
- [Central de Controle](/pt/docs/components/argvus-control-center/)
