---
title: Localisation
description: Utilisez ARGVUS en anglais ou en portugais.
---

`argvus-i18n` fournit les catalogues partagés, `argvus i18n validate` commande et le QML module `org.argvus.i18n`. ARGVUS bateaux 18 langues d'interface: arabe, bengali, allemand, anglais, espagnol, français, hindi, indonésien, italien, japonais, coréen, portugais brésilien, portugais européen, russe, turc, ourdou, vietnamien et chinois simplifié.

Native ARGVUS applications et composants shell consomment les catalogues partagés. Une chaîne traduite peut donc être utilisée par plus d'un dépôt. Arabe et Urdu utilisent la disposition de droite à gauche dans le support GTK, Quickshell et interfaces terminal.

Utiliser **Control Center → Préférences → Langue et région → Langue** pour sélectionner le ARGVUS langage d'interface. Ceci écrit `ARGVUS_LANGUAGE` à `$XDG_CONFIG_HOME/locale.conf` (normalement `~/.config/locale.conf`). Par exemple, `ARGVUS_LANGUAGE=pt-PT` sélectionne le portugais européen. Portugais brésilien (`pt-BR`) est une option séparée. Le catalogue de langues est installé avec ARGVUS, donc il ne dépend pas de `locale-gen`.

Le panneau de configuration, la barre des tâches, la télémétrie des widgets et le Dock changent de langue immédiatement. Commencez une nouvelle session pour l'appliquer aux composantes de session. Le paramètre distinct **Région locale** écrit `LANG` et contrôle les formats régionaux. Les applications gettext comme Nautilus prennent leur langue de la langue ARGVUS, et non de `LANG`. Il nécessite un système généré local; `/etc/locale.gen` pistes `locale-gen` avec l'autorisation de l'administrateur. La mise en page du clavier, la variante et la console sont des paramètres séparés.

## Lorsque les variables d'environnement remplacent le changement

ARGVUS lire `ARGVUS_LANGUAGE` de l'utilisateur `locale.conf`. Si elle est absente, ils résolvent `LANG` valeur d'un catalogue installé. Les variables locales héritées ne remplacent pas une variable explicite `ARGVUS_LANGUAGE` préférence. Les applications gettext lisent `LANGUAGE`, que la session définit à partir de `ARGVUS_LANGUAGE` (le trait d'union devient un tiret bas). Les autres applications tierces continuent d'utiliser le système régional local.

Inspecter les valeurs efficaces avec:

```sh
systemctl --user show-environment | rg '^(LANG|LC_|ARGVUS)='
locale
printf '%s\n' "$LANG"
localectl status
```

Vérifiez. `~/.config/locale.conf` contient une `ARGVUS_LANGUAGE=<catalog>` valeur. Pour modifier le formatage régional, utilisez **Regional Locale** et sélectionnez un local généré. Après chaque changement de préférence, le panneau de configuration, la barre des tâches, la télémétrie des widgets et le Dock rechargent la langue sur place immédiatement. Lorsque l'une des deux change, le Control Center met aussi à jour l'environnement d'activation et ferme un Nautilus en cours d'exécution, afin que sa prochaine fenêtre s'ouvre dans la nouvelle langue (les fenêtres Nautilus ouvertes se ferment ; rouvrez-le). Hyprland en cours d'exécution est aussi mis à jour : les applications ouvertes depuis le lanceur ou un raccourci clavier utilisent la nouvelle langue ; les autres nécessitent une nouvelle connexion. Les échecs sont seulement journalisés. Les autres applications en cours et les composants de session affichent l'ancienne langue jusqu'à une déconnexion puis une reconnexion. Voir [variables environnementales](/docs/reference/environment-variables/) pour les contrats techniques et la préséance.
