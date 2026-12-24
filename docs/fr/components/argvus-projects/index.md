---
title: Projets
description: Le sélecteur de projet et la configuration des projets, via les projets argvus.
---
`argvus projects` répertorie et ouvre vos projets. C'est une commande en cours du package `argvus`, et `SUPER + O` ouvre le sélecteur.

## Commandes

```text
argvus projects [--gui|--tui]      choisit un projet (SUPER + O), dans l'interface choisie
argvus projects open SELECTOR      open a project by position, full path or unique name
argvus projects add [--root] DIR   add a project, or a root holding projects
argvus projects remove DIR         remove a project or root
argvus projects list               print configured roots and paths
argvus projects pick [PROMPT]      print the path picked from the list, for other tools
```
## Interface

`argvus projects` ouvre la liste dans l'interface choisie sous Control Center → Apparence → Style d'application → Interfaces des applications → **ARGVUS Projects** (TUI par défaut). `--gui` et `--tui` en choisissent une pour un seul lancement. `argvus projects pick` suit la même préférence.

Le TUI s'ouvre dans une fenêtre flottante de 1060×700. Taper filtre ; ↑ et ↓ sélectionnent ; Tab et Shift+Tab passent de la liste aux boutons ; ← et → se déplacent entre les boutons ; Entrée lance le bouton actif ; Échap ferme. Le clic et la molette de la souris fonctionnent aussi. Le panneau de détails affiche le chemin, la branche Git et le raccourci. Les boutons sont **Ouvrir** et **Copier le chemin**.

## Qu'est-ce qu'un projet

Un projet est un répertoire répertorié dans la configuration (`/projects/paths`), ou un sous-répertoire d'une racine répertoriée dans `/projects/roots`. Au maximum neuf projets sont listés : les numéros des raccourcis `SUPER + CTRL + N`. Ouvrir un projet concentre le workspace Hyprland correspondant. La première fois qu'un projet s'ouvre, ARGVUS démarre un terminal et l'éditeur défini dans `/projects/editor` à l'intérieur.

La configuration est lue et écrite via `argvus config`, donc le Centre de Contrôle et le shell voient la même liste.

## Workspaces de projet et la barre des tâches

Open project workspaces appear in the workspace row. The active project shows its friendly label, path and shortcut in the tooltip. Inactive project workspaces stay hidden; the suitcase icon continues to list open projects across monitors.

Survolez le dossier Projets, à côté des Agents IA dans les utilitaires, pour voir les projets ouverts sur tous les moniteurs. Cliquez sur un projet pour activer son espace de travail.

Le chemin du répertoire canonique détermine l'identité stable d'un espace de travail ; changer l'ordre de la liste modifie le raccourci, pas l'espace de travail. Les projets ayant le même nom de répertoire restent séparés, et les liens symboliques vers le même répertoire sont dédupliqués. Le lancement du terminal et de l'éditeur cible explicitement l'espace de travail du projet. Les éditeurs qui réutilisent un processus/fenêtre existant peuvent conserver le comportement de l'espace de travail propre à cette application.

Les espaces de travail ouverts avant la mise à jour conservent leurs fenêtres existantes et leurs noms natifs. L'ouverture d'un projet après la mise à jour utilise sa nouvelle identité dérivée du chemin ; fermez les anciennes fenêtres de projet lorsque cela est pratique. Aucune association ou déplacement automatique n'est tenté car un ancien nom n'identifie pas le répertoire de manière fiable. En cas de noms de répertoires en double, utilisez le sélecteur, un numéro ou le chemin canonique complet plutôt qu'un nom ambigu.

L'ouverture d'un projet régénère `$XDG_RUNTIME_DIR/argvus/project-workspaces.json` de manière atomique à partir de la liste de projets configurée et des traductions. Il s'agit des métadonnées de session pour les étiquettes et infobulles des espaces de travail, et non de la configuration ; ne l'éditez pas. Rouvrez un projet après avoir modifié la liste ou la langue pour actualiser ses étiquettes. Mettez à jour à la fois `argvus` et `argvus-shell`, ainsi que la configuration `argvus-shell`, pour cette intégration.

## Projets

`argvus projects list --resolved` → `argvus launcher`

Le lanceur principal utilise Quickshell/QML et un moteur local en Rust. Il recherche applications, fenêtres, paramètres, actions, projets, hôtes SSH, fichiers et raccourcis. L’indexation est désactivée au départ et nécessite des dossiers choisis explicitement. Seuls les noms et chemins sont indexés, jamais le contenu. Les fichiers récents dépendent du registre XDG. Les fichiers cachés sont exclus par défaut et les liens symboliques de dossiers ne sont pas suivis.

`Super + O` ouvre le sélecteur dans l’interface choisie (TUI par défaut). **Rechercher par nom ou chemin**. `↑` / `↓` · `Enter` · `Esc`
