# ARGVUS Hugama

ARGVUS Hugama permet de discuter localement avec des modèles GGUF et Ollama. Installez le paquet facultatif `argvus-ai` pour le rendre accessible dans le lanceur et le menu IA.

```bash
argvus hugama
argvus hugama --workspace /path/to/project
```

```text
/models
```

`Enter` envoyer · `Shift+Enter` saut de ligne · `F2` commandes et avertissements · `?` raccourcis · `← / /resume` conversations.

Chaque lancement ouvre une nouvelle conversation. Utilisez `/sessions` pour en reprendre une. Entrée confirme le changement de dossier et Échap annule.

- Dossier de travail — `/cd ../` · `!pwd`
- Supprimer la conversation — `/sessions` → `Ctrl+D` → `Ctrl+D`
- Historique de saisie — `↑` / `↓`
- Effacer / Quitter — `Ctrl+C` / `Ctrl+C Ctrl+C`
- `.agents/skills/example/SKILL.md` → `$example`

Tapez `/` pour filtrer les commandes et Tab pour compléter. Une commande comme `!pwd` utilise le shell local. Sa sortie (32 Kio au maximum) est conservée dans la conversation et transmise au modèle avec le message suivant. Échap interrompt la commande.

La saisie revient automatiquement à la ligne et affiche jusqu’à six lignes. Plan mode apparaît à côté des avertissements pendant la planification. Maj+Tab change de mode.

`?` → `Ctrl+T` · `F3` · `PgUp` / `PgDn` · `@path/to/file` · `Alt+M` (`/models`)

Le sélecteur s’ouvre en bas de l’écran. Un point indique le modèle actif. La deuxième colonne affiche les métadonnées GGUF ou les détails Ollama disponibles.

La sortie du shell est repliée sous la commande. Ctrl+T la développe. Les suggestions utilisent AGENTS.md et le dossier de skills du projet.
