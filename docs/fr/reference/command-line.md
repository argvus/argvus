---
title: Ligne de commande
description: La commande argvus, ses sous-commandes, les indicateurs conservés pour les raccourcis clavier, et où chacun s'exécute.
---
`/usr/bin/argvus` est le point d'entrée public d'ARGVUS. C'est un programme Rust construit à partir du crate `argvus-cli`. Chaque sous-commande s'exécute soit à l'intérieur de ce programme, soit exécute un exécutable d'assistance depuis le répertoire commands, soit exécute un script packagé.

Exécutez `argvus --help` pour la liste installée avec votre version. Les sous-commandes sont écrites sans le préfixe `--`. Les formes `--` sont conservées uniquement lorsqu'un raccourci clavier ou une entrée de bureau les utilise.

## Où chaque commande s'exécute

- **Dans le processus :** la commande est une bibliothèque de l'espace de travail et s'exécute à l'intérieur de `argvus`. Aucun exécutable séparé n'existe. Ce sont `config`, `theme`, `i18n`, `keys`, `gpg`, `projects`, `ssh`, `terminal`, `system-monitor`, `network`, `bluetooth`, `focus status`, `widget-telemetry`, `tui-terminal`, `sensors` et `setup`.
- **Helper :** un exécutable distinct dans `/usr/lib/argvus/commands/`, installé par le package `argvus`. Il s'agit de `control-center` (application de terminal), `argvus-du` (lancé avec `argvus du`) et des applications GTK 4 `taskbar-calendar`, `removable-devices`, `focus` et `clock`.
- **Exécutable privé :** un exécutable qu'un autre package installe dans `/usr/lib/argvus/commands/`. `argvus` le démarre uniquement. Il s'agit notamment de `session`, `start`, `tty`, `sessionctl`, `launcher`, `snippets`, `git`, `app-profiles-yazi-keymap`, `notifications`, `displayctl`, `firewall`, `accounts`, `taskbar-actions` et les points d'entrée `greeter-*`.
- **Script :** un script shell packagé exécuté avec `/bin/sh`. Ce sont les commandes du script Hyprland répertoriées ci-dessous.

`ARGVUS_COMMANDS_DIR` modifie le répertoire des commandes, pour les tests et les vérifications `DESTDIR`. Un exécutable privé qui n'y est pas trouvé est recherché sur `PATH`.

## Une fenêtre par application

La plupart des applications ARGVUS gardent une seule fenêtre. Relancer une application n'en ouvre pas une deuxième. Si la fenêtre est déjà ouverte, Hyprland lui donne le focus (et bascule sur son espace de travail si elle se trouve sur un autre) et la nouvelle commande se termine sans rien ouvrir. Cela s'applique à :

- les sélecteurs en terminal lancés avec `argvus launcher`, `clipboard`, `snippets`, `calculator`, `wallpapers`, `ai-agents` et `weather --tui` ;
- les overlays GTK `argvus clipboard --gui` et `argvus weather --gui`. Ce sont des overlays layer-shell sans espace de travail propre : un second appel ne fait rien, il n'ouvre pas de copie et ne ferme pas la première. `argvus weather-location` a son propre verrou ;
- `argvus control-center` et `argvus game-snake` ;
- les paquets indépendants `argvus-connect`, `argvus-todo`, `argvus-backup` et `argvus-wellness`, qui appliquent la même règle dans leurs propres dépôts.

Hors de Hyprland, aucune fenêtre ne peut être retrouvée : c'est le fichier de verrou `argvus-<name>.lock` dans `$XDG_RUNTIME_DIR` (ou `/tmp` si la variable n'est pas définie) qui décide.

Exceptions : `argvus ferret` peut ouvrir plusieurs fenêtres. `argvus viewer` ouvre une nouvelle fenêtre à chaque lancement. `argvus files` ouvre également une nouvelle fenêtre à chaque lancement. `argvus terminal`, `argvus spf` et `argvus yazi` ne sont pas limités à une seule fenêtre.

