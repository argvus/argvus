---
title: 图形和虚拟机
description: 诊断 Hyprland 会话中的渲染失败。
---

请先在出现故障的会话终端中运行以下诊断命令：

```sh
systemd-detect-virt --vm
argvus virtualization environment
eglinfo -B
```

- `systemd-detect-virt --vm` 输出虚拟化平台，在物理硬件上输出 `none`。
- `argvus virtualization environment` 输出会话导出的变量：`ARGVUS_VIRTUALIZATION`、`ARGVUS_VM_RENDERER` 和 `AQ_NO_MODIFIERS`。使用软件渲染时，还会输出 `LIBGL_ALWAYS_SOFTWARE` 和 `ARGVUS_LOW_POWER`。
- `eglinfo -B` 输出渲染器。显示 GPU 名称表示硬件渲染，`llvmpipe` 表示软件渲染。

## 虚拟机中的软件渲染

`ARGVUS_VM_RENDERER=software` 表示虚拟机没有可用的 3D 加速。请在虚拟化平台的设置中启用 3D 加速，然后重启虚拟机。之后再次运行 `eglinfo -B`。

## 屏幕录制

`gpu-screen-recorder` 在软件渲染（llvmpipe）下无法工作。此时 ARGVUS 会显示提示。要录制屏幕，请在虚拟机中启用 3D 加速。

## 强制选择渲染器

如需自行选择渲染器，请在 `/etc/environment` 中将 `ARGVUS_VM_RENDERING` 设为 `software` 或 `hardware`，然后重新启动。使用默认值 `auto` 可恢复自动检测。不要在 `user.lua` 中设置 `LIBGL_ALWAYS_SOFTWARE` 作为修复：它只影响之后启动的程序，不影响合成器。请参阅[虚拟机](/docs/user-guide/virtual-machines/)。

未确认图形栈确实需要时，不要在物理硬件上强制使用软件渲染。
