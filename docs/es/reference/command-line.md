---
title: Línea de comandos
description: El comando argvus, sus subcomandos, las banderas mantenidas para las combinaciones de teclas y dónde se ejecuta cada uno.
---
`/usr/bin/argvus` es el punto de entrada público de ARGVUS. Es un programa en Rust creado a partir del crate `argvus-cli`. Cada subcomando se ejecuta dentro de ese programa, ejecuta un archivo auxiliar desde el directorio de comandos, o ejecuta un script empaquetado.

Ejecute `argvus --help` para la lista instalada con su versión. Los subcomandos se escriben sin el `--` inicial. Las formas `--` se conservan solo cuando un atajo de teclado o una entrada de escritorio las utiliza.

## Dónde se ejecuta cada comando

- **En proceso:** el comando es una biblioteca del espacio de trabajo y se ejecuta dentro de `argvus`. No existe un ejecutable separado. Estos son `config`, `theme`, `i18n`, `keys`, `gpg`, `projects`, `ssh`, `terminal`, `system-monitor`, `network`, `bluetooth`, `focus status`, `widget-telemetry`, `tui-terminal`, `sensors` y `setup`.
- **Ayudante:** un ejecutable separado en `/usr/lib/argvus/commands/`, instalado por el paquete `argvus`. Estas son `control-center` (aplicación terminal), `argvus-du` (lanzada con `argvus du`) y las aplicaciones GTK 4 `taskbar-calendar`, `removable-devices`, `focus` y `clock`.
- **Ejecutable privado:** un ejecutable que otro paquete instala en `/usr/lib/argvus/commands/`. `argvus` solo lo inicia. Estos incluyen `session`, `start`, `tty`, `sessionctl`, `launcher`, `snippets`, `git`, `app-profiles-yazi-keymap`, `notifications`, `displayctl`, `firewall`, `accounts`, `taskbar-actions` y los puntos de entrada `greeter-*`.
- **Script:** un script de shell empaquetado que se ejecuta con `/bin/sh`. Estos son los comandos del script de Hyprland que se enumeran a continuación.

`ARGVUS_COMMANDS_DIR` cambia el directorio de comandos, para pruebas y comprobaciones `DESTDIR`. Un ejecutable privado que no se encuentra allí se busca en `PATH`.

## Una ventana por aplicación

La mayoría de las aplicaciones de ARGVUS mantienen una sola ventana. Volver a iniciarlas no abre una segunda ventana. Si la ventana ya está abierta, Hyprland la enfoca (y cambia a su espacio de trabajo si está en otro) y el nuevo comando termina sin abrir nada. Esto se aplica a:

- los selectores de terminal iniciados con `argvus launcher`, `clipboard`, `snippets`, `calculator`, `wallpapers`, `ai-agents` y `weather --tui`;
- las superposiciones GTK `argvus clipboard --gui` y `argvus weather --gui`. Son superposiciones layer-shell sin espacio de trabajo propio, así que una segunda llamada no hace nada: no abre una copia y no cierra la primera. `argvus weather-location` tiene su propio bloqueo;
- `argvus control-center` y `argvus game-snake`;
- los paquetes independientes `argvus-connect`, `argvus-todo`, `argvus-backup` y `argvus-wellness`, que usan la misma regla en sus propios repositorios.

Fuera de Hyprland no se puede encontrar ninguna ventana, así que decide el archivo de bloqueo `argvus-<name>.lock` en `$XDG_RUNTIME_DIR` (o `/tmp` si no está definido).

Excepciones: `argvus ferret` puede abrir varias ventanas. `argvus viewer` abre una ventana nueva cada vez que se inicia. `argvus files` también abre una ventana nueva cada vez que se inicia. `argvus terminal`, `argvus spf` y `argvus yazi` no están limitados a una ventana.

## Subcomandos

