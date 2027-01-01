---
title: Virtual machines
description: Run ARGVUS with virtual graphics hardware.
---

ARGVUS detects a virtual machine with `systemd-detect-virt --vm`. When that tool cannot answer, it reads the firmware names (DMI data) instead. The detection does not depend on the graphics driver.

The login greeter and the session both ask `argvus virtualization environment`, so the login screen and the desktop draw in the same way.

## Renderer

ARGVUS does not force software rendering in every virtual machine. It asks Mesa for the real renderer with `eglinfo`:

- With 3D acceleration enabled in the virtual machine, for example `virtio-vga-gl` in QEMU/KVM or 3D acceleration in VMware or VirtualBox, the session uses the hardware renderer.
- Without 3D acceleration, the session uses software rendering. It exports `LIBGL_ALWAYS_SOFTWARE=1` and `ARGVUS_LOW_POWER=1`, which reduce the work done by the desktop.

Every virtual machine session also exports these variables:

| Variable | Value |
| --- | --- |
| `ARGVUS_VIRTUALIZATION` | The hypervisor, such as `kvm` or `oracle`. `none` on physical hardware. |
| `ARGVUS_VM_RENDERER` | `hardware` or `software`. |
| `AQ_NO_MODIFIERS` | `1`. Virtual GPUs advertise buffer modifiers that their scanout then refuses. |

Visual effects stay enabled in virtual machines.

Screen recording with `gpu-screen-recorder` does not work with software rendering (llvmpipe). ARGVUS shows a clear message in that case. Recording works when the virtual machine has 3D acceleration enabled.

## Override

Set `ARGVUS_VM_RENDERING` in the system environment, for example in `/etc/environment`:

```sh
ARGVUS_VM_RENDERING=software
```

The values are `auto` (the default), `software` and `hardware`. Because the login screen reads the system environment too, reboot the machine after the change.

Setting `LIBGL_ALWAYS_SOFTWARE` in `user.lua` is no longer the recommended fallback. It only affects the programs opened later, not the compositor. Use `ARGVUS_VM_RENDERING` instead.

## Tested configurations

QEMU/KVM was tested with and without 3D acceleration. VirtualBox, VMware and Hyper-V were not tested with this version, so their behavior is not verified.

## Guest integration

These guest packages are optional:

- `virtualbox-guest-utils` for VirtualBox. When it is installed, the session starts the VirtualBox guest client automatically.
- `qemu-guest-agent` for QEMU/KVM.
- `open-vm-tools` for VMware.
- `hyperv` for Hyper-V.

ARGVUS does not promise clipboard sharing in any virtual machine.

## Diagnosis

```sh
systemd-detect-virt --vm
argvus virtualization environment
eglinfo -B
```

`systemd-detect-virt --vm` prints the hypervisor, or `none`. `argvus virtualization environment` prints the variables of the session. `eglinfo -B` shows the renderer in use: a GPU name means hardware rendering, while `llvmpipe` means software rendering.

If a virtual machine still fails to render, see [graphics troubleshooting](/docs/user-guide/troubleshooting/graphics-and-virtual-machines/).
