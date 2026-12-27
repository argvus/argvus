---
title:
description: Abre el terminal ARGVUS y los perfiles de la aplicación de terminal.
---
Abre la terminal configurada con:

```sh
argvus --terminal
```
`argvus terminal` (un subcomando de `argvus`) proporciona la integración del terminal y la configuración de Kitty. `argvus-app-profiles` suministra perfiles para aplicaciones de terminal como Superfile y Yazi; no proporciona el despachador `argvus`.

`argvus-config` proyecta el tema en `data/generated/terminal/`, y `argvus --yazi` y `argvus --spf` leen su configuración desde los árboles proyectados `data/generated/yazi/` y `data/generated/superfile/` en lugar de desde copias materializadas en su directorio personal. Una sobrescritura completa nativa en el propio directorio de configuración de la aplicación aún prevalece, por lo que puede reemplazar el árbol proyectado con su propia configuración.

Los cambios de tema regeneran los archivos derivados de Kitty bajo `$XDG_CACHE_HOME/argvus/argvus-terminal`. El generador serializa las actualizaciones y reemplaza cada archivo de manera atómica. Si el terminal aún no se abre, inspeccione el tema activo y regenere la caché con:

```sh
argvus config get /appearance/theme --raw
argvus terminal --apply
argvus terminal --print-config
```
El terminal lee primero el tema gestionado y el acento de `$XDG_CONFIG_HOME/argvus/config.json`. Los archivos heredados `.active-theme` y `.accent-color` siguen siendo recursos de respaldo para instalaciones más antiguas.

## Transparencia y desenfoque

En **Centro de Control → Apariencia → Terminal**, configura **Transparencia** y **Desenfoque** de manera independiente de `0%` a `100%`. Los cambios se aplican con el botón **Aplicar** y regeneran el perfil de Kitty bajo `$XDG_CACHE_HOME/argvus/argvus-terminal`; las ventanas existentes de Kitty reciben la configuración actualizada a través de una recarga.

`0%` mantiene el fondo opaco y `100%` lo hace completamente transparente. El desenfoque utiliza el radio de desenfoque de fondo soportado por Kitty y solo tiene un efecto visible cuando la ventana es transparente.

## Notificación de comando de larga duración

Los comandos que se ejecutan durante 30 segundos o más envían una notificación cuando terminan, siempre que la ventana del terminal no esté enfocada. La notificación utiliza `notify_on_cmd_finish` de Kitty con la integración de shell que ya está habilitada, por lo que `~/.zshrc` y `~/.bashrc` no necesitan cambios. El umbral de 30 segundos está fijado en la configuración de Kitty.

## Modo de Aplicación TUI

ARGVUS Control Center y los pop-ups TUI de la barra de tareas usan `argvus tui-terminal` con un perfil de aplicación dedicado de Kitty. Hereda el tema y la fuente activos de ARGVUS, asigna una clase de ventana estable y se cierra con su proceso hijo en lugar de abrir un shell. Control Center oculta las pestañas y tiene valores independientes de Transparencia y Desenfoque; los pop-ups de monitor de la barra de tareas y de temperatura usan una barra de pestañas inferior para su título localizado `Press q to close`. El lanzador acepta `--title TITLE` para establecer un título fijo de ventana y pestaña en Kitty. El terminal normal mantiene sus pestañas y configuraciones.

Cuando LANG está ausente en el entorno del lanzador, `argvus terminal` suministra la configuración regional personal de `$XDG_CONFIG_HOME/locale.conf` (inglés por defecto) antes de que Kitty inicialice la composición del teclado. Se conservan las anulaciones existentes del entorno de la configuración regional. Reinicie Kitty después de actualizar: exportar LANG dentro de una shell existente no reinicializa la tabla de composición de Kitty.

Se eliminan de LC_ALL y LC_CTYPE vacíos heredados de la inicialización de la sesión en el entorno hijo de Kitty. De lo contrario, Kitty trata una configuración regional vacía como explícita y no puede cargar su tabla de composición, incluso con un LANG válido. Se conservan las anulaciones no vacías. Esto también se aplica a los nuevos perfiles y requiere volver a abrir Kitty después de actualizar el lanzador. La misma regla se aplica a las ventanas abiertas con `argvus tui-terminal` (aplicaciones TUI y el marco de los agentes de IA) y al analizador de uso de disco.

`SUPER + Q` y la × de la barra de título siguen la misma regla. Las aplicaciones TUI de ARGVUS, como Control Center, Password Generator, System Monitor, las ventanas emergentes del monitor de la barra de tareas, Snake, Disk Usage Analyzer y cada ventana abierta con el perfil `tui-app`, se cierran de inmediato, sin la confirmación de Kitty. Los terminales normales, SSH, `argvus keys`, la TUI de Git, los agentes de IA y los gestores de archivos de terminal (Yazi y Superfile) siguen pidiendo confirmación mientras algo se esté ejecutando, para no interrumpir una copia en curso. El lanzador pasa la anulación `confirm_os_window_close=0` por lanzamiento solo a estas ventanas dedicadas; no se escribe en el perfil compartido del terminal. `Esc` no cambia: vuelve o cancela un nivel, y cierra la ventana desde la primera pantalla.

Las ventanas de aplicaciones que ARGVUS abre en Kitty con el perfil predeterminado, el de monitor de la barra de tareas o el de Password Generator limitan la transparencia del fondo al 10 % para facilitar la lectura sobre contenido claro u oscuro. Esto incluye System Monitor, Password Generator y las ventanas independientes de Superfile y Yazi. El desenfoque sigue la configuración existente. Vuelve a abrir la ventana para aplicar el límite.

En Floating Windows, la × de la barra de título de ARGVUS cierra al instante las ventanas gestionadas de Kitty que solo contienen shells inactivos o aplicaciones ARGVUS reconocidas. Kitty pide confirmación si hay un agente de IA, un gestor de paquetes u otro comando desconocido activo, incluso en otra pestaña, división o en segundo plano. Vuelve a abrir Kitty tras actualizar. Si la integración no identifica la ventana, Kitty aplica su política habitual.
