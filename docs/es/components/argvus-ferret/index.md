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

El texto se ajusta automáticamente hasta seis líneas visibles. Durante la planificación aparece Plan mode junto a los avisos. Shift+Tab cambia de modo.

`?` → `Ctrl+T` · `F3` · `PgUp` / `PgDn` · `@path/to/file` · `Alt+M` (`/models`)

El selector se abre al pie de la pantalla. Un punto marca el modelo actual. La segunda columna muestra los metadatos GGUF o los detalles de Ollama disponibles.

La salida del shell aparece contraída bajo el comando. Ctrl+T la expande. Las sugerencias usan AGENTS.md y la carpeta de skills del proyecto.

La conversación muestra Markdown con formato y resalta la sintaxis de los bloques de código reconocidos. `Ctrl+O` copia el Markdown original con los delimitadores y el nombre del lenguaje.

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

Las sesiones se abren en Build. Plan lee archivos y presenta un plan en Markdown.

- Sesiones (SQLite) — `$XDG_DATA_HOME/argvus/ferret/history.sqlite3` (`~/.local/share/argvus/ferret/history.sqlite3`).
- Modelos gestionados — `$XDG_DATA_HOME/argvus/ferret/models/`.
- Configuración compartida de ARGVUS — `~/.config/argvus/config/extensions.json` → `ferret.default_model`, `ferret.model_directory`, `ferret.inference`.

`$XDG_DATA_HOME/argvus/prompt` → `$XDG_DATA_HOME/argvus/ferret`.