| Comando | Carreras | Notas |
| --- | --- | --- |
| `argvus config ...` | En proceso | Modelo de configuración y herramientas. También se accede a través de `theme-switch` y `effects-toggle`. |
| `argvus theme ...` | En proceso | `apply ID` es el cambio de tema (el mismo que `theme-switch`). Construcciones de temas: `list` los temas instalados, `check DIRECTORY` un tema contra las plantillas instaladas, `render ID [--variant sticky\|spaced] [--accent #RRGGBB] [--output DIRECTORY]`. Véase [Apariencia y temas](/docs/developer-guide/subsystems/appearance-and-themes/). |
| `argvus i18n ...` | En proceso | Traducciones: `get DOMAIN KEY [name=value...]`, `locale`, `list`, `validate [LOCALE]`. |
| `argvus keys ...` | En proceso | Administrador de claves SSH. `gpg` es un alias para los subcomandos de GPG. |
| `argvus gpg ...` | En proceso | Claves GPG: `list`, `status`, `generate`, `export-public`, `export-private`, `import`, `import-private`, `delete`, `edit`, `keyserver`. |
| `argvus projects ...` | En proceso | Selector de proyectos, en la interfaz elegida para ARGVUS Projects (`--gui` o `--tui` para una ejecución). |
| `argvus ssh ...` | En proceso | Selector de hosts SSH, en la interfaz elegida para ARGVUS SSH: `[--gui\|--tui]`, `open HOST`, `list`. Salvo `list`, necesita el servicio SSH (`sshd.service` o `sshd.socket`) activo. |
| `argvus terminal ...` | En proceso | El perfil de terminal ARGVUS. |
| `argvus system-monitor ...` | En proceso | El monitor del sistema btop; `--gpu` selecciona solo cajas GPU, y `--panel [--cpu|--mem|--gpu]` lo integra en la shell TUI de ARGVUS. |
| `argvus du` | Ayudante (aplicación de terminal) | Abre el Analizador de Uso de Disco de ARGVUS en una ventana Kitty dedicada y ejecuta ncdu. |
| `argvus network ...` | En proceso | Estado y controles de NetworkManager (`networkctl` se mantiene como alias). |
| `argvus bluetooth ...` | En proceso | Estado y controles de Bluetooth (`bluetoothctl` se mantiene como alias). |
| `argvus widget-telemetry block ...` | En proceso | El bloque de telemetría de Taskbar. Este es el camino crítico de la barra. |
| `argvus widget-telemetry toggle ...` | En proceso | Activa y desactiva los bloques de telemetría, y su orden. |
| `argvus game-snake` | Ejecutable privado | El juego de Snake en el terminal, del proyecto independiente `argvus-game-snake`, un paquete opcional. Fuera de un terminal, abre uno. |
| `argvus connect` | Ejecutable privado | ARGVUS Connect, Google Drive como carpeta de lectura y escritura, del paquete independiente `argvus-connect`, un paquete opcional. Si no está instalado, el comando se detiene y muestra cómo instalarlo (`sudo pacman -S argvus-connect`). Formas: `argvus connect [--gui\|--tui\|status\|login\|logout\|mount\|unmount\|sync]`. |
| `argvus todo` | Ejecutable privado | ARGVUS TODO, gestor de tareas local (proyectos, secciones y tareas) con ventana GTK y TUI, del paquete independiente `argvus-todo`, un paquete opcional. Si no está instalado, el comando se detiene y muestra cómo instalarlo (`sudo pacman -S argvus-todo`). Formas: `argvus todo [--gui\|--tui\|quick-add\|backup\|backups\|verify\|restore\|export-json\|import-json]`. Todos los argumentos se reenvían sin cambios. |
| `argvus backup` | Ejecutable privado | ARGVUS Backup, herramienta de copias de seguridad basada en restic con ventana GTK y TUI, del paquete independiente `argvus-backup`, un paquete opcional. Si no está instalado, el comando se detiene y muestra cómo instalarlo (`sudo pacman -S argvus-backup`). Formas: `argvus backup [--gui\|--tui\|quick\|presets\|run\|snapshots\|restore\|status]`. Todos los argumentos se reenvían sin cambios. |
| `argvus wellness` | Ejecutable privado | ARGVUS Wellness, recordatorios para pausas visuales, agua y movimiento, con ventana GTK y TUI, del paquete independiente `argvus-wellness`, un paquete opcional. Si no está instalado, el comando se detiene y muestra cómo instalarlo (`sudo pacman -S argvus-wellness`). Formas: `argvus wellness [--gui\|--tui\|status\|hydration\|break\|done\|snooze\|skip\|pause\|resume\|stats]`. Todos los argumentos se reenvían sin cambios. |
| `argvus viewer` | Ejecutable privado | ARGVUS Viewer, visor de imágenes y PDF con ventana GTK, del paquete independiente `argvus-viewer`, que `argvus` instala como dependencia. Si no está instalado, el comando se detiene y muestra cómo instalarlo (`sudo pacman -S argvus-viewer`). Formas: `argvus viewer [--fullscreen] [--slideshow] [--page NUMBER] [PATH...]`. Todos los argumentos se reenvían sin cambios. |
| `argvus files` | Ejecutable privado | ARGVUS Files, gestor de archivos con ventana GTK 4, del paquete independiente `argvus-files`, que `argvus` instala como dependencia. Si no está instalado, el comando se detiene y muestra cómo instalarlo (`sudo pacman -S argvus-files`). Formas: `argvus files [--select] [--split] [PATH...]`. Todos los argumentos se reenvían sin cambios. |
| `argvus wallpapers [--gui\|--tui]` | Despachador → ventana GTK o galería de terminal | ARGVUS Wallpapers, la galería de fondos de pantalla. Sin opción, abre la interfaz elegida para ARGVUS Wallpapers en Interfaces de aplicaciones (por defecto, la galería de terminal); `--tui` abre la galería de terminal y `--gui` la ventana GTK, solo para esta ejecución. |
| `argvus firewall` | Ejecutable privado | ARGVUS Firewall, el cortafuegos de este equipo, con ventana GTK e interfaz TUI, del paquete `argvus-firewall`. Sin comando abre la interfaz elegida para ARGVUS Firewall. Formas: `argvus firewall [--gui\|--tui]`, `on [--yes]`, `off`, `status [--json]`, `rules`, `apply FILE [--yes]`, `export`. |
| `argvus control-center [page]` | Ayudante (aplicación de terminal) | Abre el Centro de Control, o enfoca la ventana que ya está abierta. |
| `argvus welcome [--if-needed]` | Despachador → Centro de Control | Abre la página de bienvenida integrada en el Centro de Control. `--if-needed` se abre una vez, a menos que los registros de progreso por usuario indiquen que la bienvenida ya fue mostrada, completada o descartada. |
| `argvus taskbar-calendar [args]` | Aplicación GTK 4 | Por defecto a `toggle`. |
| `argvus removable-devices [args]` | Aplicación GTK 4 | Por defecto a `menu`. |
| `argvus focus [--toggle] [--start\|--pause] [--x X --y Y] [--bar-bottom PX --bar-right PX]` | Aplicación GTK 4 | Ventana emergente ARGVUS Focus. Una instancia por sesión. |
| `argvus focus status --taskbar [--follow]` | En proceso | Emite el indicador de la barra de tareas de Focus como JSON de Taskbar; `--follow` transmite cambios sin cargar GTK. |
| `argvus capture ...` | Ejecutable privado | Capturas de pantalla, grabación de pantalla, lectura de texto e historial de capturas. Consulte [ARGVUS Capture](#argvus-capture). |
| `argvus clock [--toggle] [--background] [--page PAGE] [--x X --y Y] [--bar-bottom PX --bar-right PX]` | Aplicación GTK 4 | Ventana emergente del reloj ARGVUS. Una instancia por sesión; `--background` mantiene las alarmas activas sin una ventana emergente. |
| `argvus loading-theme ...` | `splash` empaquetado en `/usr/lib/argvus/loading-theme/splash` | La superposición de recargas directas de sesión; un cambio de tema no lo usa. |
| `argvus session`, `start`, `tty`, `sessionctl` | Ejecutables privados | Puntos de entrada de sesión y el controlador de sesiones. |
| `argvus greeter`, `greeter-session`, `greeter-tui`, `greeter-setup` | Ejecutables privados | Puntos de entrada del saludo (greeter). |
| `argvus accounts` | Ejecutables privados | Herramientas de cuentas. |
| `argvus launcher`, `snippets`, `git` | Ejecutables privados | Herramientas de lanzamiento y selección. |
| `argvus tui-terminal` | En proceso | Envoltorio de terminal para aplicaciones TUI. |
| `argvus sensors` | En proceso | Visión general de temperatura en vivo de `sensors -j`. |
| `argvus virtualization [environment]` | En proceso | Muestra el hipervisor de esta máquina, o `none` en hardware físico. `environment` muestra las variables de sesión para máquinas virtuales (`ARGVUS_VIRTUALIZATION`, `ARGVUS_VM_RENDERER`, `AQ_NO_MODIFIERS` y, con renderizado por software, `LIBGL_ALWAYS_SOFTWARE` y `ARGVUS_LOW_POWER`). Consulte [Máquinas virtuales](/docs/user-guide/virtual-machines/). |
| `app-profiles-yazi-keymap` | Ejecutable privado | Asistente de mapa de teclas. |
| `argvus notifications`, `displayctl`, `taskbar-actions` | Ejecutables privados | Notificaciones, acciones de pantalla y de la barra de tareas. |
| `argvus setup [options]` | En proceso | Copia los valores predeterminados empaquetados en la configuración del usuario. Ver más abajo. |

El indicador de notificaciones sigue el modo No molestar de Dunst con `argvus notifications taskbar --follow`. Si la monitorización por eventos no está disponible, la barra de tareas ejecuta el comando de estado existente cada dos segundos.

El indicador de grabación recibe el estado de `argvus capture video status --taskbar --follow`, una línea JSON por cada cambio. Si la supervisión por eventos no está disponible, la barra de tareas ejecuta `argvus capture video status` una vez por segundo.

Los argumentos se reenvían sin cambios, incluidos los espacios y los valores vacíos. La entrada estándar, la salida, el error, las señales y el estado de salida pertenecen al comando que se ejecuta. Un nombre desconocido falla con una sugerencia de ejecutar `argvus --help`. Un comando que se ejecuta en proceso rechaza un argumento que no es UTF-8 válido (estado de salida 2) en lugar de pasar un valor alterado; los comandos que ejecutan un programa separado reciben los bytes sin cambios.

## Banderas y alias

Estos nombres existen para que las combinaciones de teclas, las entradas de escritorio y los scripts antiguos sigan funcionando. Prefiera la forma de subcomando en código nuevo.

| Bandera o alias | Equivalente |
| --- | --- |
| `--control-center`, `--about`, `--default-apps` | `control-center` (con páginas `about` y `apps`) |
| `--displays`, `--monitors` página | `control-center displays` |
| `--network-interfaces` | `control-center network interfaces` |
| `--printers` (`argvus printers`) | `control-center printers` |
| `--system-monitor`, `--terminal`, `--game-snake` | `system-monitor`, `terminal`, `game-snake` |
| `--calendar`, `--removable-devices`, `--storage` | `taskbar-calendar`, `removable-devices` |
| `--focus`, `--clock` | `focus`, `clock` |
| `--spf`, `--superfile` | el administrador de archivos (`spf`) |
| `--yazi`, `--yazy` | el explorador de archivos (`yazi`) |
| `--setup` | `setup` |
| `--start-desktop` | inicia `tty` (no se envían argumentos) |
| `--version`, `-V`, `version` | impresiones `ARGVUS <version>` |
| `help`, `--help`, `-h` | imprime el uso |
| `networkctl`, `bluetoothctl` | `network`, `bluetooth` |
| `widget-telemetry-toggle`, `widget-telemetry-block` | `widget-telemetry toggle`, `widget-telemetry block` |
| `theme-switch` | `config theme-apply` |
| `effects-toggle` | `config effects` |

El Centro de control acepta indicadores de páginas heredadas como primer argumento y los asigna a nombres de páginas. Ejemplos: `--apps` se convierte en `apps`, `--keyboard-layout` se convierte en `locale` y `--hostname` se convierte en `system`.

## Comandos de script de Hyprland

Estos ejecutan scripts empaquetados y son usados por la configuración de Hyprland:

`scratchpad`, `spaces-switch`, `toggle-sidebar`, `brightness-switch`, `toggle-mode`, `keep-awake [status|status-json|on|off|toggle]`, `hypr-power-menu`.

`argvus hypr-screenshot` es el nombre anterior de `argvus capture`, y sus opciones se traducen a `argvus capture`. Una copia del usuario de `hypr-screenshot.sh` solo reemplaza esta ruta. Consulte [ARGVUS Capture](#argvus-capture).

Un script en la configuración del usuario sobrescribe el empaquetado. Orden de búsqueda: la copia de la configuración del usuario, luego la copia de los datos ARGVUS, luego la copia del estado, luego la copia generada, y solo entonces el archivo empaquetado bajo `/usr/share/argvus`.

## ARGVUS Emoji

`.desktop`: `/usr/share/applications/argvus-emoji.desktop` · `Exec=argvus emoji-picker` · `Icon=argvus-emoji`.

`argvus emoji-picker` (`Super + .`). ←↑↓→  Tab   / Busca por nombre o palabra clave   Enter Insertar   Ctrl+C Copiar   Ctrl+D Favoritos   Esc.

El selector se abre en Todos. Las flechas izquierda y derecha cambian de categoría. En la versión de terminal (`--tui`), Tab recorre el foco por la lista, Insertar, Copiar y Favorito; Shift+Tab recorre en sentido contrario. Enter ejecuta el botón enfocado; desde la lista, inserta el emoji. Con un botón enfocado, las flechas izquierda y derecha eligen el tono de piel. Las flechas arriba y abajo recorren la lista de emojis.

## Ejemplos

```sh
argvus control-center displays
argvus taskbar-calendar toggle
argvus widget-telemetry block header system
argvus widget-telemetry toggle status
argvus i18n get widget-telemetry label.device
argvus config get /appearance/theme
argvus network status
argvus bluetooth status
argvus gpg list
```
## Configuración

`argvus setup` copia los valores predeterminados empaquetados de `/usr/share/argvus/<app>` en `~/.config/argvus/data/<app>`, para que puedas personalizarlos. Nunca edita los archivos empaquetados.

```sh
argvus setup --copy <app>          # copy one packaged app
argvus setup --copy-all            # copy every packaged app directory
argvus setup --copy <app> --force  # back up the existing destination first
argvus setup --copy <app> --dry-run
```
Un destino que ya existe se reporta y se deja sin cambios, a menos que se proporcione `--force`. Con `--force`, el directorio existente se renombra a `<name>.bak-<timestamp>` antes de la copia.

La aplicación `argvus` es especial: copia el contenido de su directorio empaquetado en la raíz de configuración. Debido a que la raíz de configuración ya existe cuando se ejecuta la configuración, `--copy argvus` necesita `--force` en el código actual.

La configuración valida cada opción antes de cambiar cualquier cosa. Se rechazan los nombres de aplicaciones no válidos (vacíos, que comiencen con `.` o que contengan `/`).

## Sesión y recarga

`SUPER + SHIFT + R` ejecuta `argvus sessionctl reload`. El controlador de sesión aplica la configuración generada y reinicia únicamente los componentes que controla. No copia `/usr/share/argvus` en el directorio de inicio y no reemplaza un archivo JSON malformado.

## Luz nocturna

Abre **Escritorio y Entrada > Pantallas > Luz Nocturna** o ejecuta `argvus control-center displays night-light`. Configura la temperatura, la activación manual y los horarios locales fijos a través de `argvus config display night-light`. Consulta [Luz Nocturna](/docs/user-guide/night-light/) para comandos, estado y requisitos de ejecución.

`argvus tui-terminal --frame TITLE FOOTER COMMAND [ARG...]` ejecuta un comando interactivo dentro del marco de terminal compartido ARGVUS. Ctrl+E cierra el marco; su llamador suministra el pie de página localizado. Úsalo dentro de una terminal o como el comando pasado a `argvus tui-terminal --term kitty -- ...`. El marco siempre captura el ratón y conserva 10.000 líneas de historial. Cuando el comando solicita informes del ratón, el marco reenvía clics, arrastres y eventos de la rueda. En los demás casos, la rueda desplaza el historial del marco de un comando en la pantalla principal (la cabecera muestra «↑ N», el número de líneas desplazadas hacia atrás), y envía teclas de flecha a un comando de pantalla completa. Un arrastre con el botón izquierdo selecciona texto en el área de contenido y lo copia al portapapeles al soltar el botón. Escribir una tecla o pegar devuelve a la pantalla en vivo.

`argvus tui-terminal --term kitty --profile ai-agents` utiliza una configuración dedicada de Kitty con pestañas ocultas y solo accesos directos al portapapeles. El llamador suministra el comando y el título; la colocación de la ventana se maneja mediante la regla de Hyprland para la clase `argvus-ai`.

## Lanzador y búsqueda

`argvus control-center launcher` · `argvus launcher`

`argvus config get /launcher --effective`

Configurar búsqueda: Favoritos, Mostrar archivos recientes, Indexar nombres de archivos, Carpeta indexada, Carpeta excluida, Pausar indexación, Incluir archivos ocultos, Reducir animaciones.

`argvus launcher-engine serve`: JSON Lines. `argvus control-center --search-catalog`: JSON. `argvus control-center --search-id ID`. `argvus projects list --resolved`.

Abra desde el lanzador de aplicaciones: **ARGVUS Theme Selector** · **ARGVUS Layout Mode**.

**ARGVUS Layout Mode** (`argvus layout-mode-menu`) (SUPER + Shift + M). Elige el modo, la disposición de las ventanas y la posición de la barra de tareas. **Tab**: Sticky / Spaced ⇄ Tile / Floating · Top / Bottom. **↑ / ↓ / ← / →**: Seleccionar. **Enter**: Aplicar. **Esc**: Cerrar. Al aplicar un diseño se conserva el fondo de pantalla actual.

Las aplicaciones iniciadas desde los selectores muestran el progreso en el selector, sin splash de sesión. Los modos preparan la posición final de la barra antes de recargar; los reinicios necesarios se agrupan en una transacción de systemd.

`argvus-lifecycle` · `SUPER + Esc`

`argvus lock` · Hyprlock

ARGVUS Lifecycle respeta el radio efectivo de las esquinas y el desenfoque global de Hyprland. Usa un fundido siempre que las animaciones estén activadas.

Mientras Lifecycle está abierto, bloquea los clics y el desplazamiento del escritorio en todos los monitores y suspende los atajos normales de Hyprland.

## ARGVUS Keybindings

`argvus keybindings` · `SUPER + Shift + ?`

`↑ / ↓` Navegar · `Tab` Cambiar de panel · `/` Buscar · `Esc` Cerrar

Las esquinas del panel siguen el redondeo configurado en el Centro de control o en el selector de modo.

**ARGVUS Portapapeles** · `argvus clipboard` · `Super + H` · `↑` `↓` (Navegar) · `/` (Buscar) · `Enter` (Copiar) · `Delete` (Borrar historial) · `Esc` (Cerrar)

**ARGVUS Portapapeles (TUI)** · `argvus clipboard --tui` · `↑` `↓` (Navegar) · Escribir (Buscar) · `Enter` (Copiar) · `Ctrl+D` (Borrar historial) · `Esc` (Cerrar)

**ARGVUS Tiempo de bloqueo** · `argvus idle-timeout` · `Super + Shift + L` · `↑` `↓` (Navegar) · `Enter` (Seleccionar) · `Esc` (Cerrar)

**ARGVUS Clima** · `argvus weather` · `Super + Shift + W` · Ahora · Próximas 24 horas · 7 días

- `argvus weather --gui` · Por hora / Diaria · Tab Pestañas · ←/→ Navegar · R Actualizar · L Ubicación · U Unidad de temperatura · Esc Cerrar
- `argvus weather --tui` · Ahora / Próximas 24 horas / 7 días · `Tab` / `← →` Pestañas · `↑ ↓` Desplazar · `R` Actualizar · `L` Ubicación · `Esc` Cerrar

Ubicación · `argvus weather-location`

**Acciones** → **Unidad de temperatura** · `Enter` · °C ↔ °F

## ARGVUS Generador de contraseñas

**ARGVUS Generador de contraseñas** · `argvus password-generator` · `Super + Shift + P` · Lanzacohetes → **ARGVUS Password Generator**

Control Center → Apariencia → Estilo de aplicación → Interfaces de aplicaciones → ARGVUS Password Generator · TUI (Predeterminado) / GTK

- **Aleatoria** · 8–100 caracteres · Números · Símbolos
- **Palabras** · 3–20 partes · Empezar con mayúscula · Usar palabras completas
- **PIN** · 3–12

`↑` `↓` / `Tab` Navegar · `←` `→` Elige el tipo de contraseña / Caracteres / Partes · `Enter` / `Space` Palanca

`C` **Copiar contraseña** · `R` **Generar otra contraseña** · `Esc` Cerrar

### ARGVUS Emoji / ARGVUS Clipboard

```sh
argvus emoji-picker --tui
argvus emoji-picker --gui
argvus clipboard --tui
argvus clipboard --gui
```

### ARGVUS Launcher (TUI)

```sh
argvus launcher --tui
argvus launcher --gui
```

### ARGVUS AI Agents / ARGVUS Removable Devices (TUI)

```sh
argvus ai-agents --tui
argvus-ai uninstall --tui
argvus removable-devices --tui
argvus removable-devices --tui devices
```

Enter abre el agente en una ventana independiente y cierra el selector.

### ARGVUS Calculator (TUI)

```sh
argvus calculator --tui
argvus calculator --gui
```

- `F2` · ⚙
- `F3` · Historial

### ARGVUS Snippets (TUI)

```sh
argvus snippets --tui
argvus snippets --gui
```

### ARGVUS Wallpapers (TUI)

```sh
argvus wallpapers --tui
argvus wallpapers --gui
```

Las flechas mueven la selección; `/` o escribir busca; `Enter` selecciona; `Tab` alterna entre búsqueda y cuadrícula; `Esc` borra la búsqueda, vuelve atrás y luego cierra.

### ARGVUS TUI

Las aplicaciones TUI de ARGVUS se abren en ventanas flotantes centradas y sin pestañas. El lanzador difumina el fondo cuando la transparencia y el desenfoque están activados.

**ARGVUS Emoji (TUI)** · 110 × 28 celdas

`Enter` Insertar · `Ctrl+C` Copiar

Haga clic en una categoría, en un emoji, en su estrella o en un botón; la rueda del ratón desplaza la lista.

## ARGVUS Capture

```text
argvus capture
argvus capture image [region|window|monitor|all] [--delay SECONDS] [--cursor] [--copy|--save|--annotate]
argvus capture video [toggle|stop|status] [region|window|monitor]
argvus capture text [region|window|monitor] [--lang LANGUAGE] [--stdout]
argvus capture history [--gui|--tui]
argvus capture video status --taskbar --follow
```

`argvus capture` abre la superposición. Una `region` abre la superposición en el modo correspondiente. `window`, `monitor` y `all` actúan de inmediato: `image` toma la imagen, `video toggle` inicia o pausa la grabación, y `text` lee el texto. `video stop` guarda la grabación. `video status` imprime una línea de estado, y `video status --taskbar --follow` transmite el estado para la barra de tareas. `history` abre el historial de capturas en la interfaz elegida en Apariencia, a menos que se use `--gui` o `--tui`.

`--delay` acepta `0`, `3`, `5` o `10` segundos. `argvus capture --help` muestra el uso. Las teclas, preferencias y archivos se describen en [ARGVUS Capture](/docs/components/argvus-capture/).

## OCR · Tesseract

```text
argvus ocr
argvus ocr --active-window --stdout
argvus ocr --lang por
argvus ocr --region '0,0 800x600' --stdout
argvus ocr languages
argvus ocr languages --json
argvus ocr language por
```

Usa `--lang` con el código del modelo para una sola captura, sin cambiar la preferencia guardada.

`tesseract` · `tesseract-data-eng` · `tesseract-data-por` · `grim`

`argvus ocr` sin `--active-window` ni `--region` pide a ARGVUS Capture el área. El área se selecciona en ARGVUS Capture en modo Texto. No se usa `slurp`.

## Orca · AT-SPI

```text
argvus accessibility reader
argvus accessibility reader start
argvus accessibility scale
argvus accessibility scale MONITOR VALUE
argvus accessibility contrast on
argvus accessibility contrast off
argvus accessibility motion on
argvus accessibility motion off
argvus accessibility motion
```

## Dictado · whisper.cpp


```text
argvus dictation language pt
argvus dictation toggle
argvus dictation stop
argvus dictation cancel
argvus dictation status
```

`auto` · `en` · `pt`

`argvus dictation model import FILE`

**Reconocimiento de voz** · GTK / TUI. Elige el visor de transcripciones en Interfaces de aplicaciones. El indicador de grabación usa GTK.

- GTK · `Enter` Detener · `Esc` Cancelar
- GTK / TUI · `Enter` Copiar · `Esc` Cerrar
  > No has copiado la transcripción. ¿Seguro que quieres cerrar la ventana?

El micrófono está silenciado. Actívalo para usar el dictado.

### Herramientas de accesibilidad · `argvus-assistive-tools`

- Lector de pantalla (Orca) · `Super+Ctrl+S` · `argvus screen-reader toggle`
- Reconocimiento de voz (Whisper) · `Super+Ctrl+D` · `argvus dictation toggle`

Si Orca está activo, se reinicia automáticamente al cambiar el idioma de la interfaz de ARGVUS.
