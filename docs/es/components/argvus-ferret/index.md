# ARGVUS Ferret

Cuando ARGVUS Ferret está disponible en `argvus-ai`, aparece primero en el menú de agentes de IA.

ARGVUS Ferret es una aplicación de chat en la terminal para modelos de lenguaje locales. Ejecuta modelos GGUF con llama.cpp y modelos instalados en Ollama. La inferencia se queda en tu equipo: Ferret se comunica con los runtimes solo a través de la interfaz de loopback y rechaza los modelos en la nube de Ollama.

```bash
argvus ferret
argvus ferret --workspace /path/to/project
argvus ferret --help
argvus ferret -p "Revisa los cambios sin confirmar" --agent reviewer --permission read-only
```

`--workspace` abre Ferret con un directorio de proyecto que Plan y Build pueden leer y modificar. Si Ferret se inicia fuera de una terminal, por ejemplo desde el launcher, se abre en una ventana de terminal.

## Paquetes

| Paquete | Obligatorio | Aporta |
|---|---|---|
| `argvus` | Sí | El comando `argvus ferret`. Depende de `llama-cpp`, `ollama` 0.40 o posterior y `bubblewrap`. |
| `argvus-ai` | Sí | Habilita Ferret y lo añade al launcher y al menú de IA. Sin él, `argvus ferret` se detiene e indica cómo instalarlo. |
| `llama-cpp` | Sí | `llama-server`, que ejecuta los modelos GGUF, y `llama-cli`. |
| `ggml` | Sí | La biblioteca de tensores de llama.cpp con su backend de CPU. Se instala con `llama-cpp`. |
| `ollama` | Sí | El runtime de Ollama y el comando `ollama`. |
| `bubblewrap` | Sí | El sandbox de los comandos que ejecuta Build. |

```bash
sudo pacman -S --needed argvus-ai llama-cpp ollama
```

Sin un backend de GPU, ambos runtimes funcionan en la CPU. Al quitar `argvus-ai` se conservan tus conversaciones y modelos.

## Aceleración por GPU

### llama.cpp con Vulkan

Vulkan funciona con GPU AMD, Intel y NVIDIA. Instala el backend Vulkan de llama.cpp, el cargador de Vulkan y el controlador de tu GPU.

| Paquete | Función |
|---|---|
| `ggml-vulkan` | Backend Vulkan de llama.cpp. Depende de `ggml` y `vulkan-icd-loader`. |
| `vulkan-icd-loader` | Cargador de Vulkan. Localiza los controladores Vulkan instalados. |
| `vulkan-radeon` | Controlador Vulkan para GPU AMD. |
| `vulkan-intel` | Controlador Vulkan para GPU Intel. |
| `nvidia-utils` | Controlador Vulkan para GPU NVIDIA con el controlador propietario. |
| `vulkan-nouveau` | Controlador Vulkan para GPU NVIDIA con el controlador libre Nouveau. |
| `vulkan-tools` | Opcional. Incluye `vulkaninfo` para comprobar el controlador. |

```bash
sudo pacman -S --needed ggml-vulkan vulkan-icd-loader vulkan-radeon   # AMD
sudo pacman -S --needed ggml-vulkan vulkan-icd-loader vulkan-intel    # Intel
sudo pacman -S --needed ggml-vulkan vulkan-icd-loader nvidia-utils    # NVIDIA
```

Comprueba que la GPU aparece:

```bash
vulkaninfo --summary
llama-server --list-devices
```

```text
Available devices:
  Vulkan0: NVIDIA GeForce GTX 750 Ti (2294 MiB, 1030 MiB free)
```

En Ferret, `/devices` muestra la misma lista, las versiones de llama.cpp y Ollama y la memoria del sistema. Elige el dispositivo y cuántas capas del modelo van a él:

```text
/set --device=Vulkan0 -ngl=all
```

Si el modelo no cabe en la memoria de vídeo, usa menos capas, como `-ngl=20`. Las capas restantes se ejecutan en la CPU. `--device=none` usa solo la CPU. Si no defines un dispositivo, llama.cpp elige uno; si entonces `llama-server` no arranca, Ferret sugiere `--device=none` o un dispositivo concreto.

`ggml` indica otros backends opcionales: `ggml-cuda` (NVIDIA CUDA), `ggml-hip` (AMD ROCm), `ggml-blas` (BLAS en la CPU) y `ggml-openvino` (OpenVINO).

### Ollama

`ollama-vulkan` añade aceleración Vulkan a Ollama. Depende de `ollama` y `vulkan-icd-loader` y usa los mismos controladores indicados arriba. Arch Linux también ofrece `ollama-cuda` para NVIDIA CUDA y `ollama-rocm` para AMD ROCm.

```bash
sudo pacman -S --needed ollama-vulkan
```

Ferret usa el servicio de Ollama en `127.0.0.1:11434`. Si no está en ejecución, Ferret inicia `ollama serve` con los modelos en la nube desactivados y un modelo cargado a la vez, y lo detiene al salir. Para mantener Ollama activo, habilita su servicio con `sudo systemctl enable --now ollama`. Ollama decide cuántas capas van a la GPU; `/set -ngl=N` define `num_gpu` para los modelos de Ollama.

