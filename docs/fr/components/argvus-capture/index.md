---
title: ARGVUS Capture
description: Captures d’écran, enregistrement de l’écran, lecture du texte et des codes QR, images épinglées et historique des captures, depuis le clavier ou la souris.
---

ARGVUS Capture prend des images de l’écran et enregistre l’écran. Il lit aussi le texte et les codes QR d’une image. Il remplace l’ancien script `hyprshot`. Il fonctionne pour une zone, une fenêtre, un moniteur ou tous les moniteurs.

Ouvrez-le avec **Print**, ou exécutez :

```sh
argvus capture                 # open the overlay in Image mode
argvus capture image window    # take the focused window now
argvus capture video toggle    # start or pause the recording of the focused monitor
argvus capture text region     # select a region and read its text
argvus capture history --gui   # open the history as a window
```

La superposition couvre l’écran. Choisissez un mode et une portée, puis appuyez sur **Entrée** ou double-cliquez sur la sélection.

## Commandes

```text
argvus capture
argvus capture image [region|window|monitor|all] [--delay SECONDS] [--cursor] [--copy|--save|--annotate]
argvus capture video [toggle|stop|status] [region|window|monitor]
argvus capture text [region|window|monitor] [--lang LANGUAGE] [--stdout]
argvus capture history [--gui|--tui]
```

