---
title: Grafikler ve sanal makineler
description: Hyprland oturumlarındaki işleme hatalarını teşhis edin.
---

Hatalı oturumun terminalinde önce şu tanılama komutlarını çalıştırın:

```sh
systemd-detect-virt --vm
argvus virtualization environment
eglinfo -B
```

- `systemd-detect-virt --vm` sanallaştırma platformunu, fiziksel donanımda ise `none` değerini gösterir.
- `argvus virtualization environment` oturumun dışa aktardığı değişkenleri gösterir: `ARGVUS_VIRTUALIZATION`, `ARGVUS_VM_RENDERER` ve `AQ_NO_MODIFIERS`. Yazılım oluşturma kullanılırken `LIBGL_ALWAYS_SOFTWARE` ve `ARGVUS_LOW_POWER` da gösterilir.
- `eglinfo -B` oluşturucuyu gösterir. Bir GPU adı donanım oluşturmayı, `llvmpipe` yazılım oluşturmayı belirtir.

## Sanal makinede yazılım oluşturma

`ARGVUS_VM_RENDERER=software`, sanal makinede kullanılabilir bir 3D hızlandırma olmadığı anlamına gelir. Sanallaştırma platformunun ayarlarında 3D hızlandırmayı etkinleştirin ve sanal makineyi yeniden başlatın. Ardından `eglinfo -B` komutunu tekrar çalıştırın.

## Ekran kaydı

`gpu-screen-recorder`, yazılım oluşturma (llvmpipe) ile çalışmaz. Bu durumda ARGVUS bir ileti gösterir. Ekranı kaydetmek için sanal makinede 3D hızlandırmayı etkinleştirin.

## Oluşturucuyu zorlamak

Oluşturucuyu kendiniz seçmek için `/etc/environment` içinde `ARGVUS_VM_RENDERING` değerini `software` veya `hardware` olarak ayarlayın ve yeniden başlatın. Varsayılan `auto` değerine dönmek algılamayı yeniden etkinleştirir. Düzeltme olarak `user.lua` içinde `LIBGL_ALWAYS_SOFTWARE` ayarlamayın: bu yalnızca daha sonra açılan programları etkiler, derleyiciyi etkilemez. Ayrıntılar için [Sanal makineler](/docs/user-guide/virtual-machines/) bölümüne bakın.

Grafik yığınının gerektirdiğini doğrulamadan fiziksel donanımda yazılım oluşturmayı zorlamayın.