### Ejemplo: GTX 750 Ti

Con una GTX 750 Ti (2 GiB) y Qwen2.5 3B Q4_K_M, usa `Vulkan0`, 3 capas en la GPU, 4 hilos, un contexto de 2048 y una temperatura de 0,7:

```text
/set --device=Vulkan0 -ngl=3 -t=4 -c=2048 --temp=0.7
```

Los mismos valores en llama.cpp son `llama-cli -m model.gguf --device Vulkan0 -ngl 3 -t 4 -c 2048 --temp 0.7`. Con los mismos valores, la velocidad que muestra Ferret coincide con la de `llama-cli`.

## Obtener modelos

Descarga un modelo GGUF de Hugging Face con llama.cpp. La opción `-hf` descarga el repositorio y la cuantización en la caché de llama.cpp la primera vez:

```bash
llama-cli -hf bartowski/Qwen2.5-1.5B-Instruct-GGUF:Q4_K_M
```

Descarga un modelo de Ollama:

```bash
ollama pull qwen2.5-coder:1.5b
```

`/model` o `Alt+M` abre el selector de modelos. Muestra:

- los archivos GGUF del directorio de modelos, por defecto `$XDG_DATA_HOME/argvus/ferret/models/` (cámbialo con `/storage`);
- los archivos GGUF de `~/.cache/huggingface/hub`, `~/.cache/llama.cpp` y `$HF_HUB_CACHE` o `$HF_HOME/hub`;
- los archivos GGUF añadidos con `/import`;
- los modelos de un Ollama en ejecución.

Un modelo GGUF dividido aparece una sola vez, por su primera parte, y solo cuando están todas las partes. Un punto marca el modelo actual. La segunda columna muestra la descripción del GGUF o los detalles de Ollama. Escribe para filtrar; Enter selecciona y Esc cierra. También puedes escribir la ruta absoluta de un GGUF o el nombre de un modelo de Ollama. Ferret solo usa modelos locales de Ollama: los nombres que terminan en `:cloud` o `-cloud` se rechazan.

## Modos

| Modo | Comportamiento |
|---|---|
| Chat | Predeterminado. Envía solo tus mensajes y los valores que definiste, como `llama-cli` y `ollama run`: sin herramientas ni instrucciones de Ferret. |
| Plan | Lista, busca y lee archivos del proyecto y responde con un plan en Markdown. Los comandos `!` están bloqueados. |
| Build | Crea y modifica archivos y ejecuta comandos según el nivel de permisos. |

El pie muestra el modo actual. Shift+Tab recorre los modos y `/chat`, `/plan` y `/build` eligen uno. Cada conversación conserva su modo; las conversaciones anteriores se abren en Chat. Tras un plan, F6 lo implementa en Build y F7 sigue planificando. En Plan y Build responde un agente, descrito en Agentes.

En el primer turno de Plan o Build con un modelo en una sesión, Ferret comprueba el tamaño del modelo: el número de parámetros de los metadatos GGUF (`general.parameter_count` o `general.size_label`), el tamaño de parámetros que informa Ollama o un tamaño en el nombre del modelo, como `3B`. Un modelo con menos de 7 000 millones de parámetros muestra una advertencia, una vez por modelo y sesión, de que puede fallar con las herramientas de archivos de Plan y Build y de que el modo Chat (Shift+Tab o `/chat`) le conviene más. Plan y Build siguen disponibles. En el modo sin interfaz, la advertencia va a la salida de error estándar como las demás.

### Herramientas

El modelo trabaja en el proyecto con estas herramientas. Plan tiene las cuatro primeras y `delegate`.

| Herramienta | Qué hace |
|---|---|
| `read` | Lee un archivo de texto en líneas numeradas, 400 cada vez; el modelo pide las siguientes con `offset` y `limit`. |
| `grep` | Busca una expresión regular en el proyecto, en un directorio o en un archivo y devuelve `ruta:línea: texto`, hasta 200 coincidencias. |
| `glob` | Encuentra archivos por patrón de ruta, como `src/**/*.rs`. |
| `list` | Muestra un directorio en árbol, hasta tres niveles. |
| `edit` | Sustituye un texto exacto en un archivo. El modelo no necesita leer antes el archivo. El texto debe aparecer una vez, salvo que el modelo pida sustituir todas las apariciones. Se rechaza un archivo que ha cambiado desde que el modelo lo leyó. Un archivo vacío se rellena cuando el modelo pasa un `old_string` vacío. |
| `write` | Crea un archivo y los directorios que falten, o sustituye por completo un archivo que el modelo ha leído o escrito. Un archivo existente vacío se escribe directamente. Se rechaza un archivo existente que el modelo no ha leído: si tiene hasta 2 KiB, su contenido vuelve al modelo y repetir la llamada lo sustituye; un archivo más largo debe leerse antes. |
| `delete` | Elimina un archivo. |
| `shell` | Ejecuta un comando, como se describe en Permisos. |
| `delegate` | Pasa una tarea a otro agente, como se describe en Agentes. |

Los archivos que Ferret creó o cambió con `write` o `edit` en turnos anteriores de la misma conversación cuentan como leídos mientras no cambien en disco, así que el modelo puede modificarlos sin volver a leerlos. Un `edit` sobre un archivo que el modelo no ha leído no hace que todo el archivo cuente como leído.

