---
title: Mesin virtual
description: Jalankan ARGVUS dengan perangkat keras grafis virtual.
---

ARGVUS mendeteksi mesin virtual dengan `systemd-detect-virt --vm`. Jika alat ini tidak memberi jawaban, ARGVUS membaca nama firmware (data DMI). Deteksi tidak bergantung pada driver grafis.

Layar login dan sesi sama-sama memanggil `argvus virtualization environment`, sehingga keduanya tampil dengan cara yang sama.

## Renderer

ARGVUS tidak memaksa rendering perangkat lunak di setiap mesin virtual. ARGVUS menanyakan renderer yang sebenarnya ke Mesa dengan `eglinfo`:

- Jika akselerasi 3D aktif di mesin virtual, misalnya `virtio-vga-gl` pada QEMU/KVM atau akselerasi 3D pada VMware atau VirtualBox, sesi menggunakan renderer perangkat keras.
- Tanpa akselerasi 3D, sesi menggunakan rendering perangkat lunak. Sesi mengekspor `LIBGL_ALWAYS_SOFTWARE=1` dan `ARGVUS_LOW_POWER=1`, yang mengurangi beban kerja desktop.

Setiap sesi di dalam mesin virtual juga mengekspor variabel berikut:

| Variabel | Nilai |
| --- | --- |
| `ARGVUS_VIRTUALIZATION` | Hypervisor, misalnya `kvm` atau `oracle`. `none` pada perangkat keras fisik. |
| `ARGVUS_VM_RENDERER` | `hardware` atau `software`. |
| `AQ_NO_MODIFIERS` | `1`. GPU virtual mengumumkan modifier buffer yang kemudian ditolak oleh scanout. |

Efek visual tetap aktif di mesin virtual.

Perekaman layar dengan `gpu-screen-recorder` tidak berfungsi dengan rendering perangkat lunak (llvmpipe). Dalam kasus ini, ARGVUS menampilkan pesan yang jelas. Perekaman berfungsi jika akselerasi 3D aktif di mesin virtual.

## Penggantian

Atur `ARGVUS_VM_RENDERING` di lingkungan sistem, misalnya di `/etc/environment`:

```sh
ARGVUS_VM_RENDERING=software
```

Nilainya adalah `auto` (default), `software`, dan `hardware`. Karena layar login juga membaca lingkungan sistem, restart mesin setelah perubahan.

Mengatur `LIBGL_ALWAYS_SOFTWARE` di `user.lua` tidak lagi menjadi fallback yang direkomendasikan. Pengaturan itu hanya memengaruhi program yang dibuka setelahnya, bukan compositor. Gunakan `ARGVUS_VM_RENDERING` sebagai gantinya.

## Konfigurasi yang diuji

QEMU/KVM telah diuji dengan dan tanpa akselerasi 3D. VirtualBox, VMware, dan Hyper-V belum diuji dengan versi ini, sehingga perilakunya belum terverifikasi.

## Integrasi guest

Paket guest berikut bersifat opsional:

- `virtualbox-guest-utils` untuk VirtualBox. Jika terpasang, sesi memulai klien guest VirtualBox secara otomatis.
- `qemu-guest-agent` untuk QEMU/KVM.
- `open-vm-tools` untuk VMware.
- `hyperv` untuk Hyper-V.

ARGVUS tidak menjamin berbagi clipboard di mesin virtual mana pun.

## Diagnosis

```sh
systemd-detect-virt --vm
argvus virtualization environment
eglinfo -B
```

`systemd-detect-virt --vm` menampilkan hypervisor atau `none`. `argvus virtualization environment` menampilkan variabel sesi. `eglinfo -B` menampilkan renderer yang digunakan: nama GPU berarti rendering perangkat keras, sedangkan `llvmpipe` berarti rendering perangkat lunak.

Jika mesin virtual masih gagal dirender, lihat [pemecahan masalah grafis](/docs/user-guide/troubleshooting/graphics-and-virtual-machines/).
