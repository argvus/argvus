---
title: Graphiques et machines virtuelles
description: Diagnostiquer les échecs de rendu dans les sessions Hyprland.
---

Commencez par les commandes de diagnostic, dans un terminal de la session en échec :

```sh
systemd-detect-virt --vm
argvus virtualization environment
eglinfo -B
```

- `systemd-detect-virt --vm` affiche l'hyperviseur, ou `none` sur du matériel physique.
- `argvus virtualization environment` affiche les variables exportées par la session : `ARGVUS_VIRTUALIZATION`, `ARGVUS_VM_RENDERER` et `AQ_NO_MODIFIERS`. Avec le rendu logiciel, il affiche aussi `LIBGL_ALWAYS_SOFTWARE` et `ARGVUS_LOW_POWER`.
- `eglinfo -B` affiche le moteur de rendu. Un nom de GPU indique un rendu matériel. `llvmpipe` indique un rendu logiciel.

## Rendu logiciel dans une machine virtuelle

`ARGVUS_VM_RENDERER=software` signifie que la machine virtuelle n'a pas d'accélération 3D utilisable. Activez l'accélération 3D dans les réglages de l'hyperviseur, puis redémarrez la machine virtuelle. Exécutez ensuite de nouveau `eglinfo -B`.

## Enregistrement d'écran

`gpu-screen-recorder` ne fonctionne pas avec le rendu logiciel (llvmpipe). ARGVUS affiche alors un message. Activez l'accélération 3D dans la machine virtuelle pour enregistrer l'écran.

## Forcer un moteur de rendu

Pour choisir vous-même le moteur de rendu, définissez `ARGVUS_VM_RENDERING` dans `/etc/environment` à `software` ou `hardware`, puis redémarrez. Utilisez `auto`, la valeur par défaut, pour revenir à la détection. Ne définissez pas `LIBGL_ALWAYS_SOFTWARE` dans `user.lua` comme correctif : cela n'affecte que les programmes lancés ensuite, pas le compositeur. Voir [Machines virtuelles](/docs/user-guide/virtual-machines/).

Ne forcez pas le rendu logiciel sur du matériel physique sans confirmer que la pile graphique l'exige.