`grep` y `glob` omiten los archivos ignorados por `.gitignore` y `.ignore` y los archivos binarios. Ninguna herramienta sigue enlaces simbólicos ni entra en `.git`; `list`, `grep` y `glob` también omiten `target` y `node_modules`. El modelo recibe como máximo 16 KiB de cada resultado.

### Herramientas de ARGVUS y MCP

Cuando `/usr/bin/argvus` está instalado, el modelo también tiene estas herramientas:

| Herramienta | Qué hace | Plan |
|---|---|---|
| `argvus__theme_list` | Lista los temas instalados del escritorio (`argvus theme list`). | Sí |
| `argvus__theme_check` | Comprueba un directorio de tema del proyecto (`argvus theme check`). | Sí |
| `argvus__diagnostics` | Comprueba los archivos de los paquetes, los servicios con fallos, la sesión y los errores de configuración de Hyprland (`argvus update verify`). | Sí |
| `argvus__theme_apply` | Aplica un tema instalado (`argvus theme apply`). | No |

Las herramientas de servidores MCP se llaman `mcp__SERVIDOR__HERRAMIENTA`. Los servidores se configuran solo en tus ajustes de ARGVUS, en `ferret.mcp` de `~/.config/argvus/config/extensions.json`; un proyecto no puede añadirlos:

```json
{
  "ferret": {
    "mcp": {
      "files": { "command": "mcp-server-filesystem", "args": ["/home/me/notes"], "env": {}, "enabled": true }
    }
  }
}
```

Ferret inicia los servidores habilitados con el primer turno Plan o Build y se comunica con ellos por la entrada y la salida estándar. El nombre de un servidor puede contener letras, dígitos y `-`. Cuando la configuración cambia, los servidores se reinician; un servidor que no arranca aparece en un aviso y queda fuera. Las herramientas que el servidor marca como de solo lectura se ejecutan sin confirmación, también en Plan. Las demás herramientas MCP y `argvus__theme_apply` actúan fuera del sandbox: solo están disponibles en Build y piden confirmación salvo que el permiso sea Acceso total.

En el campo `tools` de un agente del proyecto, un nombre terminado en `__`, como `mcp__files__` o `argvus__`, permite todas las herramientas que empiezan por él.

### Hooks del proyecto

En un proyecto con `AGENTS.md`, `.agents/hooks.json` lista comandos que se ejecutan alrededor de las llamadas a herramientas:

```json
{
  "post_edit": ["cargo fmt -- {path}"],
  "pre_shell": ["./scripts/check-command {command}"]
}
```

- Los comandos de `post_edit` se ejecutan después de que `edit`, `write` o `delete` cambien un archivo del proyecto; `{path}` es el archivo. El modelo lee si cada hook pasó y la salida de un hook que falló.
- Los comandos de `pre_shell` se ejecutan antes de cada llamada a `shell`; `{command}` es el comando. Un hook que falla bloquea la llamada, y el modelo lee su salida.

Los valores se entrecomillan para el shell. Los hooks se ejecutan como las llamadas a `shell`: en el sandbox, con el mismo permiso y las mismas aprobaciones; su aprobación muestra `hook`. Un archivo no válido se ignora con un aviso.

## Agentes

Un agente es un conjunto de instrucciones con sus propias herramientas y límites. De forma predeterminada, `planner` responde en Plan y `coder` en Build, y F6 siempre implementa un plan con `coder`. Chat no usa agente.

| Agente | Modo | Herramientas | Función |
|---|---|---|---|
| `planner` | Plan | todas | Escribe un plan de implementación por pasos, con los archivos que cambia cada paso. |
| `coder` | Build | todas | Implementa cambios y los comprueba con las pruebas del proyecto. |
| `explorer` | Plan | `read`, `grep`, `glob`, `list` | Responde dónde y cómo se hace algo en el código, citando `ruta:línea`. |
| `reviewer` | Build, Solo lectura | `read`, `grep`, `glob`, `list`, `shell` | Revisa los cambios de Git sin confirmar en busca de errores, riesgos de seguridad e incumplimientos de `AGENTS.md`. |
| `packager` | Build | todas | Mantiene el empaquetado de Arch Linux: `PKGBUILD`, `.SRCINFO`, `makepkg` y `namcap`. |
| `committer` | Build, Solo lectura | `read`, `grep`, `glob`, `list`, `shell` | Escribe un mensaje Conventional Commit para los cambios preparados, sin confirmarlos. |

Solo `planner` responde con un plan para F6 y F7. `reviewer` y `committer` piden confirmación antes de cada comando de Git que no esté en `shell_allow`, por ejemplo `git diff` y `git status`.

- `/agent NOMBRE` hace que el agente responda los siguientes turnos de Plan y Build y elige su modo. La conversación conserva el agente y el pie lo muestra junto al modo. `/agent` sin nombre vuelve a `planner` y `coder`.
- `/agents` lista los agentes con su origen y descripción, marca el actual y muestra los archivos del proyecto que no se pueden usar.
- `#NOMBRE tarea` envía un mensaje a un agente. El modelo recibe solo la tarea, y el turno usa el modo del agente o el de la conversación (Plan en Chat). `#` al inicio del prompt sugiere los agentes. Si NOMBRE no es un agente, el mensaje se envía tal como se escribió.

