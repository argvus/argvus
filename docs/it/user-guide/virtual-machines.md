---
title: Macchine virtuali
description: Esegui ARGVUS con hardware grafico virtuale.
---

ARGVUS rileva una macchina virtuale con `systemd-detect-virt --vm`. Quando questo strumento non riesce a rispondere, legge i nomi del firmware (dati DMI). Il rilevamento non dipende dal driver grafico.

La schermata di accesso e la sessione interrogano entrambe `argvus virtualization environment`, quindi disegnano allo stesso modo.

## Renderer

ARGVUS non forza il rendering software in ogni macchina virtuale. Chiede a Mesa quale sia il renderer reale, usando `eglinfo`:

- Con l'accelerazione 3D abilitata nella macchina virtuale, per esempio `virtio-vga-gl` in QEMU/KVM o l'accelerazione 3D in VMware o VirtualBox, la sessione usa il renderer hardware.
- Senza accelerazione 3D, la sessione usa il rendering software. Esporta `LIBGL_ALWAYS_SOFTWARE=1` e `ARGVUS_LOW_POWER=1`, che riducono il lavoro svolto dal desktop.

Ogni sessione in una macchina virtuale esporta inoltre queste variabili:

| Variabile | Valore |
| --- | --- |
| `ARGVUS_VIRTUALIZATION` | L'hypervisor, come `kvm` o `oracle`. `none` su hardware fisico. |
| `ARGVUS_VM_RENDERER` | `hardware` o `software`. |
| `AQ_NO_MODIFIERS` | `1`. Le GPU virtuali annunciano modificatori di buffer che lo scanout poi rifiuta. |

Gli effetti visivi restano abilitati nelle macchine virtuali.

La registrazione dello schermo con `gpu-screen-recorder` non funziona con il rendering software (llvmpipe). In quel caso ARGVUS mostra un messaggio chiaro. La registrazione funziona quando nella macchina virtuale è abilitata l'accelerazione 3D.

## Sovrascrittura

Imposta `ARGVUS_VM_RENDERING` nell'ambiente di sistema, per esempio in `/etc/environment`:

```sh
ARGVUS_VM_RENDERING=software
```

I valori sono `auto` (predefinito), `software` e `hardware`. Poiché anche la schermata di accesso legge l'ambiente di sistema, riavvia la macchina dopo la modifica.

Impostare `LIBGL_ALWAYS_SOFTWARE` in `user.lua` non è più l'alternativa consigliata. Influisce solo sui programmi aperti in seguito, non sul compositor. Usa invece `ARGVUS_VM_RENDERING`.

## Configurazioni testate

QEMU/KVM è stato testato con e senza accelerazione 3D. VirtualBox, VMware e Hyper-V non sono stati testati con questa versione, quindi il loro comportamento non è verificato.

## Integrazione guest

Questi pacchetti guest sono facoltativi:

- `virtualbox-guest-utils` per VirtualBox. Quando è installato, la sessione avvia automaticamente il client guest di VirtualBox.
- `qemu-guest-agent` per QEMU/KVM.
- `open-vm-tools` per VMware.
- `hyperv` per Hyper-V.

ARGVUS non garantisce la condivisione degli appunti in nessuna macchina virtuale.

## Diagnosi

```sh
systemd-detect-virt --vm
argvus virtualization environment
eglinfo -B
```

`systemd-detect-virt --vm` mostra l'hypervisor o `none`. `argvus virtualization environment` mostra le variabili della sessione. `eglinfo -B` mostra il renderer in uso: il nome di una GPU indica il rendering hardware, mentre `llvmpipe` indica il rendering software.

Se una macchina virtuale continua a non eseguire il rendering, consulta il [troubleshooting della grafica](/docs/user-guide/troubleshooting/graphics-and-virtual-machines/).
