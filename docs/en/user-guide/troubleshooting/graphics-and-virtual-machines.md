---
title: Graphics and virtual machines
description: Diagnose rendering failures in Hyprland sessions.
---

Start with the diagnosis commands, in a terminal of the session that fails:

```sh
systemd-detect-virt --vm
argvus virtualization environment
eglinfo -B
```

- `systemd-detect-virt --vm` prints the hypervisor, or `none` on physical hardware.
- `argvus virtualization environment` prints the variables the session exports: `ARGVUS_VIRTUALIZATION`, `ARGVUS_VM_RENDERER` and `AQ_NO_MODIFIERS`. With software rendering it also prints `LIBGL_ALWAYS_SOFTWARE` and `ARGVUS_LOW_POWER`.
- `eglinfo -B` prints the renderer. A GPU name means hardware rendering. `llvmpipe` means software rendering.

## Software rendering in a virtual machine

`ARGVUS_VM_RENDERER=software` means that the virtual machine has no usable 3D acceleration. Enable 3D acceleration in the settings of the hypervisor and restart the virtual machine. Then run `eglinfo -B` again.

## Screen recording

`gpu-screen-recorder` does not work with software rendering (llvmpipe). ARGVUS shows a message when recording is requested in that case. Enable 3D acceleration in the virtual machine to record the screen.

## Forcing a renderer

To choose the renderer yourself, set `ARGVUS_VM_RENDERING` in `/etc/environment` to `software` or `hardware`, then reboot. Use `auto`, the default, to return to detection. Do not set `LIBGL_ALWAYS_SOFTWARE` in `user.lua` as a fix: it only affects the programs opened later, not the compositor. See [Virtual machines](/docs/user-guide/virtual-machines/).

Do not force software rendering on physical hardware without confirming that the graphics stack requires it.
