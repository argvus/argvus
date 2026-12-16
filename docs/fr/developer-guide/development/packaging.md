---
title: Emballage
description: Construire et inspecter les paquets ARGVUS Arch.
---
Chaque composant possède son emballage Arch dans son dépôt. Inspectez `packaging/archlinux/`, les fonctions du paquet et la liste des fichiers installés avant de documenter un contenu. Les valeurs par défaut du paquet sous `/usr/share/argvus` et la configuration de l'administrateur sous `/etc/argvus` ne sont pas interchangeables.

Pour la vérification à l'exécution, comparez le contenu du paquet avec `pacman -Ql <package>` et inspectez séparément les surcharges actives des utilisateurs.

Les constructions locales conservent les objets Cargo dans `build/cargo-target`, en dehors de l'arborescence source du paquet, afin qu'un `make build` répété ne recompile que ce qui a changé. Avant de construire, `make build` compare une empreinte des entrées du paquet (le contenu des fichiers source, la configuration de makepkg, la chaîne d'outils Rust et l'environnement `CARGO_*`/`RUST*`) avec celle enregistrée dans `build/artifacts/argvus-<version>.inputs` par la dernière construction. Si rien n'a changé et que le paquet est toujours dans `build/dist`, makepkg ne s'exécute pas du tout : le paquet est conservé et la commande se termine aussitôt. `make build FORCE=1`, `MAKEPKG_FLAGS` ou des arguments makepkg supplémentaires reconstruisent toujours. `make clean` supprime le répertoire `build/`, et la construction suivante commence à froid.

Ne déduisez pas le contenu à l'exécution uniquement à partir du nom du dépôt. Un paquet peut contenir des binaires, des services utilisateur, des valeurs par défaut `/usr/share/argvus`, la configuration administrateur `/etc/argvus` ou des ressources. Confirmez le contenu réel avec `PKGBUILD` et `pacman -Ql` du dépôt après installation.
