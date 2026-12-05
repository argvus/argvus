# ARGVUS Ferret

ARGVUS Ferret ofrece chat local con modelos GGUF y Ollama. Instale el paquete opcional `argvus-ai` para mostrarlo en el lanzador y en el menú de IA.

```bash
argvus ferret
argvus ferret --workspace /path/to/project
```

```text
/models
```

`Enter` enviar · `Shift+Enter` nueva línea · `F2` Avisos · `?` atajos · `← / /resume` conversaciones.

Cada inicio abre una conversación nueva. Usa `/sessions` para retomar otra. Enter confirma el cambio de directorio y Esc lo cancela.

- Directorio de trabajo — `/cd ../` · `!pwd`
- Eliminar conversación — `/sessions` → `Ctrl+D` → `Ctrl+D`
- Historial de entrada — `↑` / `↓`
- Borrar / Salir — `Ctrl+C` / `Ctrl+C Ctrl+C`
- `.agents/skills/example/SKILL.md` → `$example`

Escribe `/` para filtrar comandos y pulsa Tab para completar. Un comando como `!pwd` se ejecuta en el shell local. Su salida (hasta 32 KiB) se guarda en la conversación y se envía como contexto con el siguiente mensaje. Esc interrumpe la ejecución.

El texto se ajusta automáticamente hasta seis líneas visibles. Junto a los avisos aparece el modo actual (Chat, Plan o Build). Shift+Tab recorre los modos y `/chat`, `/plan` y `/build` eligen uno.

`?` → `Ctrl+T` · `F3` · `PgUp` / `PgDn` · `@path/to/file` · `Alt+M` (`/models`)

El selector se abre al pie de la pantalla. Un punto marca el modelo actual. La segunda columna muestra los metadatos GGUF o los detalles de Ollama disponibles.

La salida del shell aparece contraída bajo el comando. Ctrl+T la expande. Las sugerencias usan AGENTS.md y la carpeta de skills del proyecto.

La conversación muestra Markdown con formato y resalta la sintaxis de los bloques de código reconocidos. Los delimitadores de bloque y las marcas de encabezado siguen visibles. `Ctrl+O` copia el Markdown original con los delimitadores y el nombre del lenguaje.

Plan permite consultar archivos. F6 implementa la propuesta en Build, que puede crear y editar archivos. Ctrl+T muestra los resultados.

Eliminar archivo / Sobrescribir archivo modificado → `F6` Aprobar · `F7` Rechazar.

`/sessions` · Detalles de sesión · ↑/↓ · Enter · Esc · n · Ctrl+D ×2.

`F2` — Avisos. k Conservar · Esc Descartar · Ctrl+O Copiar.

`/permissions` — Permisos

- **Preguntar** — Confirmar el acceso a la red y al exterior.
- **Automático** — Permitir una consulta de red predefinida.
- **Acceso total** — Ejecutar herramientas de Build sin confirmación.
- **Solo lectura** — Confirmar cambios en archivos.

Las ediciones de archivos muestran solo la operación y la ruta.

## Sesiones y ajustes

Las conversaciones nuevas se abren en Chat, que envía solo tus mensajes y los valores que definiste, como `llama-cli` y `ollama run`: sin herramientas ni instrucciones de Ferret. Plan lee archivos y presenta un plan en Markdown, y Build puede modificar archivos. Cada conversación conserva su modo; las conversaciones anteriores se abren en Chat. `/regen` repite la última respuesta y `/clear` inicia una conversación nueva.

- Sesiones (SQLite) — `$XDG_DATA_HOME/argvus/ferret/history.sqlite3` (`~/.local/share/argvus/ferret/history.sqlite3`).
- Modelos gestionados — `$XDG_DATA_HOME/argvus/ferret/models/`.
- Configuración compartida de ARGVUS — `~/.config/argvus/config/extensions.json` → `ferret.default_model`, `ferret.model_directory`, `ferret.inference`, `ferret.models`.

`$XDG_DATA_HOME/argvus/prompt` → `$XDG_DATA_HOME/argvus/ferret`.

## Ajustes de inferencia

`Alt+S`, `/settings` o `/set` sin argumentos abre la pantalla de ajustes. Los valores que no definas usan los predeterminados del modelo y del runtime, como en `llama-cli` y `ollama run`. Ferret solo fija el contexto, que por defecto es de 4096 tokens.

- `/set -c=2048 -t=4 -ngl=4 --temp=0.7` define valores con las flags de llama.cpp o con nombres largos como `context=2048`. `/set reset --temp` y `/set reset all` los borran. Con un modelo de Ollama, `-c`, `-t` y `-ngl` definen `num_ctx`, `num_thread` y `num_gpu`.
- La pantalla muestra cada valor, su flag y su origen. `Tab` alterna entre los valores globales y los del modelo actual. `Ctrl+S` guarda y `Ctrl+O` copia el comando `llama-server` equivalente o las opciones de Ollama.
- Cambiar un valor de arranque reinicia `llama-server` con el siguiente mensaje. `extra_args` pasa otras flags de `llama-server`, salvo las que abren la red o sustituyen el modelo.
- Tras cada respuesta, la línea de estado muestra `[ Prompt: … t/s | Generation: … t/s ]` y el contexto en uso.
- La forma posicional `/set Vulkan0 3 4 2048 0.7 512 0.95 40 1.1 -` sigue funcionando, pero está obsoleta. Los ajustes guardados se convierten en el siguiente inicio y los valores predeterminados ya no se envían.
