---
title: Localización
description: Usa ARGVUS en inglés o portugués.
---

`argvus-i18n` proporciona los catálogos compartidos, el `argvus i18n validate` el comando y el QML módulo `org.argvus.i18n`. ARGVUS barcos 18 idiomas de interfaz: árabe, bengalí, alemán, inglés, español, francés, hindi, indonesio, italiano, japonés, coreano, portugués brasileño, portugués europeo, ruso, turco, urdu, vietnamita y chino simplificado.

Native ARGVUS aplicaciones y componentes de concha consumen los catálogos compartidos. Por lo tanto, una cadena traducida puede ser utilizada por más de un repositorio. árabe y urdu utilizan el diseño derecho a izquierda en el soporte GTK, Quickshell e interfaces terminales.

Use **Control Center → Preferencias → Idioma & Region → Idioma** para seleccionar el ARGVUS lenguaje de interfaz. Esto escribe `ARGVUS_LANGUAGE` a `$XDG_CONFIG_HOME/locale.conf` (normalmente `~/.config/locale.conf`). Por ejemplo, `ARGVUS_LANGUAGE=pt-PT` selecciona Portugués Europeo. Portugués brasileño`pt-BR`) es una opción separada. El catálogo de idiomas está instalado con ARGVUS, así que no depende de `locale-gen`.

El Panel de Control, la barra de tareas, la telemetría de widgets y el Dock cambian de idioma de inmediato. Iniciar una nueva sesión para aplicarla a los componentes del período de sesiones. La configuración separada **Regional Locale** escribe `LANG` y controla formatos regionales. Las aplicaciones gettext, como Nautilus, toman su idioma del idioma de ARGVUS, no de `LANG`. Requiere un sistema generado locale; permitiendo uno en `/etc/locale.gen` carreras `locale-gen` con autorización de administrador. El diseño de teclado, la variante y el teclado de consola son ajustes separados.

## When environment variables override the change

ARGVUS Solicitudes `ARGVUS_LANGUAGE` del usuario `locale.conf`. Si está ausente, resuelven la región `LANG` valor a un catálogo instalado. Las variables locales heredadas no anulan un explícito `ARGVUS_LANGUAGE` preferencia. Las aplicaciones gettext leen `LANGUAGE`, que la sesión define a partir de `ARGVUS_LANGUAGE` (el guion se convierte en guion bajo). Las demás aplicaciones de terceros siguen utilizando la configuración regional del sistema.

Inspeccione los valores efectivos con:

```sh
systemctl --user show-environment | rg '^(LANG|LC_|ARGVUS)='
locale
printf '%s\n' "$LANG"
localectl status
```

Mira eso. `~/.config/locale.conf` contiene un válido `ARGVUS_LANGUAGE=<catalog>` valor. Para cambiar el formato regional, utilice **Regional Locale** y seleccione un local generado. Tras cualquiera de los cambios de preferencia, el Panel de Control, la barra de tareas, la telemetría de widgets y el Dock recargan el idioma en el lugar de inmediato. Al cambiar cualquiera de ellas, el Control Center también actualiza el entorno de activación y cierra un Nautilus en ejecución, para que su próxima ventana se abra en el nuevo idioma (las ventanas abiertas de Nautilus se cierran; vuelva a abrirlo). También se actualiza el Hyprland en ejecución, así que las aplicaciones abiertas desde el lanzador o un atajo de teclado usan el nuevo idioma; las demás necesitan un nuevo inicio de sesión. Los fallos solo se registran. Otras aplicaciones en ejecución y los componentes de sesión siguen mostrando el idioma antiguo hasta que cierre y vuelva a iniciar sesión. Véase [Las variables de entorno](/docs/reference/environment-variables/) para los contratos técnicos y la precedencia.
