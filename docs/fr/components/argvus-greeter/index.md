---
title: Accueil
description: Le greeter de connexion qui a accueilli démarre, expédié dans le paquet argvus.
---
`argvus-greeter` est l'écran d'accueil de connexion pour greetd. C'est une interface terminale axée sur le clavier qui découvre les sessions Wayland installées, affiche les comptes avec leurs avatars et applique le thème ARGVUS actif pour le compte sélectionné.

Il fait partie du paquet `argvus`, le paquet unique du bureau. Son code source se trouve dans `crates/argvus-greeter` du dépôt `argvus`, en tant que membre de l'espace de travail racine Cargo, et il est construit avec le reste de `argvus`.

L'écran d'accueil ne gère pas lui-même l'authentification des utilisateurs. greetd gère l'authentification via PAM. Le lanceur ouvre l'écran d'accueil avec `argvus tui-terminal`, donc l'écran d'accueil n'a pas besoin d'un programme de terminal séparé.

Les fichiers de configuration de l'écran d'accueil sont installés sous `/etc/argvus`. Utilisez `argvus greeter-setup --help` pour voir les options de configuration que le paquet fournit. `--enable` et `--now` réinstallent `/etc/greetd/config.toml`, mais conservent une section `[initial_session]` existante (la connexion automatique définie dans **System Administration > Users & Groups > Users**) et affichent `Kept automatic login from the previous greetd config`. Pour le flux de connexion, voir [Sessions](/docs/user-guide/sessions/).

Les sessions sont recherchées dans `/usr/share/wayland-sessions` et `/usr/share/xsessions`. Les sessions X11 n'apparaissent que si `startx` (paquet `xorg-xinit`) et `Xorg` (paquet `xorg-server`) sont tous deux installés ; elles démarrent alors via `startx`. Les répertoires et entrées de session illisibles sont ignorés et journalisés, si bien qu'un fichier `.desktop` défectueux ne masque pas les autres. `XDG_CURRENT_DESKTOP` reçoit tous les `DesktopNames` de la session séparés par `:`, et `XDG_SESSION_DESKTOP` reçoit le premier.

La valeur `default` de la section `[session]` de `greeter.toml` sélectionne exactement une session : d'abord par identifiant (le nom du fichier `.desktop`), puis par nom, puis par `DesktopNames`. Par exemple, `default = "hyprland"` sélectionne Hyprland simple, et non ARGVUS. Si `default` vaut `argvus` et que la session ARGVUS n'est pas installée, une autre session Hyprland est sélectionnée.

Un `greeter.toml` invalide ou illisible n'empêche pas la connexion : l'écran d'accueil utilise les valeurs par défaut et affiche un avertissement dans la barre d'état. Les catalogues de traduction manquants reviennent à l'anglais intégré. Si l'écran de connexion se ferme de façon inattendue, il est rouvert. Après cinq échecs consécutifs, le compositeur de l'écran d'accueil se termine et greetd le relance ; un écran de connexion resté ouvert au moins 60 secondes remet le compteur à zéro.

La socket de transfert de connexion autorise chaque client avec les identifiants du pair noyau. Seul root, le propriétaire de l'assistant et le compte authentifié par greetd peuvent envoyer des commandes de contrôle. Les autres comptes locaux sont refusés même si la socket permet les connexions entre utilisateurs. Une trame DRM préparée est partagée avec le descripteur qui acquiert le master ; l'assistant attend ce descripteur avant de prendre en charge l'affichage. Le spinner s'affiche sur tous les moniteurs actifs.

Lorsque le champ d'authentification est actif, les caractères imprimables (y compris `j` et `k`) sont saisis dans la réponse. Tab et Shift-Tab déplacent le focus ; Backspace supprime le dernier caractère. Cela s'applique aux invites secrètes et non secrètes.

Échap efface le texte saisi. Si rien n'est saisi, Échap annule la tentative de connexion en cours, y compris pendant que PAM travaille, et place le focus sur la liste des comptes. Une fois la session en cours de démarrage, la tentative ne peut plus être annulée. Choisir un autre compte ou une autre session pendant qu'une tentative est ouverte annule cette tentative, afin qu'un mot de passe ne soit jamais envoyé au compte sélectionné précédemment.

Ctrl+U vide le champ d'authentification ; les autres combinaisons avec Ctrl, Alt ou Super ne saisissent aucun caractère. Les messages de PAM, comme un compte verrouillé et le nombre de minutes restantes avant le déverrouillage, restent visibles avec le résultat de la tentative. Les erreurs PAM courantes (compte verrouillé ou expiré, mot de passe expiré, trop de tentatives, connexion non autorisée) sont traduites.

Au démarrage, l'écran d'accueil applique au compositeur le clavier configuré sur le système. Les réglages du clavier viennent d'abord des valeurs `XKB*` de `/etc/vconsole.conf`, puis de `/etc/X11/xorg.conf.d/00-keyboard.conf`, puis de `KEYMAP` dans `/etc/vconsole.conf`, converti avec `/usr/share/systemd/kbd-model-map`. Cela ne se produit que tant que `/etc/argvus/hyprland-argvus-greeter.lua` définit encore `kb_layout = "us"` sans variante. Une autre disposition, ou une variante définie à cet endroit, est conservée. Si rien n'est configuré sur le système, ou si l'application échoue, la disposition reste inchangée et la connexion continue. Pour changer le clavier de connexion, exécutez par exemple `localectl set-x11-keymap br abnt2` ; le nouveau clavier est utilisé au prochain démarrage de l'écran d'accueil.

Le champ du mot de passe affiche une icône de clavier et le nom de la disposition active dans son coin inférieur droit, par exemple `Portuguese (Brazil)`. Lorsque Verr. Maj est activé, l'avertissement « Verr. Maj activé » remplace le nom de la disposition à côté de l'icône. L'indication se met à jour en une demi-seconde environ. Si le compositeur ne signale aucun clavier, rien n'est affiché.

La liste des comptes défile pour garder le compte sélectionné visible lorsque vous naviguez ou redimensionnez le terminal.
