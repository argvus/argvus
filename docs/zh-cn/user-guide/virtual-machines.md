---
title: 虚拟机
description: 使用虚拟图形硬件运行 ARGVUS。
---

ARGVUS 使用 `systemd-detect-virt --vm` 检测虚拟机。如果该工具无法给出答案，则读取固件名称（DMI 数据）。检测不依赖图形驱动。

登录界面和会话都会调用 `argvus virtualization environment`，因此两者的绘制方式一致。

## 渲染器

ARGVUS 不会在每个虚拟机中强制使用软件渲染。它通过 `eglinfo` 向 Mesa 询问实际的渲染器：

- 如果虚拟机中启用了 3D 加速，例如 QEMU/KVM 的 `virtio-vga-gl`，或 VMware、VirtualBox 的 3D 加速，会话使用硬件渲染器。
- 没有 3D 加速时，会话使用软件渲染。它会导出 `LIBGL_ALWAYS_SOFTWARE=1` 和 `ARGVUS_LOW_POWER=1`，以减少桌面的工作量。

每个虚拟机中的会话还会导出以下变量：

| 变量 | 值 |
| --- | --- |
| `ARGVUS_VIRTUALIZATION` | 虚拟化平台，例如 `kvm` 或 `oracle`。在物理硬件上为 `none`。 |
| `ARGVUS_VM_RENDERER` | `hardware` 或 `software`。 |
| `AQ_NO_MODIFIERS` | `1`。虚拟 GPU 会声明缓冲区修饰符，但随后的扫描输出会拒绝它们。 |

虚拟机中的视觉效果保持启用。

使用 `gpu-screen-recorder` 录制屏幕在软件渲染（llvmpipe）下无法工作。此时 ARGVUS 会显示明确的提示。在虚拟机中启用 3D 加速后即可录制。

## 覆盖设置

在系统环境中设置 `ARGVUS_VM_RENDERING`，例如 `/etc/environment`：

```sh
ARGVUS_VM_RENDERING=software
```

可选值为 `auto`（默认）、`software` 和 `hardware`。由于登录界面也会读取系统环境，修改后请重新启动机器。

在 `user.lua` 中设置 `LIBGL_ALWAYS_SOFTWARE` 已不再是推荐的回退方案。它只影响之后启动的程序，不影响合成器。请改用 `ARGVUS_VM_RENDERING`。

## 已测试的配置

QEMU/KVM 已在启用和未启用 3D 加速的情况下测试。VirtualBox、VMware 和 Hyper-V 未在此版本中测试，因此其行为尚未验证。

## 客户机集成

以下客户机软件包是可选的：

- `virtualbox-guest-utils`，用于 VirtualBox。安装后，会话会自动启动 VirtualBox 客户机客户端。
- `qemu-guest-agent`，用于 QEMU/KVM。
- `open-vm-tools`，用于 VMware。
- `hyperv`，用于 Hyper-V。

ARGVUS 不保证在任何虚拟机中共享剪贴板。

## 诊断

```sh
systemd-detect-virt --vm
argvus virtualization environment
eglinfo -B
```

`systemd-detect-virt --vm` 输出虚拟化平台或 `none`。`argvus virtualization environment` 输出会话变量。`eglinfo -B` 显示正在使用的渲染器：显示 GPU 名称表示硬件渲染，显示 `llvmpipe` 表示软件渲染。

如果虚拟机仍然无法渲染，请参阅[图形故障排除](/docs/user-guide/troubleshooting/graphics-and-virtual-machines/)。