- `image` sans portée, ou avec `region`, ouvre la superposition. Avec `window`, `monitor` ou `all`, la capture est immédiate.
- `--delay` accepte `0`, `3`, `5` ou `10` secondes. Un compte à rebours s’affiche d’abord.
- `--cursor` inclut le pointeur dans l’image.
- `--copy`, `--save` et `--annotate` choisissent l’action de cette seule capture. Sans eux, une capture immédiate (`window`, `monitor` ou `all`) est enregistrée et copiée. Une zone dans la superposition utilise l’action définie dans les Préférences.
- `video toggle` sans portée enregistre le moniteur actif. `video region` ouvre la superposition en mode Vidéo. `video window` enregistre la fenêtre active. `all` n’est pas disponible pour les enregistrements.
- `video stop` arrête l’enregistrement et enregistre le fichier.
- `video status` affiche une ligne d’état. `video status --taskbar --follow` affiche une ligne JSON à chaque changement d’état. La barre des tâches utilise cette forme.
- `text` lit le texte de la zone choisie. `--lang` accepte un code de langue, par exemple `por`. `--stdout` affiche le texte au lieu de l’afficher dans une fenêtre.
- `history` liste les captures. Son interface suit la préférence de l’Apparence. Voir [Historique](#historique).

`argvus capture --help` affiche l’usage.

## Raccourcis clavier

Les raccourcis par défaut sont listés dans [Raccourcis clavier](/docs/argvus-hyprland/keyboard-shortcuts/).

| Raccourci | Action |
| --- | --- |
| `Print` | Ouvrir ARGVUS Capture |
| `SHIFT + Print` | Ouvrir l’historique des captures (`argvus capture history`) |
| `SUPER + Print` | Capturer la fenêtre active (sans clic) |
| `SUPER + Shift + Print` | Capturer le moniteur actif |
| `SUPER + Ctrl + Print` | Lire le texte (`argvus ocr`, voir [Texte et codes QR](#texte-et-codes-qr)) |
| `SUPER + G` | Démarrer, mettre en pause ou reprendre un enregistrement d’écran |
| `SUPER + Shift + G` | Arrêter et enregistrer l’enregistrement |

## Touches de la superposition

Chaque touche fonctionne dans les modes indiqués. Une touche qui n’est pas listée pour un mode ne fait rien dans ce mode.

| Touche | Action | Modes |
| --- | --- | --- |
| `1` | Mode Image | Tous |
| `2` | Mode Vidéo | Tous |
| `3` | Mode Texte | Tous |
| `R` | Zone | Tous |
| `W` | Fenêtre | Tous |
| `M` | Moniteur | Tous |
| `A` | Tous les moniteurs | Image |
| `D` | Délai : fait défiler 0, 3, 5 et 10 secondes | Tous |
| `K` | Inclure le pointeur | Image |
| `O` | Son du système dans l’enregistrement | Vidéo |
| `N` | Microphone dans l’enregistrement | Vidéo |
| `L` | Langue du texte | Texte |
| `C` | Copier l’image | Image |
| `S` | Enregistrer et copier l’image | Image |
| `E` | Annoter | Image |
| `T` | Extraire le texte | Image |
| `Q` | Lire un code QR | Image, Texte |
| `P` | Épingler l’image à l’écran | Image |
| `H` | Ouvrir l’historique | Tous |
| `?` ou `F1` | Afficher l’aide | Tous |
| `Esc` | Revenir en arrière | Tous |
| `Entrée` | Exécuter l’action principale du mode | Tous |
| Flèches | Déplacer le réticule, la sélection ou la cible | Tous |
| `Ctrl` + Flèches | Déplacer d’un pixel | Tous |
| `Maj` + Flèches | Redimensionner la sélection | Tous |
| `Espace` | Définir le premier coin, puis le second | Tous |
| `Tab` | Fenêtre, moniteur ou contrôle suivant | Tous |

Les lettres fonctionnent en majuscules ou en minuscules. Si **Après la sélection d’une zone** est réglé sur **Attendre la touche d’une action**, appuyez sur l’une des touches d’action (`C`, `S`, `E`, `T`, `Q` ou `P`) après avoir sélectionné une zone. En mode Texte, `Entrée` lit le texte. En mode Vidéo, `Entrée` démarre l’enregistrement.

## Souris

La souris fait le même travail que le clavier.

- Déplacez le pointeur pour mettre en évidence une fenêtre ou un moniteur.
- Faites glisser pour sélectionner une zone. Faites glisser à l’intérieur d’une sélection pour la déplacer, ou faites glisser ses bords pour la redimensionner.
- Double-cliquez pour confirmer la zone en surbrillance.
- Faites un clic droit pour revenir en arrière.

## Images

- **Copier** place l’image dans le presse-papiers.
- **Enregistrer et copier** enregistre un fichier PNG et le copie. Si le fichier ne peut pas être enregistré, l’image reste dans le presse-papiers et un message l’indique.
- **Annoter** enregistre l’image et l’ouvre dans l’éditeur d’annotations (`satty`). Le fichier original n’est pas modifié. La copie annotée est enregistrée à côté, avec `- annotated` dans son nom.
- **Extraire le texte** et **Lire le code QR** sont décrits plus bas.
- **Épingler** enregistre l’image et l’affiche dans une petite fenêtre au-dessus des autres fenêtres. Voir [Épingler](#épingler).
- **Délai** attend avant la capture, avec un compte à rebours. Relancer ARGVUS Capture pendant le compte à rebours l’annule. Un clic sur le compte à rebours l’annule aussi.

Une notification suit chaque image enregistrée. Elle propose **Ouvrir**, **Ouvrir le dossier** et **Annoter**.

## Enregistrement

- Appuyer sur `2` ouvre le mode Vidéo. Sélectionnez une zone et appuyez sur **Entrée**. Un fin cadre marque la zone enregistrée.
- **SUPER + G** enregistre le moniteur actif. Appuyez à nouveau pour mettre en pause, puis encore pour reprendre.
- **SUPER + Shift + G** arrête l’enregistrement et enregistre le fichier. Une notification suit, avec **Ouvrir** et **Ouvrir le dossier**.
- Les enregistrements sont écrits avec `gpu-screen-recorder`. Ils continuent de tourner quand la commande qui les a démarrés se termine.
- Le son et le microphone sont mélangés dans une seule piste audio. Activez-les ou désactivez-les avec `O` et `N` dans la superposition, ou dans les Préférences.

**Limite connue :** un enregistrement de fenêtre enregistre l’emplacement où se trouve la fenêtre. Il ne suit pas la fenêtre quand elle se déplace.

L’indicateur de la barre des tâches affiche l’état de l’enregistrement. Son info-bulle indique aussi quand le microphone est enregistré.

## Texte et codes QR

- **Texte** nécessite le paquet optionnel `argvus-assistive-tools` et au moins une langue Tesseract. Sans eux, la superposition affiche : « Install argvus-assistive-tools and a Tesseract language to extract text ».
- Sans `--stdout`, le texte est affiché par `argvus ocr`. Avec `--stdout`, il est affiché dans le terminal.
- Appuyez sur `L` en mode Texte, ou utilisez `--lang`, pour choisir une autre langue installée pour une seule capture. La langue enregistrée ne change pas.
- **SUPER + Ctrl + Print** exécute `argvus ocr`. La sélection de la zone ouvre ARGVUS Capture en mode Texte. Le raccourci n’est créé que lorsque les outils d’assistance sont installés.
- **Codes QR :** `Q` lit les codes présents dans l’image. Les codes sont affichés comme du texte dans une fenêtre. Ils ne sont jamais ouverts, car un code peut contenir n’importe quelle adresse. Si aucun code n’est trouvé, une notification le signale.

## Épingler

Une image épinglée est une fenêtre normale avec sa propre classe. Hyprland la met en flottant et l’épingle, donc les raccourcis habituels de fenêtre fonctionnent aussi sur elle.

Dans la fenêtre épinglée :

| Touche | Action |
| --- | --- |
| Flèches | Déplacer l’image |
| `+` ou `-` | L’agrandir ou la réduire |
| `C` | Copier l’image |
| `E` | Annoter l’image |
| `Esc` ou `Q` | Fermer la fenêtre épinglée |

## Historique

`argvus capture history` liste les images et les enregistrements des deux dossiers, du plus récent au plus ancien. Appuyez sur **SHIFT + Print** pour l’ouvrir. Son interface se règle dans Centre de contrôle → Apparence → Style d’application → Interfaces des applications → **ARGVUS Capture**.

- **Graphique** ouvre une fenêtre. Elle reste au-dessus de toutes les autres fenêtres et se ferme lorsqu’un fichier s’ouvre.
- **Terminal** (par défaut) ouvre une fenêtre de terminal. Elle reste ouverte après **Entrée** ou **F**, et l’application s’ouvre dans une fenêtre flottante devant elle.

L’historique liste toutes les images et tous les enregistrements placés directement dans les deux dossiers de captures. Les sous-dossiers et les autres dossiers ne sont pas listés. Si une préférence de dossier change, les anciennes captures restent sur le disque, mais ne sont plus listées.

Les touches sont les mêmes dans les deux interfaces :

| Touche | Action | Fonctionne pour |
| --- | --- | --- |
| `Entrée` | Ouvrir le fichier avec l’application par défaut de son type (visionneuse d’images ou lecteur vidéo, réglée dans Centre de contrôle → Applications par défaut) | Images et enregistrements |
| `F` | Ouvrir son dossier | Images et enregistrements |
| `C` | Copier l’image | Images uniquement |
| `E` | Annoter l’image | Images uniquement |
| `P` | Épingler l’image à l’écran | Images uniquement |
| `Suppr` | Déplacer le fichier dans la corbeille, après confirmation | Images et enregistrements |
| `/` | Rechercher par nom ou date | Tous |
| `N` | Lancer une nouvelle capture | Tous |
| `1` | Afficher toutes les captures | Tous |
| `2` | Afficher seulement les images | Tous |
| `3` | Afficher seulement les enregistrements | Tous |
| `Esc` | Effacer d’abord la recherche, puis fermer l’historique | Tous |

`C`, `E` et `P` ne font rien pour un enregistrement, et l’historique affiche un message. **Suppr** demande une confirmation dans les deux interfaces. Dans la fenêtre, **Esc** annule d’abord la confirmation. Dans le terminal, les flèches, `Page précédente`, `Page suivante`, `Début` et `Fin` parcourent la liste.

**/** lance une recherche par nom ou par date. Saisissez un jour au format `AAAA-MM-JJ` ; l’heure n’est pas recherchée. Chaque mot saisi doit correspondre. Une flèche revient à la liste et conserve la recherche.

**N** ferme d’abord l’historique, puis lance une nouvelle capture. L’historique n’apparaît donc pas sur l’image.

Les filtres, la recherche et les indications de touches peuvent être cliqués dans les deux interfaces. Dans le terminal, un clic sélectionne une ligne, un clic sur la ligne sélectionnée l’ouvre, et la molette déplace la sélection. Dans la fenêtre, un double-clic ouvre le fichier.

## Préférences

Les préférences se trouvent dans **Centre de contrôle → Outils et diagnostics → Capture**, ou exécutez `argvus control-center capture`. La page comporte deux groupes : **Images** et **Enregistrements**. Chaque modification est enregistrée immédiatement. Elles sont stockées dans la configuration sous `/extensions/capture`.

| Libellé sur la page | Clé enregistrée | Par défaut | Choix (valeur enregistrée) |
| --- | --- | --- | --- |
| Après la sélection d’une zone | `region_action` | Annoter | Annoter (`annotate`), Enregistrer et copier (`save`), Copier (`copy`), Attendre la touche d’une action (`ask`) |
| Inclure le pointeur dans les images | `show_cursor` | Désactivé | Activé (`true`), Désactivé (`false`) |
| Délai | `delay` | Sans délai | Sans délai (`0`), 3, 5 ou 10 secondes (`3`, `5`, `10`) |
| Dossier des images | `image_directory` | Dossier Images → `Screenshots` | Chemin absolu ou `~/...` |
| Images par seconde | `video_fps` | 60 | `30`, `60` |
| Format du fichier | `video_format` | MKV | `mkv`, `mp4` |
| Enregistrer le son du système | `system_audio` | Activé | `true`, `false` |
| Enregistrer le microphone | `microphone` | Quand il n’est pas coupé | Quand il n’est pas coupé (`auto`), Toujours (`on`), Jamais (`off`) |
| Dossier des enregistrements | `video_directory` | Dossier Vidéos → `Screen recordings` | Chemin absolu ou `~/...` |

- **Quand il n’est pas coupé** enregistre le microphone lorsqu’une entrée par défaut existe et n’est pas coupée. **Toujours** l’enregistre lorsqu’une entrée par défaut existe. **Jamais** ne l’enregistre pas.
- Une préférence de dossier vide ou relative est ignorée, et le dossier par défaut est utilisé.
- Une valeur non valide revient à sa valeur par défaut. Les autres préférences restent appliquées.
- Une préférence de dossier change seulement l’emplacement des nouveaux fichiers. Les fichiers existants ne sont pas déplacés.

## Fichiers et dossiers

Sans dossier choisi, les fichiers vont dans les dossiers utilisateur XDG :

| Type | Dossier (nom anglais) | Nom du fichier |
| --- | --- | --- |
| Image | `Pictures/Screenshots` | `Screenshot 2026-12-26_13-00-00.png` |
| Image annotée | Même dossier | `Screenshot 2026-12-26_13-00-00 - annotated.png` |
| Enregistrement | `Videos/Screen recordings` | `Screen recording 2026-12-26_13-00-00.mkv` (ou `.mp4`) |

- Les noms des dossiers proviennent des traductions et sont affichés ici en anglais. Si un dossier n’existe pas, il est créé.
- Un fichier n’est jamais remplacé. Un nom déjà utilisé reçoit un numéro, par exemple `Screenshot 2026-12-26_13-00-00 (2).png`.
- Le fichier n’apparaît qu’une fois complet.
- L’état de l’enregistrement est conservé dans le cache, dans `$XDG_CACHE_HOME/argvus/hypr` (ou `~/.cache/argvus/hypr`). La barre des tâches le lit. Ne modifiez pas ces fichiers.

## Compatibilité avec hypr-screenshot

`argvus hypr-screenshot` fonctionne toujours. Il appelle `argvus capture` :

| Ancienne option | Désormais |
| --- | --- |
| `--image-region` | `argvus capture image region` |
| `--image-window` | `argvus capture image window` |
| `--image-full` | `argvus capture image monitor` |
| `--video-full` | `argvus capture video toggle` |
| `--video-full-stop` | `argvus capture video stop` |
| `--video-full-status` | `argvus capture video status` |
| `status --taskbar --follow` | `argvus capture video status --taskbar --follow` |

Une copie de `hypr-screenshot.sh` dans votre configuration utilisateur remplace seulement cette route. Les raccourcis par défaut et la barre des tâches n’utilisent pas cette copie. Ils appellent directement `argvus capture`.

## Paquets

ARGVUS Capture utilise ces programmes :

- `grim` prend les images.
- `satty` modifie les annotations.
- `gpu-screen-recorder` enregistre l’écran.
- `wl-clipboard` (`wl-copy`) remplit le presse-papiers.
- `xdg-user-dirs` fournit les dossiers des images et des enregistrements.
- `libnotify` (`notify-send`) affiche les notifications.
- `libpulse` (`pactl`) vérifie le microphone.

Le paquet `argvus` dépend de `grim`, `satty`, `gpu-screen-recorder`, `xdg-user-dirs`, `libnotify` et `libpulse`. Le paquet `argvus-desktop` dépend de `wl-clipboard`. `argvus-assistive-tools` est optionnel et n’est nécessaire que pour la lecture de texte.

## Dépannage

- **La superposition ne s’ouvre pas, ou affiche une erreur au sujet du layer shell.** ARGVUS Capture a besoin d’un compositeur prenant en charge layer-shell. Hyprland le fournit.
- **Aucune image n’est prise.** Vérifiez que `grim` est installé et que Hyprland est en cours d’exécution.
- **Annoter ne fait rien.** Vérifiez que `satty` est installé.
- **La lecture du texte demande d’installer argvus-assistive-tools.** Installez le paquet optionnel et une langue Tesseract. Puis exécutez `argvus ocr languages` pour lister les langues installées.
- **Un enregistrement ne démarre pas.** L’enregistreur doit ouvrir son fichier dans les 10 secondes. Si l’écran est dessiné par le processeur (rendu logiciel, comme `llvmpipe`), ARGVUS indique qu’un enregistrement nécessite un GPU. C’est typique d’une machine virtuelle sans accélération 3D : activez l’accélération 3D dans les paramètres de la machine virtuelle. Vérifiez que `gpu-screen-recorder` est installé et exécutez `argvus capture video status` pour voir l’état.
- **Un enregistrement indique qu’il n’a pas été enregistré.** Vérifiez l’espace libre du dossier. Arrêter un long enregistrement peut prendre jusqu’à deux minutes.
- **Le microphone n’est pas enregistré.** Vérifiez **Enregistrer le microphone** dans les Préférences. Avec **Quand il n’est pas coupé**, l’entrée par défaut doit exister et ne pas être coupée. Vérifiez l’info-bulle de la barre des tâches.
- **Une image épinglée ne se ferme pas.** Cliquez sur la fenêtre épinglée et appuyez sur **Esc** ou **Q**.
- **Une préférence ne s’applique pas.** La valeur est peut-être non valide. Une valeur non valide revient à sa valeur par défaut. Réglez de nouveau la préférence dans le Centre de contrôle.

## Voir aussi

- [Raccourcis clavier](/docs/argvus-hyprland/keyboard-shortcuts/)
- [Barre des tâches](/docs/argvus-shell/taskbar/)
- [Ligne de commande](/docs/reference/command-line/)
- [Centre de contrôle](/docs/components/argvus-control-center/)