### Agentes del proyecto

En un proyecto con `AGENTS.md`, el archivo `.agents/agents/NOMBRE.md` añade un agente o sustituye al agente integrado con el mismo nombre. Ferret lo lee solo dentro del proyecto, sin seguir enlaces simbólicos, hasta 32 KiB.

```markdown
---
name: docs
description: Updates the documentation of a change
tools: [read, grep, glob, list, edit, write]
mode: build
permission: ask
model: qwen2.5-coder:7b
max_steps: 24
temperature: 0.3
---
You update the Markdown pages under docs/.
```

| Campo | Valores |
|---|---|
| `name` | Obligatorio. El nombre del archivo sin `.md`: letras, dígitos, `-` y `_`, hasta 64 caracteres. |
| `description` | Obligatorio. Una línea; el modelo la lee para elegir a quién delegar. |
| `tools` | Nombres de herramientas, incluido `delegate`, como `[a, b]`, en líneas que empiezan por `- ` o separados por comas. Sin él, todas las herramientas del modo. |
| `mode` | `plan` o `build`. |
| `permission` | `ask`, `auto`, `full` o `read_only`. |
| `model` | Nombre de un modelo de Ollama o ruta absoluta de un GGUF. Sin él, el modelo de la conversación. |
| `max_steps` | 1 a 1024. |
| `temperature` | 0 a 5. |

El texto después del frontmatter son las instrucciones del agente y no puede estar vacío. Los demás campos se ignoran. Un agente nunca obtiene más de lo que permite la sesión: un agente `plan` nunca cambia archivos, un turno de Plan sigue siendo de solo lectura y `permission` solo puede hacer más estricto el nivel de `/permissions`. Cuando un agente usa otro modelo, Ferret muestra un aviso y carga ese modelo para su turno.

### Delegación

Con `delegate`, un agente pasa una tarea completa a otro agente. El agente delegado empieza sin la conversación: recibe solo sus instrucciones y la tarea. Se ejecuta dentro de los límites del turno que lo llamó y de su propio archivo, y no puede volver a delegar. Sus pasos aparecen bajo la llamada, los tres últimos salvo que Ctrl+T los expanda, y sus aprobaciones empiezan con su nombre. Quien llamó recibe su respuesta final, hasta 2 KiB, y los archivos que cambió con `edit`, `write` y `delete`; los archivos cambiados por comandos no se listan.

## Teclado

| Tecla | Acción |
|---|---|
| Enter | Enviar |
| Shift+Enter, Alt+Enter, Ctrl+J | Nueva línea |
| ↑ / ↓ | Prompts que enviaste, de cualquier conversación; ↓ después del más reciente restaura tu borrador |
| Inicio / Ctrl+A, Fin / Ctrl+E | Principio o final de la línea |
| Shift+Tab | Chat / Plan / Build |
| Alt+M | Selector de modelos |
| Alt+S | Ajustes de inferencia |
| ← | Centro de hilos: filtra por estado con Tab y agrupa por proyecto con g. Abrir, crear o eliminar espera a que termine la respuesta en curso |
| F2 | Avisos: k conservar · Esc descartar · Ctrl+O copiar |
| F3 | Buscar texto |
| Ctrl+T | Expandir la salida de comandos, herramientas y razonamiento |
| RePág / AvPág | Desplazar la conversación |
| Ctrl+O | Copiar la última respuesta en Markdown |
| y / n / a / s | En la aprobación de una herramienta: permitir, rechazar con un motivo opcional, permitir siempre esta herramienta, detener el turno |
| F6 / F7 | Aprobar o rechazar un plan o una operación con archivos |
| Esc | Interrumpir la respuesta o el comando |
| Ctrl+C / Ctrl+C Ctrl+C | Vaciar la entrada / salir |
| Ctrl+D × 2 | Eliminar la conversación |
| ? | Atajos de teclado |

El texto se ajusta y la entrada crece hasta seis líneas. Escribe `/` para filtrar comandos y pulsa Tab para completar. La conversación muestra Markdown con formato y resaltado de sintaxis; los delimitadores de bloque y las marcas de encabezado siguen visibles. Ctrl+O copia el Markdown original con los delimitadores y el nombre del lenguaje.

## Comandos

