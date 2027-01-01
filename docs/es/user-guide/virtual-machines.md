---
title: Máquinas virtuales
description: Ejecute ARGVUS con hardware gráfico virtual.
---

ARGVUS detecta una máquina virtual con `systemd-detect-virt --vm`. Cuando esa herramienta no puede responder, lee los nombres del firmware (datos DMI). La detección no depende del controlador gráfico.

La pantalla de inicio de sesión y la sesión consultan `argvus virtualization environment`, así que ambas dibujan de la misma forma.

## Renderizador

ARGVUS no fuerza el renderizado por software en todas las máquinas virtuales. Pregunta a Mesa cuál es el renderizador real con `eglinfo`:

- Con aceleración 3D habilitada en la máquina virtual, por ejemplo `virtio-vga-gl` en QEMU/KVM o aceleración 3D en VMware o VirtualBox, la sesión usa el renderizador de hardware.
- Sin aceleración 3D, la sesión usa renderizado por software. Exporta `LIBGL_ALWAYS_SOFTWARE=1` y `ARGVUS_LOW_POWER=1`, que reducen el trabajo que realiza el escritorio.

Cada sesión en una máquina virtual también exporta estas variables:

| Variable | Valor |
| --- | --- |
| `ARGVUS_VIRTUALIZATION` | El hipervisor, como `kvm` u `oracle`. `none` en hardware físico. |
| `ARGVUS_VM_RENDERER` | `hardware` o `software`. |
| `AQ_NO_MODIFIERS` | `1`. Las GPU virtuales anuncian modificadores de búfer que luego el scanout rechaza. |

Los efectos visuales siguen habilitados en las máquinas virtuales.

La grabación de pantalla con `gpu-screen-recorder` no funciona con renderizado por software (llvmpipe). En ese caso, ARGVUS muestra un mensaje claro. La grabación funciona cuando la máquina virtual tiene la aceleración 3D habilitada.

## Anulación

Defina `ARGVUS_VM_RENDERING` en el entorno del sistema, por ejemplo en `/etc/environment`:

```sh
ARGVUS_VM_RENDERING=software
```

Los valores son `auto` (predeterminado), `software` y `hardware`. Como la pantalla de inicio de sesión también lee el entorno del sistema, reinicie la máquina después del cambio.

Definir `LIBGL_ALWAYS_SOFTWARE` en `user.lua` ya no es la alternativa recomendada. Solo afecta a los programas abiertos después, no al compositor. Use `ARGVUS_VM_RENDERING` en su lugar.

## Configuraciones probadas

QEMU/KVM se probó con y sin aceleración 3D. VirtualBox, VMware y Hyper-V no se probaron con esta versión, por lo que su comportamiento no está verificado.

## Integración de invitado

Estos paquetes de invitado son opcionales:

- `virtualbox-guest-utils` para VirtualBox. Cuando está instalado, la sesión inicia automáticamente el cliente de invitado de VirtualBox.
- `qemu-guest-agent` para QEMU/KVM.
- `open-vm-tools` para VMware.
- `hyperv` para Hyper-V.

ARGVUS no garantiza el compartir el portapapeles en ninguna máquina virtual.

## Diagnóstico

```sh
systemd-detect-virt --vm
argvus virtualization environment
eglinfo -B
```

`systemd-detect-virt --vm` muestra el hipervisor o `none`. `argvus virtualization environment` muestra las variables de la sesión. `eglinfo -B` muestra el renderizador en uso: un nombre de GPU indica renderizado por hardware, mientras que `llvmpipe` indica renderizado por software.

Si una máquina virtual sigue sin renderizar, consulte [depuración de gráficos](/docs/user-guide/troubleshooting/graphics-and-virtual-machines/).
