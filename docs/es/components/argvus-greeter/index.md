---
title: Recepcionista
description: El saludador de inicio de sesión que greetd inicia, se envió en el paquete argvus.
---
`argvus-greeter` es el saludo de inicio de sesión para greetd. Es un frontend de terminal centrado en el teclado que descubre las sesiones de Wayland instaladas, muestra las cuentas con sus avatares y aplica el tema ARGVUS activo para la cuenta seleccionada.

Es parte del paquete `argvus`, el único paquete del escritorio. Su código fuente se encuentra en `crates/argvus-greeter` del repositorio `argvus`, como miembro del espacio de trabajo raíz de Cargo, y se construye junto con el resto de `argvus`.

El saludo no autentica a los usuarios por sí mismo. greetd maneja la autenticación a través de PAM. El lanzador abre el saludo con `argvus tui-terminal`, por lo que el saludo no necesita un programa de terminal separado.

Los archivos de configuración del saludo se instalan bajo `/etc/argvus`. Usa `argvus greeter-setup --help` para ver las opciones de configuración que el paquete proporciona. `--enable` y `--now` vuelven a instalar `/etc/greetd/config.toml`, pero conservan una sección `[initial_session]` existente (el inicio de sesión automático configurado en **System Administration > Users & Groups > Users**) e imprimen `Kept automatic login from the previous greetd config`. Para el flujo de inicio de sesión, consulta [Sessions](/docs/user-guide/sessions/).

Las sesiones se descubren en `/usr/share/wayland-sessions` y `/usr/share/xsessions`. Las sesiones X11 solo aparecen cuando `startx` (paquete `xorg-xinit`) y `Xorg` (paquete `xorg-server`) están instalados, y se inician mediante `startx`. Los directorios y entradas de sesión que no se pueden leer se omiten y se registran, así que un archivo `.desktop` defectuoso no oculta a los demás. `XDG_CURRENT_DESKTOP` recibe todos los `DesktopNames` de la sesión unidos con `:`, y `XDG_SESSION_DESKTOP` recibe el primero.

El valor `default` de la sección `[session]` de `greeter.toml` selecciona exactamente una sesión: primero por id (el nombre del archivo `.desktop`), luego por nombre y después por `DesktopNames`. Por ejemplo, `default = "hyprland"` selecciona Hyprland normal, no ARGVUS. Si `default` es `argvus` y la sesión ARGVUS no está instalada, se selecciona otra sesión de Hyprland.

Un `greeter.toml` no válido o ilegible no impide el inicio de sesión: el saludo usa los valores predeterminados y muestra una advertencia en la línea de estado. Los catálogos de traducción que faltan recurren al inglés integrado. Si la pantalla de inicio de sesión se cierra inesperadamente, se vuelve a abrir. Tras cinco fallos seguidos, el compositor del saludo termina y greetd vuelve a iniciar el saludo; una pantalla de inicio de sesión que haya funcionado al menos 60 segundos reinicia el contador.

El socket de transferencia de inicio de sesión autoriza a cada cliente con credenciales de par del kernel. Solo root, el propietario del asistente y la cuenta autenticada por greetd pueden enviar comandos de control. A otras cuentas locales se les niega el acceso aunque el socket permita conexiones entre usuarios. Un marco DRM preparado se comparte con el descriptor que adquiere el master; el asistente espera ese descriptor antes de hacerse cargo de la pantalla. El indicador se muestra en todos los monitores activos.

Cuando el campo de autenticación está enfocado, los caracteres imprimibles (incluyendo `j` y `k`) ingresan en la respuesta. Tab y Shift-Tab mueven el enfoque; Backspace elimina el último carácter. Esto se aplica a solicitudes secretas y no secretas.

Esc borra el texto escrito. Si no hay texto, Esc cancela el intento de inicio de sesión en curso, incluso mientras PAM sigue trabajando, y lleva el foco a la lista de cuentas. Cuando la sesión ya se está iniciando, el intento ya no se puede cancelar. Elegir otra cuenta u otra sesión mientras hay un intento abierto cancela ese intento, de modo que una contraseña nunca se envía a la cuenta seleccionada anteriormente.

Ctrl+U borra el campo de autenticación; las demás combinaciones con Ctrl, Alt o Super no escriben nada. Los mensajes de PAM, como una cuenta bloqueada y los minutos que faltan para desbloquearla, permanecen visibles junto con el resultado del intento. Los errores comunes de PAM (cuenta bloqueada o caducada, contraseña caducada, demasiados intentos e inicio de sesión no permitido) se traducen.

Al iniciarse, la pantalla de inicio de sesión aplica al compositor el teclado configurado en el sistema. Los ajustes del teclado se toman primero de los valores `XKB*` de `/etc/vconsole.conf`, después de `/etc/X11/xorg.conf.d/00-keyboard.conf` y, por último, de `KEYMAP` en `/etc/vconsole.conf`, convertido con `/usr/share/systemd/kbd-model-map`. Esto ocurre solo mientras `/etc/argvus/hyprland-argvus-greeter.lua` siga con `kb_layout = "us"` y sin variante. Otra distribución, o una variante configurada allí, se conserva. Si el sistema no tiene nada configurado o la aplicación falla, la distribución no cambia y el inicio de sesión continúa. Para cambiar el teclado de inicio de sesión, ejecuta, por ejemplo, `localectl set-x11-keymap br abnt2`; el nuevo teclado se usa la próxima vez que se inicie la pantalla de inicio de sesión.

El campo de contraseña muestra un icono de teclado y el nombre de la distribución activa en su esquina inferior derecha, por ejemplo `Portuguese (Brazil)`. Mientras Bloq Mayús está activado, la advertencia "Bloq Mayús activado" reemplaza el nombre de la distribución junto al icono. El aviso se actualiza en medio segundo aproximadamente. Si el compositor no informa de ningún teclado, no se muestra nada.

La lista de cuentas se desplaza para mantener visible la cuenta seleccionada mientras navegas o redimensionas la terminal.