| Comando | Acción |
|---|---|
| `/chat`, `/plan`, `/build` | Elige el modo. |
| `/agent [NOMBRE]`, `/agents` | Elige o lista los agentes, como se describe en Agentes. |
| `/new`, `/clear` | Inicia una conversación nueva en Chat. |
| `/sessions`, `/resume` | Abre el centro de hilos: Tab/Shift+Tab filtrar · g agrupar · ↑/↓ · Enter · Esc · n nueva · Ctrl+D ×2 eliminar. |
| `/rename TÍTULO` | Cambia el nombre de la conversación. |
| `/delete confirm` | Elimina la conversación. |
| `/export ARCHIVO` | Guarda la conversación en Markdown en el directorio de trabajo. El archivo no debe existir. |
| `/retry`, `/regen` | Genera de nuevo la última respuesta. |
| `/edit TEXTO` | Sustituye tu último mensaje y genera de nuevo. |
| `/system TEXTO` | Define el mensaje de sistema de la conversación. |
| `/compact` | Resume los turnos antiguos con el modelo actual, como se describe en Velocidad y contexto. |
| `/undo` | Restaura los archivos cambiados por el último turno Build y elimina el turno, como se describe en Checkpoints. |
| `/bench` | Mide la velocidad del modelo actual, como se describe en Benchmark. |
| `/model`, `/gguf` | Abre el selector de modelos y su panel de nivel de razonamiento; `/gguf` muestra solo archivos GGUF. |
| `/default MODELO` | Guarda el modelo predeterminado. |
| `/import RUTA` | Añade al selector un archivo GGUF por su ruta absoluta. |
| `/forget RUTA` | Quita del selector un GGUF importado. El archivo se conserva. |
| `/inspect RUTA` | Muestra los metadatos de un archivo GGUF. |
| `/storage DIRECTORIO` | Cambia el directorio de modelos (ruta absoluta). |
| `/devices` | Muestra las versiones de los runtimes, los dispositivos de llama.cpp y la memoria. |
| `/set`, `/settings` | Ajustes de inferencia, descritos más abajo. |
| `/permissions` | Elige el nivel de permisos de Build. |
| `/cd [DIRECTORIO]` | Muestra o cambia el directorio de trabajo. |
| `/workspace DIRECTORIO` | Abre un directorio de proyecto en una conversación nueva. |
| `/read RUTA` | Muestra un archivo del proyecto, hasta 32 KiB. |

Otras entradas:

- `!comando` ejecuta un comando del shell en el directorio de trabajo, por ejemplo `!pwd`. Su salida, hasta 32 KiB, aparece contraída bajo el comando, se guarda en la conversación y se envía con tu siguiente mensaje. Esc la interrumpe. No está disponible en Plan.
- `@path/to/file` adjunta un archivo del proyecto al mensaje.
- `#explorer tarea` envía el mensaje a un agente.
- `$example` usa la skill `.agents/skills/example/SKILL.md`. Las sugerencias salen de `AGENTS.md` y de la carpeta de skills del proyecto.

Cada inicio abre una conversación nueva. Al reanudar una conversación de otro directorio, Enter cambia a su directorio y Esc cancela.

### Checkpoints

Antes de cada turno Build, Ferret registra los archivos del proyecto y, después del turno, los vuelve a registrar. `/undo` restaura los archivos cambiados por el turno más reciente que aún tiene checkpoint y elimina ese turno y los mensajes posteriores de la conversación. Repetir `/undo` retrocede un turno más. Un archivo cambiado después del turno, por ejemplo en tu editor, se conserva y se lista. Ferret guarda los 20 últimos checkpoints de cada conversación.

En un repositorio Git, los checkpoints son commits en `refs/ferret/` hechos con un índice aparte: tu índice, tus ramas y tu stash no cambian. En otros directorios, Ferret copia hasta 2000 archivos y 64 MiB en `$XDG_STATE_HOME/argvus/ferret/checkpoints/`, omitiendo `.git`, `target` y `node_modules`. Los archivos cambiados por comandos fuera del proyecto no se restauran.

### Benchmark

`/bench` envía el mismo prompt al modelo actual, genera 128 tokens con temperatura 0 y semilla 1 y muestra la velocidad del prompt y de la generación. Cada ejecución se guarda con los ajustes de arranque del modelo, y el resultado muestra las cinco últimas ejecuciones del mismo modelo con el cambio de velocidad, para comparar valores de `/set`.

## Modo headless

`-p TAREA` ejecuta un turno sin la interfaz, para scripts y Makefiles:

```bash
argvus ferret -p "Revisa los cambios sin confirmar" --agent reviewer --permission read-only
git diff | argvus ferret -p - --mode plan
```

| Opción | Valores |
|---|---|
| `-p`, `--prompt` | La tarea. `-` la lee de la entrada estándar. |
| `--agent` | El nombre de un agente. |
| `--mode` | `chat`, `plan` o `build`. Predeterminado: `build`. |
| `--permission` | `ask`, `auto`, `full` o `read-only`. Predeterminado: `ask`. |
| `--model` | Un modelo de Ollama o una ruta absoluta de GGUF. Predeterminado: el modelo predeterminado guardado. |
| `--workspace` | El directorio del proyecto. Predeterminado: el directorio actual. |

La respuesta va a la salida estándar; las llamadas a herramientas, los pasos de los agentes delegados y los avisos van a la salida de error. Nadie puede aprobar una llamada, así que las llamadas que pedirían confirmación se rechazan y el modelo recibe el motivo; elige con `--permission` lo que la tarea necesita. La conversación no se guarda. El código de salida es 0 cuando el turno termina con una respuesta, 1 cuando se detiene o falla y 2 con opciones no válidas o sin modelo.

## Ajustes de inferencia

Los valores que no defines usan los predeterminados del modelo y del runtime, como en `llama-cli` y `ollama run`, y no se envían. Ferret solo fija el contexto: 4096 tokens en Chat y 8192 en Plan y Build, salvo que elijas otro valor.

### El comando /set

