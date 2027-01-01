---
title: Gráficos y máquinas virtuales
description: Diagnosticar fallos de renderizado en sesiones de Hyprland.
---

Empiece con los comandos de diagnóstico, en una terminal de la sesión que falla:

```sh
systemd-detect-virt --vm
argvus virtualization environment
eglinfo -B
```

- `systemd-detect-virt --vm` muestra el hipervisor, o `none` en hardware físico.
- `argvus virtualization environment` muestra las variables que exporta la sesión: `ARGVUS_VIRTUALIZATION`, `ARGVUS_VM_RENDERER` y `AQ_NO_MODIFIERS`. Con renderizado por software, también muestra `LIBGL_ALWAYS_SOFTWARE` y `ARGVUS_LOW_POWER`.
- `eglinfo -B` muestra el renderizador. Un nombre de GPU indica renderizado por hardware. `llvmpipe` indica renderizado por software.

## Renderizado por software en una máquina virtual

`ARGVUS_VM_RENDERER=software` significa que la máquina virtual no tiene aceleración 3D utilizable. Habilite la aceleración 3D en la configuración del hipervisor y reinicie la máquina virtual. Después, ejecute de nuevo `eglinfo -B`.

## Grabación de pantalla

`gpu-screen-recorder` no funciona con renderizado por software (llvmpipe). En ese caso, ARGVUS muestra un mensaje. Habilite la aceleración 3D en la máquina virtual para grabar la pantalla.

## Forzar un renderizador

Para elegir el renderizador usted mismo, defina `ARGVUS_VM_RENDERING` en `/etc/environment` como `software` o `hardware` y reinicie. Use `auto`, el predeterminado, para volver a la detección. No defina `LIBGL_ALWAYS_SOFTWARE` en `user.lua` como solución: solo afecta a los programas abiertos después, no al compositor. Consulte [Máquinas virtuales](/docs/user-guide/virtual-machines/).

No fuerce el renderizado por software en hardware físico sin confirmar que la pila gráfica lo requiere.
