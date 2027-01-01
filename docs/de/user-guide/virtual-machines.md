---
title: Virtuelle Maschinen
description: Führen Sie ARGVUS mit virtueller Grafikhardware aus.
---

ARGVUS erkennt eine virtuelle Maschine mit `systemd-detect-virt --vm`. Kann dieses Werkzeug keine Antwort geben, liest ARGVUS stattdessen die Firmware-Angaben (DMI-Daten). Die Erkennung hängt nicht vom Grafiktreiber ab.

Der Anmeldebildschirm und die Sitzung fragen beide `argvus virtualization environment` ab, sodass beide auf dieselbe Weise zeichnen.

## Renderer

ARGVUS erzwingt nicht in jeder virtuellen Maschine Software-Rendering. Es fragt Mesa mit `eglinfo` nach dem tatsächlichen Renderer:

- Ist die 3D-Beschleunigung in der virtuellen Maschine aktiviert, zum Beispiel `virtio-vga-gl` unter QEMU/KVM oder die 3D-Beschleunigung in VMware oder VirtualBox, verwendet die Sitzung den Hardware-Renderer.
- Ohne 3D-Beschleunigung verwendet die Sitzung Software-Rendering. Sie exportiert `LIBGL_ALWAYS_SOFTWARE=1` und `ARGVUS_LOW_POWER=1`, die die Arbeit des Desktops verringern.

Jede Sitzung in einer virtuellen Maschine exportiert außerdem diese Variablen:

| Variable | Wert |
| --- | --- |
| `ARGVUS_VIRTUALIZATION` | Der Hypervisor, etwa `kvm` oder `oracle`. `none` auf physischer Hardware. |
| `ARGVUS_VM_RENDERER` | `hardware` oder `software`. |
| `AQ_NO_MODIFIERS` | `1`. Virtuelle GPUs melden Puffer-Modifikatoren, die die Ausgabe danach ablehnt. |

Visuelle Effekte bleiben in virtuellen Maschinen aktiviert.

Bildschirmaufnahme mit `gpu-screen-recorder` funktioniert mit Software-Rendering (llvmpipe) nicht. ARGVUS zeigt in diesem Fall eine klare Meldung. Die Aufnahme funktioniert, wenn in der virtuellen Maschine die 3D-Beschleunigung aktiviert ist.

## Überschreiben

Setzen Sie `ARGVUS_VM_RENDERING` in der Systemumgebung, zum Beispiel in `/etc/environment`:

```sh
ARGVUS_VM_RENDERING=software
```

Die Werte sind `auto` (Standard), `software` und `hardware`. Da auch der Anmeldebildschirm die Systemumgebung liest, starten Sie den Rechner nach der Änderung neu.

Das Setzen von `LIBGL_ALWAYS_SOFTWARE` in `user.lua` ist nicht mehr die empfohlene Ausweichlösung. Es wirkt nur auf Programme, die später gestartet werden, nicht auf den Compositor. Verwenden Sie stattdessen `ARGVUS_VM_RENDERING`.

## Getestete Konfigurationen

QEMU/KVM wurde mit und ohne 3D-Beschleunigung getestet. VirtualBox, VMware und Hyper-V wurden mit dieser Version nicht getestet; ihr Verhalten ist daher nicht verifiziert.

## Gastintegration

Diese Gast-Pakete sind optional:

- `virtualbox-guest-utils` für VirtualBox. Ist es installiert, startet die Sitzung den VirtualBox-Gastclient automatisch.
- `qemu-guest-agent` für QEMU/KVM.
- `open-vm-tools` für VMware.
- `hyperv` für Hyper-V.

ARGVUS garantiert in keiner virtuellen Maschine die gemeinsame Nutzung der Zwischenablage.

## Diagnose

```sh
systemd-detect-virt --vm
argvus virtualization environment
eglinfo -B
```

`systemd-detect-virt --vm` zeigt den Hypervisor oder `none`. `argvus virtualization environment` zeigt die Variablen der Sitzung. `eglinfo -B` zeigt den verwendeten Renderer: ein GPU-Name bedeutet Hardware-Rendering, `llvmpipe` bedeutet Software-Rendering.

Rendert eine virtuelle Maschine weiterhin nicht, siehe [Grafik-Fehlerbehebung](/docs/user-guide/troubleshooting/graphics-and-virtual-machines/).