```text
/set --temp=0.7 -c=4096            define valores con las flags de llama.cpp
/set temperature=0.7 context=4096  o con los nombres de los ajustes
/set reset --temp                  borra un valor
/set reset all                     borra todos los valores globales
/set                               abre la pantalla de ajustes
```

Cada valor necesita `=`, y una línea puede definir varios valores. `/set` cambia los valores globales y después muestra el comando equivalente. Con un modelo de Ollama, `-c`, `-t`, `-ngl` y `-b` definen `num_ctx`, `num_thread`, `num_gpu` y `num_batch`. `extra_args` toma el resto de la línea, por ejemplo `/set extra_args=--no-warmup --mlock`.

La forma posicional `/set Vulkan0 3 4 2048 0.7 512 0.95 40 1.1 -` sigue funcionando, pero está obsoleta.

### Pantalla de ajustes

`Alt+S`, `/settings` o `/set` sin argumentos abre la pantalla de ajustes. Cada fila muestra el valor, su flag y su origen: predeterminado del modelo, predeterminado de Ferret, global o este modelo. Las filas que el runtime actual no usa aparecen atenuadas. La parte inferior muestra el comando equivalente.

| Tecla | Acción |
|---|---|
| ↑ / ↓, RePág / AvPág, Inicio / Fin | Moverse |
| Enter | Editar el valor; Enter aplica, Esc cancela y un valor vacío lo borra |
| ← / → | Elegir entre los valores permitidos o los dispositivos detectados |
| Supr, Retroceso | Borrar el valor |
| Tab | Alternar entre los valores globales y los del modelo actual |
| Ctrl+S | Guardar |
| Ctrl+O | Copiar el comando `llama-server` equivalente o las opciones de Ollama |
| Esc | Cerrar; con cambios sin guardar, Enter los descarta y cualquier otra tecla sigue editando |

Los valores de un modelo sustituyen a los globales solo para ese modelo. Los modelos GGUF se identifican por su ruta y los de Ollama por su nombre.

### Ajustes de arranque (llama.cpp)

Son opciones de `llama-server`. Un cambio reinicia `llama-server` con el siguiente mensaje.

| Ajuste | Flags | Valores | Significado |
|---|---|---|---|
| `device` | `--device`, `-dev` | `none` o nombres separados por comas, como `Vulkan0` | Dispositivos usados en la inferencia. `none` usa solo la CPU. |
| `gpu_layers` | `-ngl`, `--gpu-layers`, `--n-gpu-layers` | número, `auto`, `all` | Capas del modelo situadas en la GPU. |
| `threads` | `-t`, `--threads` | 1 o más | Hilos de CPU para generar. |
| `threads_batch` | `-tb`, `--threads-batch` | 1 o más | Hilos de CPU para leer el prompt. |
| `context` | `-c`, `--ctx-size` | 256 a 4194304 | Tamaño del contexto en tokens. Predeterminado: 4096 en Chat, 8192 en Plan y Build. |
| `batch` | `-b`, `--batch-size` | 1 o más | Tamaño lógico del lote al leer el prompt. |
| `ubatch` | `-ub`, `--ubatch-size` | 1 o más | Tamaño físico del lote. |
| `flash_attn` | `-fa`, `--flash-attn` | `on`, `off`, `auto` | Flash attention. |
| `cache_type_k` | `-ctk`, `--cache-type-k` | `f32`, `f16`, `bf16`, `f8_e4m3`, `q8_0`, `q4_0`, `q4_1`, `iq4_nl`, `q5_0`, `q5_1` | Tipo de datos de la caché K. Los tipos cuantizados usan menos memoria. |
| `cache_type_v` | `-ctv`, `--cache-type-v` | los mismos que `cache_type_k` | Tipo de datos de la caché V. |
| `load_mode` | `-lm`, `--load-mode` | `auto`, `none`, `mmap`, `mlock`, `mmap+mlock`, `dio` | Cómo se carga en memoria el archivo del modelo. |
| `extra_args` | — | argumentos de `llama-server` | Otras opciones de `llama-server`. |

### Ajustes de muestreo (llama.cpp y Ollama)

Estos valores viajan con cada petición y se aplican desde el siguiente mensaje, sin reinicio.

| Ajuste | Flags | Valores | Significado |
|---|---|---|---|
| `temperature` | `--temp`, `--temperature` | 0 a 5 | Aleatoriedad de la respuesta. Los valores bajos son más predecibles. |
| `top_k` | `--top-k` | 0 a 100000 | Elige solo entre los k tokens más probables. 0 lo desactiva. |
| `top_p` | `--top-p` | 0 a 1 | Elige entre los tokens más probables hasta esa probabilidad total. |
| `min_p` | `--min-p` | 0 a 1 | Descarta los tokens menos probables que esa fracción del token más probable. |
| `typical_p` | `--typical`, `--typical-p` | 0 a 1 | Muestreo localmente típico. 1 lo desactiva. |
| `repeat_penalty` | `--repeat-penalty` | 0 a 5 | Penalización de tokens repetidos. 1 la desactiva. |
| `repeat_last_n` | `--repeat-last-n` | -1 o más | Tokens recientes revisados para detectar repeticiones. -1 usa todo el contexto. |
| `presence_penalty` | `--presence-penalty` | -2 a 2 | Penalización de los tokens que ya aparecieron. |
| `frequency_penalty` | `--frequency-penalty` | -2 a 2 | Penalización que crece con la frecuencia de un token. |
| `seed` | `-s`, `--seed` | 0 a 4294967295 | Semilla aleatoria. La misma semilla y los mismos valores repiten la respuesta. |
| `max_tokens` | `-n`, `--n-predict`, `--predict` | 1 o más, menor que el contexto | Longitud máxima de la respuesta. Se envía a Ollama como `num_predict`. |

