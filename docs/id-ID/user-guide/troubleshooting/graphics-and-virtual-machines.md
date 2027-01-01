---
title: Grafik dan mesin virtual
description: Mendiagnosis kegagalan rendering dalam sesi Hyprland.
---

Mulailah dengan perintah diagnosis berikut, di terminal dari sesi yang gagal:

```sh
systemd-detect-virt --vm
argvus virtualization environment
eglinfo -B
```

- `systemd-detect-virt --vm` menampilkan hypervisor, atau `none` pada perangkat keras fisik.
- `argvus virtualization environment` menampilkan variabel yang diekspor sesi: `ARGVUS_VIRTUALIZATION`, `ARGVUS_VM_RENDERER`, dan `AQ_NO_MODIFIERS`. Dengan rendering perangkat lunak, perintah ini juga menampilkan `LIBGL_ALWAYS_SOFTWARE` dan `ARGVUS_LOW_POWER`.
- `eglinfo -B` menampilkan renderer. Nama GPU berarti rendering perangkat keras. `llvmpipe` berarti rendering perangkat lunak.

## Rendering perangkat lunak di mesin virtual

`ARGVUS_VM_RENDERER=software` berarti mesin virtual tidak memiliki akselerasi 3D yang dapat digunakan. Aktifkan akselerasi 3D di pengaturan hypervisor, lalu restart mesin virtual. Setelah itu, jalankan kembali `eglinfo -B`.

## Perekaman layar

`gpu-screen-recorder` tidak berfungsi dengan rendering perangkat lunak (llvmpipe). ARGVUS menampilkan pesan dalam kasus ini. Aktifkan akselerasi 3D di mesin virtual untuk merekam layar.

## Memaksa renderer

Untuk memilih renderer sendiri, atur `ARGVUS_VM_RENDERING` di `/etc/environment` menjadi `software` atau `hardware`, lalu reboot. Gunakan `auto`, nilai default, untuk kembali ke deteksi otomatis. Jangan mengatur `LIBGL_ALWAYS_SOFTWARE` di `user.lua` sebagai perbaikan: pengaturan itu hanya memengaruhi program yang dibuka setelahnya, bukan compositor. Lihat [Mesin virtual](/docs/user-guide/virtual-machines/).

Jangan memaksakan rendering perangkat lunak pada perangkat keras fisik tanpa memastikan bahwa tumpukan grafis memerlukannya.
