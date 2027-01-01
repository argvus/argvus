---
title: Grafica e macchine virtuali
description: Diagnosticare i guasti di rendering nelle sessioni di Hyprland.
---

Inizia dai comandi di diagnosi, in un terminale della sessione che non funziona:

```sh
systemd-detect-virt --vm
argvus virtualization environment
eglinfo -B
```

- `systemd-detect-virt --vm` mostra l'hypervisor, oppure `none` su hardware fisico.
- `argvus virtualization environment` mostra le variabili che la sessione esporta: `ARGVUS_VIRTUALIZATION`, `ARGVUS_VM_RENDERER` e `AQ_NO_MODIFIERS`. Con il rendering software mostra anche `LIBGL_ALWAYS_SOFTWARE` e `ARGVUS_LOW_POWER`.
- `eglinfo -B` mostra il renderer. Il nome di una GPU indica il rendering hardware. `llvmpipe` indica il rendering software.

## Rendering software in una macchina virtuale

`ARGVUS_VM_RENDERER=software` significa che la macchina virtuale non ha un'accelerazione 3D utilizzabile. Abilita l'accelerazione 3D nelle impostazioni dell'hypervisor e riavvia la macchina virtuale. Poi esegui di nuovo `eglinfo -B`.

## Registrazione dello schermo

`gpu-screen-recorder` non funziona con il rendering software (llvmpipe). In quel caso ARGVUS mostra un messaggio. Abilita l'accelerazione 3D nella macchina virtuale per registrare lo schermo.

## Forzare un renderer

Per scegliere il renderer da solo, imposta `ARGVUS_VM_RENDERING` in `/etc/environment` a `software` o `hardware` e riavvia. Usa `auto`, il predefinito, per tornare al rilevamento. Non impostare `LIBGL_ALWAYS_SOFTWARE` in `user.lua` come correzione: influisce solo sui programmi aperti in seguito, non sul compositor. Vedi [Macchine virtuali](/docs/user-guide/virtual-machines/).

Non forzare il rendering software su hardware fisico senza confermare che lo stack grafico lo richieda.
