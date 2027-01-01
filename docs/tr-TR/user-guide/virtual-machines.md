---
title: Sanal makineler
description: ARGVUS'u sanal grafik donanımıyla çalıştırın.
---

ARGVUS, sanal makineyi `systemd-detect-virt --vm` ile algılar. Bu araç yanıt veremediğinde, donanım yazılımının adlarını (DMI verileri) okur. Algılama grafik sürücüsüne bağlı değildir.

Oturum açma ekranı ve oturum ikisi de `argvus virtualization environment` komutunu sorgular; bu yüzden ikisi de aynı şekilde çizim yapar.

## Oluşturucu

ARGVUS her sanal makinede yazılım oluşturmayı zorlamaz. Gerçek oluşturucuyu `eglinfo` ile Mesa'dan sorar:

- Sanal makinede 3D hızlandırma etkinse (örneğin QEMU/KVM'de `virtio-vga-gl` veya VMware ya da VirtualBox'ta 3D hızlandırma), oturum donanım oluşturucuyu kullanır.
- 3D hızlandırma yoksa oturum yazılım oluşturmayı kullanır. `LIBGL_ALWAYS_SOFTWARE=1` ve `ARGVUS_LOW_POWER=1` değişkenlerini dışa aktarır; bunlar masaüstünün yaptığı işi azaltır.

Sanal makinedeki her oturum ayrıca şu değişkenleri dışa aktarır:

| Değişken | Değer |
| --- | --- |
| `ARGVUS_VIRTUALIZATION` | Sanallaştırma platformu, örneğin `kvm` veya `oracle`. Fiziksel donanımda `none`. |
| `ARGVUS_VM_RENDERER` | `hardware` veya `software`. |
| `AQ_NO_MODIFIERS` | `1`. Sanal GPU'lar arabellek değiştiricileri bildirir, ancak çıkış bunları sonradan reddeder. |

Sanal makinelerde görsel efektler etkin kalır.

`gpu-screen-recorder` ile ekran kaydı, yazılım oluşturma (llvmpipe) ile çalışmaz. Bu durumda ARGVUS açık bir ileti gösterir. Sanal makinede 3D hızlandırma etkinse kayıt çalışır.

## Geçersiz kılma

Sistem ortamında, örneğin `/etc/environment` içinde `ARGVUS_VM_RENDERING` değişkenini ayarlayın:

```sh
ARGVUS_VM_RENDERING=software
```

Değerler `auto` (varsayılan), `software` ve `hardware` şeklindedir. Oturum açma ekranı da sistem ortamını okuduğu için değişiklikten sonra makineyi yeniden başlatın.

`user.lua` içinde `LIBGL_ALWAYS_SOFTWARE` ayarlamak artık önerilen geri dönüş yöntemi değildir. Yalnızca daha sonra açılan programları etkiler, derleyiciyi etkilemez. Bunun yerine `ARGVUS_VM_RENDERING` kullanın.

## Test edilen yapılandırmalar

QEMU/KVM, 3D hızlandırmalı ve 3D hızlandırmasız olarak test edildi. VirtualBox, VMware ve Hyper-V bu sürümle test edilmedi; bu nedenle davranışları doğrulanmış değildir.

## Konuk tümleştirmesi

Bu konuk paketleri isteğe bağlıdır:

- VirtualBox için `virtualbox-guest-utils`. Yüklüyse oturum VirtualBox konuk istemcisini otomatik olarak başlatır.
- QEMU/KVM için `qemu-guest-agent`.
- VMware için `open-vm-tools`.
- Hyper-V için `hyperv`.

ARGVUS hiçbir sanal makinede pano paylaşımını garanti etmez.

## Tanılama

```sh
systemd-detect-virt --vm
argvus virtualization environment
eglinfo -B
```

`systemd-detect-virt --vm` sanallaştırma platformunu veya `none` değerini gösterir. `argvus virtualization environment` oturum değişkenlerini gösterir. `eglinfo -B` kullanılan oluşturucuyu gösterir: bir GPU adı donanım oluşturmayı, `llvmpipe` ise yazılım oluşturmayı belirtir.

Sanal makine hâlâ oluşturamıyorsa [grafik sorunlarını giderme](/docs/user-guide/troubleshooting/graphics-and-virtual-machines/) bölümüne bakın.
