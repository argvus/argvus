---
title: Machines virtuelles
description: Exécutez ARGVUS avec du matériel graphique virtuel.
---

ARGVUS détecte une machine virtuelle avec `systemd-detect-virt --vm`. Lorsque cet outil ne peut pas répondre, il lit les noms du micrologiciel (données DMI). La détection ne dépend pas du pilote graphique.

L'écran de connexion et la session interrogent tous deux `argvus virtualization environment`, si bien qu'ils dessinent de la même manière.

## Moteur de rendu

ARGVUS n'impose pas le rendu logiciel dans chaque machine virtuelle. Il demande à Mesa le moteur de rendu réel avec `eglinfo` :

- Lorsque l'accélération 3D est activée dans la machine virtuelle, par exemple `virtio-vga-gl` avec QEMU/KVM ou l'accélération 3D dans VMware ou VirtualBox, la session utilise le moteur matériel.
- Sans accélération 3D, la session utilise le rendu logiciel. Elle exporte `LIBGL_ALWAYS_SOFTWARE=1` et `ARGVUS_LOW_POWER=1`, qui réduisent le travail effectué par le bureau.

Chaque session dans une machine virtuelle exporte aussi ces variables :

| Variable | Valeur |
| --- | --- |
| `ARGVUS_VIRTUALIZATION` | L'hyperviseur, comme `kvm` ou `oracle`. `none` sur du matériel physique. |
| `ARGVUS_VM_RENDERER` | `hardware` ou `software`. |
| `AQ_NO_MODIFIERS` | `1`. Les GPU virtuels annoncent des modificateurs de tampon que la sortie vidéo refuse ensuite. |

Les effets visuels restent activés dans les machines virtuelles.

L'enregistrement d'écran avec `gpu-screen-recorder` ne fonctionne pas avec le rendu logiciel (llvmpipe). ARGVUS affiche alors un message clair. L'enregistrement fonctionne lorsque l'accélération 3D est activée dans la machine virtuelle.

## Substitution

Définissez `ARGVUS_VM_RENDERING` dans l'environnement du système, par exemple dans `/etc/environment` :

```sh
ARGVUS_VM_RENDERING=software
```

Les valeurs sont `auto` (par défaut), `software` et `hardware`. Comme l'écran de connexion lit aussi l'environnement du système, redémarrez la machine après la modification.

Définir `LIBGL_ALWAYS_SOFTWARE` dans `user.lua` n'est plus la solution de repli recommandée. Cela n'affecte que les programmes lancés ensuite, pas le compositeur. Utilisez plutôt `ARGVUS_VM_RENDERING`.

## Configurations testées

QEMU/KVM a été testé avec et sans accélération 3D. VirtualBox, VMware et Hyper-V n'ont pas été testés avec cette version ; leur comportement n'est donc pas vérifié.

## Intégration invité

Ces paquets invités sont facultatifs :

- `virtualbox-guest-utils` pour VirtualBox. Lorsqu'il est installé, la session démarre automatiquement le client invité de VirtualBox.
- `qemu-guest-agent` pour QEMU/KVM.
- `open-vm-tools` pour VMware.
- `hyperv` pour Hyper-V.

ARGVUS ne garantit le partage du presse-papiers dans aucune machine virtuelle.

## Diagnostic

```sh
systemd-detect-virt --vm
argvus virtualization environment
eglinfo -B
```

`systemd-detect-virt --vm` affiche l'hyperviseur ou `none`. `argvus virtualization environment` affiche les variables de la session. `eglinfo -B` affiche le moteur de rendu utilisé : un nom de GPU indique un rendu matériel, alors que `llvmpipe` indique un rendu logiciel.

Si une machine virtuelle n'affiche toujours rien, consultez le [dépannage graphique](/docs/user-guide/troubleshooting/graphics-and-virtual-machines/).