### Ajustes de Ollama

| Ajuste | Flags | Valores | Significado |
|---|---|---|---|
| `num_ctx` | `-c` con un modelo de Ollama | 256 a 4194304 | Tamaño del contexto. Predeterminado: 4096 en Chat, 8192 en Plan y Build. |
| `num_gpu` | `-ngl` con un modelo de Ollama | -1 o más | Capas situadas en la GPU. |
| `num_thread` | `-t` con un modelo de Ollama | 1 o más | Hilos de CPU. |
| `num_batch` | `-b` con un modelo de Ollama | 1 o más | Tamaño del lote al leer el prompt. |
| `keep_alive` | — | duración como `5m`, `1h`, `0` o `-1` | Tiempo que Ollama mantiene el modelo cargado. `-1` lo mantiene siempre cargado. |

### Ajustes del agente (Plan y Build)

| Ajuste | Flags | Valores | Significado |
|---|---|---|---|
| `max_steps` | — | 1 a 1024 | Pasos del modelo que puede dar un turno de Plan o Build. Predeterminado: 16. |

Un turno también se detiene cuando el modelo pide la misma llamada de herramienta, con los mismos argumentos, por tercera vez.

### Ajustes del shell (Build)

Estos valores son globales: un modelo no puede sustituirlos.

| Ajuste | Flags | Valores | Significado |
|---|---|---|---|
| `shell_allow` | — | comandos separados por comas, como `cargo check, cargo test, git status, git diff` | Comandos que se ejecutan en el sandbox sin confirmación: en Automático incluso con red, en Solo lectura aunque los comandos normalmente pregunten. Un comando coincide cuando sus primeras palabras son una entrada y no contiene `;`, `&`, `\|`, `>`, `<`, acento grave ni `$(`. Vacío de forma predeterminada. |
| `ro_binds` | — | directorios separados por comas, como `~/.cargo/bin, ~/.rustup` | Directorios montados en solo lectura en el sandbox, en la misma ruta. `~/` es tu directorio personal. Sus directorios `bin` van primero en `PATH`. |

En `/set`, una lista toma las palabras siguientes hasta el próximo ajuste, por ejemplo `/set shell_allow=cargo check, cargo test`.

### Argumentos que controla Ferret

Ferret siempre inicia `llama-server` con el modelo, `--host 127.0.0.1`, un puerto libre, una clave de API aleatoria, `--offline`, `--no-webui`, `--jinja`, `--parallel 1` y `--no-context-shift`. `extra_args` rechaza las opciones que abren el servidor a la red, activan su interfaz web, sus herramientas o su agente, o cargan otro modelo, como `--host`, `--port`, `--api-key`, `-m` y `-hf`. Una opción que tiene su propio ajuste, como `-c`, se rechaza indicando el nombre de ese ajuste.

### Razonamiento

| Ajuste | Flags | Valores | Significado |
|---|---|---|---|
| `effort` | — | `off`, `on`, `low`, `medium`, `high` | Nivel de razonamiento para Ollama y llama.cpp. Se define en el grupo Razonamiento de los ajustes o con `/set effort=high`; `reasoning` y `think` son alias. |

Algunos modelos, como `qwen3`, razonan antes de responder y transmiten primero ese razonamiento. Ferret lo muestra en directo en un bloque atenuado "Pensando…" con las últimas seis líneas. Cuando empieza la respuesta, el bloque se pliega en una línea, "Razonamiento · N líneas · Ctrl+T", y Ctrl+T lo despliega. Ferret no guarda el razonamiento ni lo envía de vuelta al modelo. Plan y Build lo muestran en cada paso; el razonamiento de los agentes delegados permanece oculto. Para respuestas más rápidas con un modelo de Ollama, desactívalo con `/set effort=off` o en los ajustes (Alt+S). En modo headless, Ferret escribe el aviso "Pensando…" en la salida de error cuando el modelo empieza a razonar; el razonamiento en sí no se imprime.

Al elegir un modelo que admite un nivel de razonamiento, se abre el panel «Selecciona el nivel de razonamiento de <model>». Enter guarda el nivel como predeterminado de ese modelo para todas las conversaciones y descarta una elección hecha solo para la conversación actual. `s` lo usa solo en la conversación actual; se guarda con ella y se mantiene al reanudarla. Esc vuelve a la lista de modelos. «(predeterminado)» marca el valor propio del modelo y «(actual)» el nivel en uso. Los modelos sin control de razonamiento se seleccionan directamente. Los niveles dependen del modelo: gpt-oss admite bajo, medio (predeterminado) y alto; los modelos de razonamiento como qwen3 admiten desactivado y activado (predeterminado activado); los demás no reciben ningún ajuste. Un nivel no admitido se ajusta: activado pasa al predeterminado del modelo, desactivado en gpt-oss pasa a bajo (gpt-oss no puede dejar de razonar) y cualquier nivel en un modelo desactivado/activado pasa a activado. El nivel efectivo es la elección de la conversación, luego el ajuste del modelo y después el global.