## Sous-commandes

| Commande | Fonctionne | Remarques |
| --- | --- | --- |
| `argvus config ...` | En cours | Modèle de configuration et outils. Atteint également par `theme-switch` et `effects-toggle`. |
| `argvus theme ...` | En cours | `apply ID` est le commutateur de thème (le même que `theme-switch`). Constructions de thèmes : `list` les thèmes installés, `check DIRECTORY` un thème par rapport aux modèles installés, `render ID [--variant sticky\|spaced] [--accent #RRGGBB] [--output DIRECTORY]`. Voir [Apparence et thèmes](/docs/developer-guide/subsystems/appearance-and-themes/). |
| `argvus i18n ...` | En cours | Traductions : `get DOMAIN KEY [name=value...]`, `locale`, `list`, `validate [LOCALE]`. |
| `argvus keys ...` | En cours | Gestionnaire de clés SSH. `gpg` est un alias pour les sous-commandes GPG. |
| `argvus gpg ...` | En cours | Clés GPG : `list`, `status`, `generate`, `export-public`, `export-private`, `import`, `import-private`, `delete`, `edit`, `keyserver`. |
| `argvus projects ...` | En cours | Sélecteur de projet, dans l'interface choisie pour ARGVUS Projects (`--gui` ou `--tui` pour un seul lancement). |
| `argvus ssh ...` | En cours | Sélecteur d'hôtes SSH, dans l'interface choisie pour ARGVUS SSH : `[--gui\|--tui]`, `open HOST`, `list`. Sauf pour `list`, il nécessite le service SSH (`sshd.service` ou `sshd.socket`) actif. |
| `argvus terminal ...` | En cours | Le profil de terminal ARGVUS. |
| `argvus system-monitor ...` | En cours | Le moniteur système btop ; `--gpu` sélectionne uniquement les boîtiers GPU, et `--panel [--cpu|--mem|--gpu]` l'intègre dans le shell TUI ARGVUS. |
| `argvus du` | Assistant (application terminal) | Ouvre l'analyseur d'utilisation du disque ARGVUS dans une fenêtre Kitty dédiée et exécute ncdu. |
| `argvus network ...` | En cours | Statut et contrôles de NetworkManager (`networkctl` est conservé comme alias). |
| `argvus bluetooth ...` | En cours | Statut et contrôles Bluetooth (`bluetoothctl` est conservé comme alias). |
| `argvus widget-telemetry block ...` | En cours | Le bloc de télémétrie de Taskbar. C'est le chemin principal de la barre. |
| `argvus widget-telemetry toggle ...` | En cours | Active ou désactive les blocs de télémétrie, et leur ordre. |
| `argvus game-snake` | Exécutable privé | Le jeu Snake pour le terminal, du projet indépendant `argvus-game-snake`, un package optionnel. En dehors d'un terminal, il en ouvre un. |
| `argvus connect` | Exécutable privé | ARGVUS Connect, Google Drive en dossier en lecture et écriture, du paquet indépendant `argvus-connect`, un paquet optionnel. Lorsqu’il n’est pas installé, la commande s’arrête et indique comment l’installer (`sudo pacman -S argvus-connect`). Formes : `argvus connect [--gui\|--tui\|status\|login\|logout\|mount\|unmount\|sync]`. |
| `argvus todo` | Exécutable privé | ARGVUS TODO, gestionnaire de tâches local (projets, sections et tâches) avec fenêtre GTK et TUI, du paquet indépendant `argvus-todo`, un paquet optionnel. Lorsqu’il n’est pas installé, la commande s’arrête et indique comment l’installer (`sudo pacman -S argvus-todo`). Formes : `argvus todo [--gui\|--tui\|quick-add\|backup\|backups\|verify\|restore\|export-json\|import-json]`. Tous les arguments sont transmis sans modification. |
| `argvus backup` | Exécutable privé | ARGVUS Backup, outil de sauvegarde basé sur restic avec fenêtre GTK et TUI, du paquet indépendant `argvus-backup`, un paquet optionnel. Lorsqu’il n’est pas installé, la commande s’arrête et indique comment l’installer (`sudo pacman -S argvus-backup`). Formes : `argvus backup [--gui\|--tui\|quick\|presets\|run\|snapshots\|restore\|status]`. Tous les arguments sont transmis sans modification. |
| `argvus wellness` | Exécutable privé | ARGVUS Wellness, rappels de pauses pour les yeux, d’eau et de mouvement, avec fenêtre GTK et TUI, du paquet indépendant `argvus-wellness`, un paquet optionnel. Lorsqu’il n’est pas installé, la commande s’arrête et indique comment l’installer (`sudo pacman -S argvus-wellness`). Formes : `argvus wellness [--gui\|--tui\|status\|hydration\|break\|done\|snooze\|skip\|pause\|resume\|stats]`. Tous les arguments sont transmis sans modification. |
| `argvus viewer` | Exécutable privé | ARGVUS Viewer, visionneuse d’images et de PDF avec fenêtre GTK, du paquet indépendant `argvus-viewer`, que `argvus` installe comme dépendance. Lorsqu’il n’est pas installé, la commande s’arrête et indique comment l’installer (`sudo pacman -S argvus-viewer`). Formes : `argvus viewer [--fullscreen] [--slideshow] [--page NUMBER] [PATH...]`. Tous les arguments sont transmis sans modification. |
| `argvus files` | Exécutable privé | ARGVUS Files, gestionnaire de fichiers avec fenêtre GTK 4, du paquet indépendant `argvus-files`, que `argvus` installe comme dépendance. Lorsqu’il n’est pas installé, la commande s’arrête et indique comment l’installer (`sudo pacman -S argvus-files`). Formes : `argvus files [--select] [--split] [PATH...]`. Tous les arguments sont transmis sans modification. |
| `argvus wallpapers [--gui\|--tui]` | Répartiteur → fenêtre GTK ou galerie du terminal | ARGVUS Wallpapers, la galerie de fonds d’écran. Sans option, il ouvre l’interface choisie pour ARGVUS Wallpapers dans Interfaces des applications (par défaut, la galerie du terminal) ; `--tui` ouvre la galerie du terminal et `--gui` la fenêtre GTK, pour une seule exécution. |
| `argvus firewall` | Exécutable privé | ARGVUS Firewall, le pare-feu de cet ordinateur, avec une fenêtre GTK et une TUI, du paquet `argvus-firewall`. Sans commande, il ouvre l'interface choisie pour ARGVUS Firewall. Formes : `argvus firewall [--gui\|--tui]`, `on [--yes]`, `off`, `status [--json]`, `rules`, `apply FILE [--yes]`, `export`. |
| `argvus control-center [page]` | Assistant (application terminal) | Ouvre le Centre de Contrôle, ou met le focus sur la fenêtre déjà ouverte. |
| `argvus welcome [--if-needed]` | Dispatcheur → Centre de Contrôle | Ouvre la page d'accueil intégrée dans le Centre de Contrôle. `--if-needed` s'ouvre une fois, sauf si les enregistrements de progression par utilisateur indiquent que l'accueil a déjà été affiché, complété ou rejeté. |
| `argvus taskbar-calendar [args]` | Application GTK 4 | Par défaut sur `toggle`. |
| `argvus removable-devices [args]` | Application GTK 4 | Par défaut sur `menu`. |
| `argvus focus [--toggle] [--start\|--pause] [--x X --y Y] [--bar-bottom PX --bar-right PX]` | Application GTK 4 | Popup de focus ARGVUS. Une instance par session. |
| `argvus focus status --taskbar [--follow]` | En cours de traitement | Émet l'indicateur de barre des tâches Focus en tant que JSON Taskbar ; `--follow` diffuse les changements sans charger GTK. |
| `argvus capture ...` | Exécutables privés | Captures d’écran, enregistrement de l’écran, lecture de texte et historique des captures. Voir [ARGVUS Capture](#argvus-capture). |
| `argvus clock [--toggle] [--background] [--page PAGE] [--x X --y Y] [--bar-bottom PX --bar-right PX]` | Application GTK 4 | Popup de l'horloge ARGVUS. Une instance par session ; `--background` maintient les alarmes actives sans popup. |
| `argvus loading-theme ...` | `splash` emballé à `/usr/lib/argvus/loading-theme/splash` | La superposition des rechargements directs de session ; un changement de thème ne l'utilise pas. |
| `argvus session`, `start`, `tty`, `sessionctl` | Exécutables privés | Points d'entrée de session et contrôleur de session. |
| `argvus greeter`, `greeter-session`, `greeter-tui`, `greeter-setup` | Exécutables privés | Points d'entrée du greeter. |
| `argvus accounts` | Exécutables privés | Outils de comptes. |
| `argvus launcher`, `snippets`, `git` | Exécutables privés | Outils de lancement et de sélection. |
| `argvus tui-terminal` | En processus | Enveloppe de terminal pour applications TUI. |
| `argvus sensors` | En processus | Aperçu en direct de la température depuis `sensors -j`. |
| `argvus virtualization [environment]` | En processus | Affiche l'hyperviseur de cette machine, ou `none` sur du matériel physique. `environment` affiche les variables de session pour les machines virtuelles (`ARGVUS_VIRTUALIZATION`, `ARGVUS_VM_RENDERER`, `AQ_NO_MODIFIERS` et, avec le rendu logiciel, `LIBGL_ALWAYS_SOFTWARE` et `ARGVUS_LOW_POWER`). Voir [Machines virtuelles](/docs/user-guide/virtual-machines/). |
| `app-profiles-yazi-keymap` | Exécutable privé | Assistant de mappage des touches. |
| `argvus notifications`, `displayctl`, `taskbar-actions` | Exécutables privés | Notifications, affichage et actions sur la barre des tâches. |
| `argvus setup [options]` | En processus | Copie les valeurs par défaut packagées dans la configuration utilisateur. Voir ci-dessous. |

L’indicateur de notifications suit le mode Ne pas déranger de Dunst avec `argvus notifications taskbar --follow`. Si la surveillance par événements est indisponible, la barre des tâches interroge la commande d’état existante toutes les deux secondes.

L’indicateur d’enregistrement reçoit son état via `argvus capture video status --taskbar --follow`, une ligne JSON à chaque changement. Si le suivi par événements est indisponible, la barre des tâches exécute `argvus capture video status` chaque seconde.

Les arguments sont transmis tels quels, y compris les espaces et les valeurs vides. L'entrée standard, la sortie, l'erreur, les signaux et le statut de sortie appartiennent à la commande qui s'exécute. Un nom inconnu échoue avec un indice pour exécuter `argvus --help`. Une commande qui s'exécute en processus refuse un argument qui n'est pas en UTF-8 valide (statut de sortie 2) au lieu de transmettre une valeur altérée ; les commandes qui exécutent un programme séparé reçoivent les octets inchangés.

## Options et alias

Ces noms existent pour que les raccourcis clavier, les entrées de bureau et les scripts plus anciens continuent de fonctionner. Préférez la forme de sous-commande dans le nouveau code.

| Option ou alias | Équivalent |
| --- | --- |
| `--control-center`, `--about`, `--default-apps` | `control-center` (avec les pages `about` et `apps`) |
| page `--displays`, `--monitors` | `control-center displays` |
| `--network-interfaces` | `control-center network interfaces` |
| `--printers` (`argvus printers`) | `control-center printers` |
| `--system-monitor`, `--terminal`, `--game-snake` | `system-monitor`, `terminal`, `game-snake` |
| `--calendar`, `--removable-devices`, `--storage` | `taskbar-calendar`, `removable-devices` |
| `--focus`, `--clock` | `focus`, `clock` |
| `--spf`, `--superfile` | le gestionnaire de fichiers (`spf`) |
| `--yazi`, `--yazy` | le navigateur de fichiers (`yazi`) |
| `--setup` | `setup` |
| `--start-desktop` | démarre `tty` (aucun argument n'est transmis) |
| `--version`, `-V`, `version` | tirages `ARGVUS <version>` |
| `help`, `--help`, `-h` | imprime l'utilisation |
| `networkctl`, `bluetoothctl` | `network`, `bluetooth` |
| `widget-telemetry-toggle`, `widget-telemetry-block` | `widget-telemetry toggle`, `widget-telemetry block` |
| `theme-switch` | `config theme-apply` |
| `effects-toggle` | `config effects` |

Le centre de contrôle accepte les anciens indicateurs de page comme premier argument et les mappe aux noms de page. Exemples : `--apps` devient `apps`, `--keyboard-layout` devient `locale` et `--hostname` devient `system`.

## Commandes du script Hyprland

Ces scripts emballés sont exécutés et utilisés par la configuration de Hyprland :

`scratchpad`, `spaces-switch`, `toggle-sidebar`, `brightness-switch`, `toggle-mode`, `keep-awake [status|status-json|on|off|toggle]`, `hypr-power-menu`.

`argvus hypr-screenshot` est l’ancien nom de `argvus capture`, et ses options sont traduites vers `argvus capture`. Une copie utilisateur de `hypr-screenshot.sh` ne remplace que cette route. Voir [ARGVUS Capture](#argvus-capture).

Un script dans la configuration de l'utilisateur remplace celui emballé. L'ordre de recherche est le même que `argvus` : la copie de la configuration de l'utilisateur, puis la copie des données ARGVUS, puis la copie d'état, puis la copie générée, et seulement ensuite le fichier emballé sous `/usr/share/argvus`.

## ARGVUS Emoji

`.desktop`: `/usr/share/applications/argvus-emoji.desktop` · `Exec=argvus emoji-picker` · `Icon=argvus-emoji`.

`argvus emoji-picker` (`Super + .`). ←↑↓→  Tab   / Rechercher par nom ou mot-clé   Enter Insérer   Ctrl+C Copier   Ctrl+D Favoris   Esc.

Le sélecteur s’ouvre sur Tous. Les flèches gauche et droite changent de catégorie. Dans la version terminal (`--tui`), Tab fait défiler le focus entre la liste, Insérer, Copier et Favori ; Maj+Tab revient en arrière. Entrée exécute le bouton ayant le focus ; depuis la liste, elle insère l’emoji. Lorsqu’un bouton a le focus, les flèches gauche et droite choisissent la teinte de peau. Les flèches haut et bas parcourent la liste des emojis.

## Exemples

```sh
argvus control-center displays
argvus taskbar-calendar toggle
argvus widget-telemetry block header system
argvus widget-telemetry toggle status
argvus i18n get widget-telemetry label.device
argvus config get /appearance/theme
argvus network status
argvus bluetooth status
argvus gpg list
```
## Configuration

`argvus setup` copie les paramètres par défaut fournis avec `/usr/share/argvus/<app>` dans `~/.config/argvus/data/<app>`, afin que vous puissiez les personnaliser. Il ne modifie jamais les fichiers fournis.

```sh
argvus setup --copy <app>          # copy one packaged app
argvus setup --copy-all            # copy every packaged app directory
argvus setup --copy <app> --force  # back up the existing destination first
argvus setup --copy <app> --dry-run
```
Une destination qui existe déjà est signalée et laissée telle quelle, sauf si `--force` est fourni. Avec `--force`, le répertoire existant est renommé en `<name>.bak-<timestamp>` avant la copie.

L'application `argvus` est spéciale : elle copie le contenu de son répertoire empaqueté dans la racine de configuration. Comme la racine de configuration existe déjà lorsque l'installation s'exécute, `--copy argvus` nécessite `--force` dans le code actuel.

L'installation valide chaque option avant de modifier quoi que ce soit. Les noms d'application invalides (vides, commençant par `.` ou contenant `/`) sont rejetés.

## Session et rechargement

`SUPER + SHIFT + R` exécute `argvus sessionctl reload`. Le contrôleur de session applique la configuration générée et redémarre uniquement les composants qu'il possède. Il ne copie pas `/usr/share/argvus` dans le répertoire personnel et ne remplace pas un fichier JSON malformé.

## Lumière nocturne

Ouvrez **Bureau & Saisie > Affichages > Lumière nocturne** ou exécutez `argvus control-center displays night-light`. Configurez la température, l'activation manuelle et les horaires locaux fixes via `argvus config display night-light`. Consultez [Lumière nocturne](/docs/user-guide/night-light/) pour les commandes, l'état et les exigences d'exécution.

`argvus tui-terminal --frame TITLE FOOTER COMMAND [ARG...]` exécute une commande interactive à l'intérieur du cadre de terminal partagé ARGVUS. Ctrl+E ferme le cadre ; son appelant fournit le pied de page localisé. Utilisez ceci à l'intérieur d'un terminal, ou comme la commande passée à `argvus tui-terminal --term kitty -- ...`. Le cadre capture toujours la souris et conserve 10 000 lignes d'historique. Lorsque la commande demande les événements souris, le cadre lui transmet les clics, les glissements et les événements de molette. Sinon, la molette fait défiler l'historique du cadre pour une commande de l'écran principal (l'en-tête affiche « ↑ N », le nombre de lignes remontées) et envoie des touches fléchées à une commande en plein écran. Un glissement avec le bouton gauche sélectionne le texte de la zone de contenu et le copie dans le presse-papiers au relâchement du bouton. Saisir une touche ou coller ramène à l'écran en direct.

`argvus tui-terminal --term kitty --profile ai-agents` utilise une configuration Kitty dédiée avec des onglets cachés et uniquement des raccourcis pour le presse-papiers. L'appelant fournit la commande et le titre ; le placement de la fenêtre est géré par la règle Hyprland pour la classe `argvus-ai`.

## Lanceur et recherche

`argvus control-center launcher` · `argvus launcher`

`argvus config get /launcher --effective`

Configurer la recherche: Favoris, Afficher les fichiers récents, Indexer les noms de fichiers, Dossier indexé, Dossier exclu, Suspendre l’indexation, Inclure les fichiers cachés, Réduire les animations.

`argvus launcher-engine serve`: JSON Lines. `argvus control-center --search-catalog`: JSON. `argvus control-center --search-id ID`. `argvus projects list --resolved`.

Ouvrez depuis le lanceur d’applications : **ARGVUS Theme Selector** · **ARGVUS Layout Mode**.

**ARGVUS Layout Mode** (`argvus layout-mode-menu`) (SUPER + Shift + M). Choisissez le mode, la disposition des fenêtres et la position de la barre des tâches. **Tab**: Sticky / Spaced ⇄ Tile / Floating · Top / Bottom. **↑ / ↓ / ← / →**: Sélectionner. **Enter**: Appliquer. **Esc**: Fermer. L’application d’une disposition conserve le fond d’écran actuel.

Les cartes non sélectionnées ont une opacité de 40 % ; les aperçus des sous-modes mesurent 75 % des aperçus principaux.

Les applications lancées depuis les sélecteurs affichent leur progression dans le sélecteur, sans écran de chargement de session. Les modes préparent la position finale de la barre avant le rechargement ; les redémarrages nécessaires sont regroupés dans une transaction systemd.

`argvus-lifecycle` · `SUPER + Esc`

`argvus lock` · Hyprlock

ARGVUS Lifecycle suit le rayon effectif des coins et le flou global de Hyprland. Il utilise un fondu lorsque les animations sont activées.

Lorsque Lifecycle est ouvert, il bloque les clics et le défilement sur tous les écrans et suspend les raccourcis ordinaires de Hyprland.

## ARGVUS Keybindings

`argvus keybindings` · `SUPER + Shift + ?`

`↑ / ↓` Naviguer · `Tab` Changer de panneau · `/` Recherche · `Esc` Fermer

Les coins du panneau suivent l’arrondi défini dans le centre de contrôle ou le sélecteur de mode.

**ARGVUS Presse-papiers** · `argvus clipboard` · `Super + H` · `↑` `↓` (Naviguer) · `/` (Rechercher) · `Enter` (Copier) · `Delete` (Effacer l’historique) · `Esc` (Fermer)

**ARGVUS Presse-papiers (TUI)** · `argvus clipboard --tui` · `↑` `↓` (Naviguer) · Saisir (Rechercher) · `Enter` (Copier) · `Ctrl+D` (Effacer l’historique) · `Esc` (Fermer)

**ARGVUS Délai de verrouillage** · `argvus idle-timeout` · `Super + Shift + L` · `↑` `↓` (Naviguer) · `Enter` (Sélectionner) · `Esc` (Fermer)

**ARGVUS Météo** · `argvus weather` · `Super + Shift + W` · Actuel · Prochaines 24 heures · 7 jours

- `argvus weather --gui` · Par heure / Par jour · Tab Onglets · ←/→ Naviguer · R Actualiser · L Lieu · U Unité de température · Esc Fermer
- `argvus weather --tui` · Actuel / Prochaines 24 heures / 7 jours · `Tab` / `← →` Onglets · `↑ ↓` Défiler · `R` Actualiser · `L` Lieu · `Esc` Fermer

Lieu · `argvus weather-location`

**Actions** → **Unité de température** · `Enter` · °C ↔ °F

## ARGVUS Générateur de mots de passe

**ARGVUS Générateur de mots de passe** · `argvus password-generator` · `Super + Shift + P` · Lanceur → **ARGVUS Password Generator**

Control Center → Apparence → Style d'application → Interfaces des applications → ARGVUS Password Generator · TUI (Par défaut) / GTK

- **Aléatoire** · 8–100 caractères · Chiffres · Symboles
- **Mots** · 3–20 parties · Commencer par une majuscule · Utiliser des mots entiers
- **Code PIN** · 3–12

`↑` `↓` / `Tab` Naviguer · `←` `→` Choisir le type de mot de passe / Caractères / Parties · `Enter` / `Space` Basculer

`C` **Copier le mot de passe** · `R` **Générer un autre mot de passe** · `Esc` Fermer

### ARGVUS Emoji / ARGVUS Clipboard

```sh
argvus emoji-picker --tui
argvus emoji-picker --gui
argvus clipboard --tui
argvus clipboard --gui
```

### ARGVUS Launcher (TUI)

```sh
argvus launcher --tui
argvus launcher --gui
```

### ARGVUS AI Agents / ARGVUS Removable Devices (TUI)

```sh
argvus ai-agents --tui
argvus-ai uninstall --tui
argvus removable-devices --tui
argvus removable-devices --tui devices
```

Entrée ouvre l’agent dans une fenêtre distincte et ferme le sélecteur.

### ARGVUS Calculator (TUI)

```sh
argvus calculator --tui
argvus calculator --gui
```

- `F2` · ⚙
- `F3` · Historique

### ARGVUS Snippets (TUI)

```sh
argvus snippets --tui
argvus snippets --gui
```

### ARGVUS Wallpapers (TUI)

```sh
argvus wallpapers --tui
argvus wallpapers --gui
```

Les flèches déplacent la sélection ; `/` ou la saisie lance la recherche ; `Entrée` sélectionne ; `Tab` alterne entre la recherche et la grille ; `Échap` efface la recherche, revient en arrière, puis ferme.

### ARGVUS TUI

Les applications TUI d’ARGVUS s’ouvrent dans des fenêtres flottantes centrées et sans onglets. L’arrière-plan du lanceur est flouté lorsque la transparence et le flou sont activés.

**ARGVUS Emoji (TUI)** · 110 × 28 cellules

`Enter` Insérer · `Ctrl+C` Copier

Cliquez sur une catégorie, un emoji, son étoile ou un bouton ; la molette de la souris fait défiler la liste.

## ARGVUS Capture

```text
argvus capture
argvus capture image [region|window|monitor|all] [--delay SECONDS] [--cursor] [--copy|--save|--annotate]
argvus capture video [toggle|stop|status] [region|window|monitor]
argvus capture text [region|window|monitor] [--lang LANGUAGE] [--stdout]
argvus capture history [--gui|--tui]
argvus capture video status --taskbar --follow
```

`argvus capture` ouvre la superposition. Une `region` ouvre la superposition dans le mode correspondant. `window`, `monitor` et `all` agissent immédiatement : `image` prend l’image, `video toggle` démarre ou met en pause l’enregistrement, et `text` lit le texte. `video stop` enregistre l’enregistrement. `video status` affiche une ligne d’état, et `video status --taskbar --follow` diffuse l’état pour la barre des tâches. `history` ouvre l’historique des captures dans l’interface choisie dans l’Apparence, sauf si `--gui` ou `--tui` est donné.

`--delay` accepte `0`, `3`, `5` ou `10` secondes. `argvus capture --help` affiche l’usage. Les touches, préférences et fichiers sont décrits dans [ARGVUS Capture](/docs/components/argvus-capture/).

## OCR · Tesseract

```text
argvus ocr
argvus ocr --active-window --stdout
argvus ocr --lang por
argvus ocr --region '0,0 800x600' --stdout
argvus ocr languages
argvus ocr languages --json
argvus ocr language por
```

Utilisez `--lang` avec le code du modèle pour une seule capture. La préférence enregistrée est conservée.

`tesseract` · `tesseract-data-eng` · `tesseract-data-por` · `grim`

`argvus ocr` sans `--active-window` ni `--region` demande à ARGVUS Capture la zone. La zone se sélectionne dans ARGVUS Capture en mode Texte. `slurp` n’est pas utilisé.

## Orca · AT-SPI

```text
argvus accessibility reader
argvus accessibility reader start
argvus accessibility scale
argvus accessibility scale MONITOR VALUE
argvus accessibility contrast on
argvus accessibility contrast off
argvus accessibility motion on
argvus accessibility motion off
argvus accessibility motion
```

## Dictée · whisper.cpp


```text
argvus dictation language pt
argvus dictation toggle
argvus dictation stop
argvus dictation cancel
argvus dictation status
```

`auto` · `en` · `pt`

`argvus dictation model import FILE`

**Reconnaissance vocale** · GTK / TUI. Choisissez la visionneuse de transcription dans Interfaces des applications. L’indicateur d’enregistrement utilise GTK.

- GTK · `Enter` Arrêter · `Esc` Annuler
- GTK / TUI · `Enter` Copier · `Esc` Fermer
  > Vous n’avez pas copié la transcription. Voulez-vous vraiment fermer la fenêtre ?

Le microphone est désactivé. Réactivez-le pour utiliser la dictée.

### Outils d’accessibilité · `argvus-assistive-tools`

- Lecteur d’écran (Orca) · `Super+Ctrl+S` · `argvus screen-reader toggle`
- Reconnaissance vocale (Whisper) · `Super+Ctrl+D` · `argvus dictation toggle`

Si Orca est actif, il redémarre automatiquement quand la langue de l’interface ARGVUS change.
