---
title: ARGVUS Capture
description: Capturas de pantalla, grabación de pantalla, lectura de texto y códigos QR, imágenes fijadas e historial de capturas, todo desde el teclado o el ratón.
---

ARGVUS Capture toma imágenes de la pantalla y graba la pantalla. También lee texto y códigos QR de una imagen. Reemplaza el script `hyprshot` anterior. Funciona para una región, una ventana, un monitor o todos los monitores.

Ábrelo con **Print**, o ejecuta:

```sh
argvus capture                 # open the overlay in Image mode
argvus capture image window    # take the focused window now
argvus capture video toggle    # start or pause the recording of the focused monitor
argvus capture text region     # select a region and read its text
argvus capture history --gui   # open the history as a window
```

La superposición cubre la pantalla. Elige un modo y un alcance, luego pulsa **Enter** o haz doble clic en la selección.

## Comandos

```text
argvus capture
argvus capture image [region|window|monitor|all] [--delay SECONDS] [--cursor] [--copy|--save|--annotate]
argvus capture video [toggle|stop|status] [region|window|monitor]
argvus capture text [region|window|monitor] [--lang LANGUAGE] [--stdout]
argvus capture history [--gui|--tui]
```

- `image` sin alcance, o con `region`, abre la superposición. Con `window`, `monitor` o `all`, captura de inmediato.
- `--delay` acepta `0`, `3`, `5` o `10` segundos. Antes se muestra una cuenta regresiva.
- `--cursor` incluye el puntero en la imagen.
- `--copy`, `--save` y `--annotate` eligen la acción solo para esta captura. Sin ellas, una captura inmediata (`window`, `monitor` o `all`) se guarda y se copia. Una región en la superposición usa la acción definida en Preferencias.
- `video toggle` sin alcance graba el monitor enfocado. `video region` abre la superposición en modo Video. `video window` graba la ventana enfocada. `all` no está disponible para grabaciones.
- `video stop` detiene la grabación y guarda el archivo.
- `video status` imprime una línea de estado. `video status --taskbar --follow` imprime una línea JSON cada vez que cambia el estado. La barra de tareas usa esta forma.
- `text` lee el texto del área elegida. `--lang` acepta un código de idioma, por ejemplo `por`. `--stdout` imprime el texto en lugar de mostrarlo.
- `history` lista las capturas. Su interfaz sigue la preferencia de Apariencia. Consulta [Historial](#historial).

`argvus capture --help` muestra el uso.

## Atajos de teclado

Los atajos predeterminados están listados en [Atajos de teclado](/docs/argvus-hyprland/keyboard-shortcuts/).

| Atajo | Acción |
| --- | --- |
| `Print` | Abrir ARGVUS Capture |
| `SHIFT + Print` | Abrir el historial de capturas (`argvus capture history`) |
| `SUPER + Print` | Capturar la ventana enfocada (sin necesidad de clic) |
| `SUPER + Shift + Print` | Capturar el monitor enfocado |
| `SUPER + Ctrl + Print` | Leer texto (`argvus ocr`, consulta [Texto y códigos QR](#texto-y-codigos-qr)) |
| `SUPER + G` | Iniciar, pausar o reanudar una grabación de pantalla |
| `SUPER + Shift + G` | Detener y guardar la grabación |

## Teclas en la superposición

Cada tecla funciona en los modos indicados. Una tecla que no aparece para un modo no hace nada en él.

| Tecla | Acción | Modos |
| --- | --- | --- |
| `1` | Modo Imagen | Todos |
| `2` | Modo Video | Todos |
| `3` | Modo Texto | Todos |
| `R` | Región | Todos |
| `W` | Ventana | Todos |
| `M` | Monitor | Todos |
| `A` | Todos los monitores | Imagen |
| `D` | Retraso: cambia entre 0, 3, 5 y 10 segundos | Todos |
| `K` | Incluir el puntero | Imagen |
| `O` | Sonido del sistema en la grabación | Video |
| `N` | Micrófono en la grabación | Video |
| `L` | Idioma para el texto | Texto |
| `C` | Copiar la imagen | Imagen |
| `S` | Guardar y copiar la imagen | Imagen |
| `E` | Anotar | Imagen |
| `T` | Extraer texto | Imagen |
| `Q` | Leer un código QR | Imagen, Texto |
| `P` | Fijar la imagen en la pantalla | Imagen |
| `H` | Abrir el historial | Todos |
| `?` o `F1` | Mostrar la ayuda | Todos |
| `Esc` | Volver | Todos |
| `Enter` | Ejecutar la acción principal del modo | Todos |
| Flechas | Mover la mira, la selección o el objetivo | Todos |
| `Ctrl` + Flechas | Mover un píxel | Todos |
| `Shift` + Flechas | Cambiar el tamaño de la selección | Todos |
| `Space` | Fijar la primera esquina, luego la segunda | Todos |
| `Tab` | Siguiente ventana, monitor o control | Todos |

Las letras funcionan en mayúsculas o minúsculas. Si **Después de seleccionar una región** está en **Esperar la tecla de una acción**, pulsa una de las teclas de acción (`C`, `S`, `E`, `T`, `Q` o `P`) después de seleccionar una región. En el modo Texto, `Enter` lee el texto. En el modo Video, `Enter` inicia la grabación.

## Ratón

El ratón hace el mismo trabajo que el teclado.

- Mueve el puntero para resaltar una ventana o un monitor.
- Arrastra para seleccionar una región. Arrastra dentro de una selección para moverla, o arrastra sus bordes para cambiar su tamaño.
- Haz doble clic para confirmar el área resaltada.
- Haz clic derecho para volver.

## Imágenes

- **Copiar** pone la imagen en el portapapeles.
- **Guardar y copiar** guarda un archivo PNG y lo copia. Si el archivo no se puede guardar, la imagen permanece en el portapapeles y un mensaje lo indica.
- **Anotar** guarda la imagen y la abre en el editor de anotaciones (`satty`). El archivo original no cambia. La copia anotada se guarda junto a él, con `- annotated` en su nombre.
- **Extraer texto** y **Leer código QR** se describen más abajo.
- **Fijar** guarda la imagen y la muestra en una ventana pequeña por encima de las demás ventanas. Consulta [Fijar](#fijar).
- **Retraso** espera antes de la captura, con una cuenta regresiva. Iniciar ARGVUS Capture de nuevo durante la cuenta regresiva la cancela. Un clic en la cuenta regresiva también la cancela.

Cada imagen guardada muestra una notificación. Ofrece **Abrir**, **Abrir carpeta** y **Anotar**.

## Grabación

- Pulsar `2` abre el modo Video. Selecciona una región y pulsa **Enter**. Un borde fino marca el área grabada.
- **SUPER + G** graba el monitor enfocado. Púlsalo de nuevo para pausar, y otra vez para reanudar.
- **SUPER + Shift + G** detiene la grabación y guarda el archivo. Aparece una notificación con **Abrir** y **Abrir carpeta**.
- Las grabaciones se escriben con `gpu-screen-recorder`. Siguen en marcha cuando termina el comando que las inició.
- El sonido y el micrófono se mezclan en una sola pista de audio. Actívalos o desactívalos con `O` y `N` en la superposición, o en Preferencias.

**Limitación conocida:** una grabación de ventana graba el lugar donde está la ventana. No sigue a la ventana cuando se mueve.

El indicador de la barra de tareas muestra el estado de la grabación. Su información emergente también indica cuando se graba el micrófono.

## Texto y códigos QR

- **Texto** necesita el paquete opcional `argvus-assistive-tools` y al menos un idioma de Tesseract. Sin ellos, la superposición muestra: "Install argvus-assistive-tools and a Tesseract language to extract text".
- Sin `--stdout`, el texto lo muestra `argvus ocr`. Con `--stdout`, se imprime.
- Pulsa `L` en el modo Texto, o usa `--lang`, para elegir otro idioma instalado en una sola captura. El idioma guardado no cambia.
- **SUPER + Ctrl + Print** ejecuta `argvus ocr`. La selección de la región abre ARGVUS Capture en modo Texto. El atajo solo se crea cuando las herramientas de asistencia están instaladas.
- **Códigos QR:** `Q` lee los códigos de la imagen. Los códigos se muestran como texto en una ventana. Nunca se abren, porque un código puede contener cualquier dirección. Si no se encuentra ningún código, una notificación lo indica.

## Fijar

Una imagen fijada es una ventana normal con su propia clase. Hyprland la deja flotante y fijada, así que los atajos habituales de ventanas también funcionan con ella.

En la ventana fijada:

| Tecla | Acción |
| --- | --- |
| Flechas | Mover la imagen |
| `+` o `-` | Hacerla más grande o más pequeña |
| `C` | Copiar la imagen |
| `E` | Anotar la imagen |
| `Esc` o `Q` | Cerrar la ventana fijada |

## Historial

`argvus capture history` lista las imágenes y las grabaciones de las dos carpetas, de la más reciente a la más antigua. Pulsa **SHIFT + Print** para abrirlo. Su interfaz se define en Centro de Control → Apariencia → Estilo de aplicación → Interfaces de aplicación → **ARGVUS Capture**.

- **Gráfica** abre una ventana. Se mantiene por encima de todas las demás ventanas y se cierra cuando se abre un archivo.
- **Terminal** (predeterminado) abre una ventana de terminal. Sigue abierta tras **Enter** o **F**, y la aplicación se abre como una ventana flotante delante de ella.

El historial lista todas las imágenes y grabaciones que están directamente dentro de las dos carpetas de capturas. Las subcarpetas y otras carpetas no se listan. Si cambia una preferencia de carpeta, las capturas anteriores siguen en el disco, pero no se listan.

Las teclas son las mismas en ambas interfaces:

| Tecla | Acción | Funciona para |
| --- | --- | --- |
| `Enter` | Abrir el archivo en la aplicación predeterminada de su tipo (visor de imágenes o reproductor de vídeo, definido en Centro de Control → Aplicaciones predeterminadas) | Imágenes y grabaciones |
| `F` | Abrir su carpeta | Imágenes y grabaciones |
| `C` | Copiar la imagen | Solo imágenes |
| `E` | Anotar la imagen | Solo imágenes |
| `P` | Fijar la imagen en la pantalla | Solo imágenes |
| `Delete` | Mover el archivo a la papelera, tras confirmar | Imágenes y grabaciones |
| `/` | Buscar por nombre o fecha | Todos |
| `N` | Iniciar una captura nueva | Todos |
| `1` | Mostrar todas las capturas | Todos |
| `2` | Mostrar solo imágenes | Todos |
| `3` | Mostrar solo grabaciones | Todos |
| `Esc` | Primero borra la búsqueda; otro **Esc** cierra el historial | Todos |

`C`, `E` y `P` no hacen nada para una grabación, y el historial muestra un mensaje. **Delete** pide confirmación en ambas interfaces. En la ventana, **Esc** cancela primero la confirmación. En la terminal, las flechas, `Page Up`, `Page Down`, `Home` y `End` se mueven por la lista.

**/** inicia una búsqueda por nombre o fecha. Escribe un día como `AAAA-MM-DD`; la hora no se busca. Cada palabra escrita debe coincidir. Una flecha vuelve a la lista y conserva la búsqueda.

**N** cierra primero el historial y después inicia una captura nueva, así que el historial no aparece en la imagen.

Los filtros, la búsqueda y las pistas de teclas se pueden pulsar con el ratón en ambas interfaces. En la terminal, un clic selecciona una fila, un clic sobre la fila seleccionada la abre, y la rueda del ratón mueve la selección. En la ventana, un doble clic abre el archivo.

## Preferencias

Las preferencias están en **Centro de Control → Herramientas y diagnóstico → Capture**, o ejecuta `argvus control-center capture`. La página tiene dos grupos: **Imágenes** y **Grabaciones**. Cada cambio se guarda al instante. Se almacenan en la configuración bajo `/extensions/capture`.

| Etiqueta en la página | Clave guardada | Predeterminado | Opciones (valor guardado) |
| --- | --- | --- | --- |
| Después de seleccionar una región | `region_action` | Anotar | Anotar (`annotate`), Guardar y copiar (`save`), Copiar (`copy`), Esperar la tecla de una acción (`ask`) |
| Incluir el puntero en las imágenes | `show_cursor` | Desactivado | Activado (`true`), Desactivado (`false`) |
| Retraso | `delay` | Sin retraso | Sin retraso (`0`), 3, 5 o 10 segundos (`3`, `5`, `10`) |
| Carpeta de imágenes | `image_directory` | Carpeta de Imágenes → `Screenshots` | Ruta absoluta o `~/...` |
| Fotogramas por segundo | `video_fps` | 60 | `30`, `60` |
| Formato del archivo | `video_format` | MKV | `mkv`, `mp4` |
| Grabar el sonido del sistema | `system_audio` | Activado | `true`, `false` |
| Grabar el micrófono | `microphone` | Cuando no esté silenciado | Cuando no esté silenciado (`auto`), Siempre (`on`), Nunca (`off`) |
| Carpeta de grabaciones | `video_directory` | Carpeta de Vídeos → `Screen recordings` | Ruta absoluta o `~/...` |

- **Cuando no esté silenciado** graba el micrófono cuando existe una entrada predeterminada y no está silenciada. **Siempre** lo graba cuando existe una entrada predeterminada. **Nunca** no lo graba.
- Una preferencia de carpeta vacía o relativa se ignora, y se usa la carpeta predeterminada.
- Un valor no válido vuelve a su valor predeterminado. Las demás preferencias siguen aplicándose.
- Una preferencia de carpeta solo cambia dónde se guardan los archivos nuevos. Los archivos existentes no se mueven.

## Archivos y carpetas

Sin carpeta elegida, los archivos van a las carpetas de usuario XDG:

| Tipo | Carpeta (nombre en inglés) | Nombre del archivo |
| --- | --- | --- |
| Imagen | `Pictures/Screenshots` | `Screenshot 2026-12-26_13-00-00.png` |
| Imagen anotada | La misma carpeta | `Screenshot 2026-12-26_13-00-00 - annotated.png` |
| Grabación | `Videos/Screen recordings` | `Screen recording 2026-12-26_13-00-00.mkv` (o `.mp4`) |

- Los nombres de las carpetas provienen de las traducciones y aquí se muestran en inglés. Si una carpeta no existe, se crea.
- Un archivo nunca se reemplaza. Un nombre que ya está en uso recibe un número, por ejemplo `Screenshot 2026-12-26_13-00-00 (2).png`.
- El archivo aparece solo cuando está completo.
- El estado de la grabación se guarda en la caché, en `$XDG_CACHE_HOME/argvus/hypr` (o `~/.cache/argvus/hypr`). La barra de tareas lo lee. No edites estos archivos.

## Compatibilidad con hypr-screenshot

`argvus hypr-screenshot` sigue funcionando. Llama a `argvus capture`:

| Opción anterior | Ahora |
| --- | --- |
| `--image-region` | `argvus capture image region` |
| `--image-window` | `argvus capture image window` |
| `--image-full` | `argvus capture image monitor` |
| `--video-full` | `argvus capture video toggle` |
| `--video-full-stop` | `argvus capture video stop` |
| `--video-full-status` | `argvus capture video status` |
| `status --taskbar --follow` | `argvus capture video status --taskbar --follow` |

Una copia de `hypr-screenshot.sh` en tu configuración de usuario reemplaza solo esta ruta. Los atajos predeterminados y la barra de tareas no usan esa copia. Llaman a `argvus capture` directamente.

## Paquetes

ARGVUS Capture usa estos programas:

- `grim` toma las imágenes.
- `satty` edita las anotaciones.
- `gpu-screen-recorder` graba la pantalla.
- `wl-clipboard` (`wl-copy`) llena el portapapeles.
- `xdg-user-dirs` proporciona las carpetas de imágenes y grabaciones.
- `libnotify` (`notify-send`) muestra las notificaciones.
- `libpulse` (`pactl`) comprueba el micrófono.

El paquete `argvus` depende de `grim`, `satty`, `gpu-screen-recorder`, `xdg-user-dirs`, `libnotify` y `libpulse`. El paquete `argvus-desktop` depende de `wl-clipboard`. `argvus-assistive-tools` es opcional y solo se necesita para leer texto.

## Solución de problemas

- **La superposición no se abre, o muestra un error sobre el layer shell.** ARGVUS Capture necesita un compositor con soporte de layer-shell. Hyprland lo ofrece.
- **No se toma ninguna imagen.** Comprueba que `grim` esté instalado y que Hyprland esté en ejecución.
- **Anotar no hace nada.** Comprueba que `satty` esté instalado.
- **La lectura de texto indica que instales argvus-assistive-tools.** Instala el paquete opcional y un idioma de Tesseract. Luego ejecuta `argvus ocr languages` para listar los idiomas instalados.
- **Una grabación no se inicia.** El grabador debe abrir su archivo en un plazo de 10 segundos. Si la pantalla la dibuja el procesador (renderizado por software, como `llvmpipe`), ARGVUS indica que la grabación necesita una GPU. Es lo habitual en una máquina virtual sin aceleración 3D: activa la aceleración 3D en la configuración de la máquina virtual. Comprueba que `gpu-screen-recorder` esté instalado y ejecuta `argvus capture video status` para ver el estado.
- **Una grabación indica que no se guardó.** Comprueba el espacio libre de la carpeta. Detener una grabación larga puede tardar hasta dos minutos.
- **El micrófono no se graba.** Revisa **Grabar el micrófono** en Preferencias. Con **Cuando no esté silenciado**, la entrada predeterminada debe existir y no estar silenciada. Revisa la información emergente de la barra de tareas.
- **Una imagen fijada no se cierra.** Haz clic en la ventana fijada y pulsa **Esc** o **Q**.
- **Una preferencia no se aplica.** El valor puede no ser válido. Un valor no válido vuelve a su predeterminado. Define la preferencia de nuevo en el Centro de Control.

## Relacionado

- [Atajos de teclado](/docs/argvus-hyprland/keyboard-shortcuts/)
- [Barra de tareas](/docs/argvus-shell/taskbar/)
- [Línea de comandos](/docs/reference/command-line/)
- [Centro de Control](/docs/components/argvus-control-center/)