### Velocidad y contexto

Tras cada respuesta, la línea de estado muestra `[ Prompt: … t/s | Generation: … t/s ]`, como `llama-cli`, y el contexto en uso. Cuando una conversación ya no cabe en el contexto, Ferret deja fuera de la petición los turnos más antiguos y muestra un aviso. Siguen en la conversación guardada. Ferret reserva `max_tokens`, o una cuarta parte del contexto, para la respuesta.

En Plan y Build, Ferret primero sustituye los resultados de herramientas más antiguos por una nota breve que indica al modelo cómo volver a leerlos, y mantiene completo el resultado más reciente; solo después deja turnos fuera. Si no defines el contexto, Plan y Build usan 8192 tokens. Un valor inferior a 8192 que hayas definido muestra un aviso en Plan y Build: Alt+S abre los ajustes para aumentarlo.

`/compact` pide al modelo actual un resumen de todos los turnos excepto los dos últimos. Las solicitudes siguientes envían el resumen en lugar de esos turnos, y un nuevo `/compact` lo amplía. La conversación guardada conserva todos los mensajes; editar o regenerar un mensaje resumido elimina el resumen.

## Permisos

`/permissions` elige lo que puede hacer Build:

- **Preguntar**: confirmar el acceso a la red y fuera del proyecto. Los comandos se ejecutan en un sandbox de Bubblewrap sin red.
- **Automático**: como Preguntar, y además ejecuta con red y sin confirmación los comandos de `shell_allow`.
- **Acceso total**: ejecutar las herramientas de Build sin confirmación, directamente con tu cuenta, salvo para archivos fuera del directorio de trabajo.
- **Solo lectura**: confirmar los cambios en archivos y los comandos. Los comandos ven el proyecto en solo lectura; los de `shell_allow` se ejecutan sin confirmación.

Eliminar un archivo, sobrescribir un archivo modificado y cualquier archivo fuera del directorio de trabajo siempre piden confirmación. En la aprobación, y o F6 permite; n rechaza y deja escribir un motivo que el modelo lee (Enter lo envía, F7 rechaza sin motivo); a permite la misma herramienta por el mismo motivo hasta que inicies o abras otra conversación o cambies el directorio de trabajo; s detiene el turno. En el sandbox, el directorio personal está vacío salvo por los directorios de `ro_binds`, Cargo usa un `CARGO_HOME` temporal, y `/etc/ssl` y `/etc/ld.so.cache` están disponibles. La aprobación de una edición o de la sustitución de un archivo muestra el cambio como diff, hasta 40 líneas. En la conversación, los cambios de archivos muestran solo la operación y la ruta; Ctrl+T muestra los resultados de las herramientas. Cambiar el directorio de trabajo devuelve el permiso a Preguntar.

## Archivos y configuración

- Conversaciones, historial de prompts (los 1000 más recientes) y resultados de `/bench` (SQLite): `$XDG_DATA_HOME/argvus/ferret/history.sqlite3` (`~/.local/share/argvus/ferret/history.sqlite3`).
- Checkpoints fuera de Git: `$XDG_STATE_HOME/argvus/ferret/checkpoints/` (`~/.local/state/argvus/ferret/checkpoints/`).
- Hooks del proyecto: `.agents/hooks.json` en un proyecto con `AGENTS.md`.
- Modelos gestionados: `$XDG_DATA_HOME/argvus/ferret/models/`.
- Configuración de ARGVUS: `~/.config/argvus/config/extensions.json`, en `ferret`:
  - `default_model`: el modelo seleccionado al iniciar;
  - `model_directory`: el directorio de modelos;
  - `inference`: los ajustes de inferencia globales;
  - `models`: los valores de cada modelo;
  - `shell`: `allow` y `ro_binds`, los ajustes del shell;
  - `mcp`: los servidores MCP, cada uno con `command`, `args`, `env` y `enabled`.

Los ajustes guardados por versiones anteriores se convierten en el siguiente inicio. Los valores iguales a los antiguos predeterminados se eliminan para que se apliquen los del modelo. Los datos de `$XDG_DATA_HOME/argvus/prompt` se mueven a `$XDG_DATA_HOME/argvus/ferret`.

## Solución de problemas

- **Ferret indica que falta `argvus-ai`**: instálalo con `sudo pacman -S argvus-ai`.
- **No aparece ninguna GPU en `llama-server --list-devices`**: instala `ggml-vulkan` y el controlador Vulkan de tu GPU, y comprueba `vulkaninfo --summary`.
- **`llama-server` no arranca o se queda sin memoria**: reduce `-ngl` o el contexto (`-c`), o usa `-ctk=q8_0 -ctv=q8_0`. `--device=none` funciona en la CPU.
- **Un modelo de Ollama no aparece en el selector**: descárgalo con `ollama pull` y comprueba con `ollama --version` que Ollama es 0.40 o posterior.
- **Ferret indica que el último mensaje supera el contexto**: aumenta el contexto con `-c` o acorta el mensaje.
