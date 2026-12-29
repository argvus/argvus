# ARGVUS Web Apps

Ouvrez Web Apps depuis le lanceur ou avec une commande ci-dessous. Indiquez un nom et une URL HTTP ou HTTPS. Vous pouvez rechercher, ouvrir, modifier ou supprimer les applications enregistrées.

Choisissez GTK ou TUI pour Web Apps dans le Centre de contrôle avec la commande suivante.

```sh
argvus control-center appearance web-apps
argvus web-apps --gui
argvus web-apps --tui
argvus web-apps list
argvus web-apps create --name Example --url https://example.org
argvus web-apps edit <id> --profile isolated
argvus web-apps launch <id>
argvus web-apps remove <id> --yes
```

Dans l’interface TUI, la fenêtre comprend un champ de recherche, une liste d’applications et un panneau de détails. Le panneau affiche le nom, l’URL, le navigateur, le profil et la source de l’icône. Ses boutons sont Ouvrir, Nouveau, Modifier et Supprimer. Tab et Maj+Tab déplacent le focus entre la liste et les boutons. Entrée exécute le bouton ciblé ; depuis la liste, elle ouvre l’application sélectionnée, ou en crée une s’il n’y en a aucune. Haut et Bas sélectionnent une application, et la molette de la souris fait défiler la liste. Dans un formulaire, Tab, Haut et Bas parcourent les champs puis les boutons Enregistrer et Annuler. Entrée modifie un champ texte ou passe à l’option suivante d’un champ à options. Gauche et Droite changent un champ à options. Dans la liste, Ctrl+N crée, Ctrl+E modifie et Ctrl+Delete supprime. Dans un formulaire, Ctrl+S enregistre. Échap ferme l’application ou quitte le formulaire. La souris peut cliquer sur les lignes, les champs et les boutons.

La sélection automatique utilise en priorité le navigateur par défaut compatible ou, à défaut, un navigateur installé. L’icône peut venir du site, d’un fichier, d’une URL d’image ou du thème. Le profil partagé réutilise la session existante. Un profil isolé sépare les cookies et réglages. La suppression de ses données demande une confirmation distincte.

[English reference](../../../en/components/argvus-web-apps/index.md)
