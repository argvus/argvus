# ARGVUS Web Apps

Ouvrez Web Apps depuis le lanceur ou avec une commande ci-dessous. Indiquez un nom et une URL HTTP ou HTTPS. Vous pouvez rechercher, ouvrir, modifier ou supprimer les applications enregistrées.

Choisissez GTK ou TUI pour Web Apps dans le Centre de contrôle avec la commande suivante.

```sh
argvus control-center appearance web-apps
argvus web-apps --gtk
argvus web-apps --tui
argvus web-apps list
argvus web-apps create --name Example --url https://example.org
argvus web-apps edit <id> --profile isolated
argvus web-apps launch <id>
argvus web-apps remove <id> --yes
```

La sélection automatique utilise en priorité le navigateur par défaut compatible ou, à défaut, un navigateur installé. L’icône peut venir du site, d’un fichier, d’une URL d’image ou du thème. Le profil partagé réutilise la session existante. Un profil isolé sépare les cookies et réglages. La suppression de ses données demande une confirmation distincte.

[English reference](../../../en/components/argvus-web-apps/index.md)
