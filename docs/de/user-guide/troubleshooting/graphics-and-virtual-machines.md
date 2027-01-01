---
title: Grafiken und virtuelle Maschinen
description: Diagnose von Rendering-Fehlern in Hyprland-Sitzungen.
---

Beginnen Sie mit den Diagnosebefehlen in einem Terminal der fehlerhaften Sitzung:

```sh
systemd-detect-virt --vm
argvus virtualization environment
eglinfo -B
```

- `systemd-detect-virt --vm` zeigt den Hypervisor oder `none` auf physischer Hardware.
- `argvus virtualization environment` zeigt die Variablen, die die Sitzung exportiert: `ARGVUS_VIRTUALIZATION`, `ARGVUS_VM_RENDERER` und `AQ_NO_MODIFIERS`. Mit Software-Rendering zeigt es außerdem `LIBGL_ALWAYS_SOFTWARE` und `ARGVUS_LOW_POWER`.
- `eglinfo -B` zeigt den Renderer. Ein GPU-Name bedeutet Hardware-Rendering. `llvmpipe` bedeutet Software-Rendering.

## Software-Rendering in einer virtuellen Maschine

`ARGVUS_VM_RENDERER=software` bedeutet, dass die virtuelle Maschine keine nutzbare 3D-Beschleunigung hat. Aktivieren Sie die 3D-Beschleunigung in den Einstellungen des Hypervisors und starten Sie die virtuelle Maschine neu. Führen Sie danach `eglinfo -B` erneut aus.

## Bildschirmaufnahme

`gpu-screen-recorder` funktioniert mit Software-Rendering (llvmpipe) nicht. ARGVUS zeigt dann eine Meldung an. Aktivieren Sie die 3D-Beschleunigung in der virtuellen Maschine, um den Bildschirm aufzunehmen.

## Renderer erzwingen

Um den Renderer selbst zu wählen, setzen Sie `ARGVUS_VM_RENDERING` in `/etc/environment` auf `software` oder `hardware` und starten Sie neu. Mit `auto`, dem Standard, kehren Sie zur Erkennung zurück. Setzen Sie `LIBGL_ALWAYS_SOFTWARE` nicht in `user.lua` als Lösung: Es wirkt nur auf Programme, die später gestartet werden, nicht auf den Compositor. Siehe [Virtuelle Maschinen](/docs/user-guide/virtual-machines/).

Erzwingen Sie Software-Rendering auf physischer Hardware nicht, ohne zu bestätigen, dass der Grafik-Stack es erfordert.
