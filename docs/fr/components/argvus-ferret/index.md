# ARGVUS Ferret

ARGVUS Ferret permet de discuter localement avec des modèles GGUF et Ollama. Installez le paquet facultatif `argvus-ai` pour le rendre accessible dans le lanceur et le menu IA.

```bash
argvus ferret
argvus ferret --workspace /path/to/project
```

```text
/models
```

`Enter` envoyer · `Shift+Enter` saut de ligne · `F2` Avertissements · `?` raccourcis · `← / /resume` conversations.

Chaque lancement ouvre une nouvelle conversation. Utilisez `/sessions` pour en reprendre une. Entrée confirme le changement de dossier et Échap annule.

- Dossier de travail — `/cd ../` · `!pwd`
- Supprimer la conversation — `/sessions` → `Ctrl+D` → `Ctrl+D`
- Historique de saisie — `↑` / `↓`
- Effacer / Quitter — `Ctrl+C` / `Ctrl+C Ctrl+C`
- `.agents/skills/example/SKILL.md` → `$example`

Tapez `/` pour filtrer les commandes et Tab pour compléter. Une commande comme `!pwd` utilise le shell local. Sa sortie (32 Kio au maximum) est conservée dans la conversation et transmise au modèle avec le message suivant. Échap interrompt la commande.

La saisie revient automatiquement à la ligne et affiche jusqu’à six lignes. Le mode actuel (Chat, Plan ou Build) apparaît à côté des avertissements. Maj+Tab passe d’un mode à l’autre, et `/chat`, `/plan` et `/build` en choisissent un.

`?` → `Ctrl+T` · `F3` · `PgUp` / `PgDn` · `@path/to/file` · `Alt+M` (`/models`)

Le sélecteur s’ouvre en bas de l’écran. Un point indique le modèle actif. La deuxième colonne affiche les métadonnées GGUF ou les détails Ollama disponibles.

La sortie du shell est repliée sous la commande. Ctrl+T la développe. Les suggestions utilisent AGENTS.md et le dossier de skills du projet.

La conversation affiche le Markdown mis en forme avec une coloration syntaxique pour les blocs de code reconnus. Les délimiteurs de blocs et les marques de titre restent visibles. `Ctrl+O` copie le Markdown original avec les délimiteurs et le nom du langage.

Plan permet de consulter les fichiers. F6 lance la réalisation en mode Build, qui peut créer et modifier des fichiers. Ctrl+T affiche les résultats.

Supprimer le fichier / Écraser le fichier modifié → `F6` Autoriser · `F7` Refuser.

`/sessions` · Détails de session · ↑/↓ · Enter · Esc · n · Ctrl+D ×2.

`F2` — Avertissements. k Conserver · Esc Ignorer · Ctrl+O Copier.

`/permissions` — Autorisations

- **Demander** — Confirmer les accès réseau et externes.
- **Automatique** — Autoriser une requête réseau prédéfinie.
- **Accès complet** — Exécuter les outils Build sans confirmation.
- **Lecture seule** — Confirmer les modifications de fichiers.

Les modifications de fichiers affichent uniquement l’opération et le chemin du fichier.

## Sessions et paramètres

Les nouvelles conversations démarrent en Chat, qui envoie uniquement vos messages et les valeurs que vous avez définies, comme `llama-cli` et `ollama run` : ni outils ni instructions de Ferret. Plan lit les fichiers et propose un plan en Markdown, et Build peut modifier des fichiers. Chaque conversation conserve son mode ; les conversations plus anciennes s’ouvrent en Chat. `/regen` refait la dernière réponse et `/clear` démarre une nouvelle conversation.

- Sessions (SQLite) — `$XDG_DATA_HOME/argvus/ferret/history.sqlite3` (`~/.local/share/argvus/ferret/history.sqlite3`).
- Modèles gérés — `$XDG_DATA_HOME/argvus/ferret/models/`.
- Configuration partagée ARGVUS — `~/.config/argvus/config/extensions.json` → `ferret.default_model`, `ferret.model_directory`, `ferret.inference`, `ferret.models`.

`$XDG_DATA_HOME/argvus/prompt` → `$XDG_DATA_HOME/argvus/ferret`.

## Paramètres d’inférence

`Alt+S`, `/settings` ou `/set` sans argument ouvre l’écran des paramètres. Les valeurs non définies utilisent les réglages par défaut du modèle et du runtime, comme avec `llama-cli` et `ollama run`. Ferret fixe seulement le contexte, de 4096 jetons par défaut.

- `/set -c=2048 -t=4 -ngl=4 --temp=0.7` définit des valeurs avec les options de llama.cpp ou des noms longs comme `context=2048`. `/set reset --temp` et `/set reset all` les effacent. Avec un modèle Ollama, `-c`, `-t` et `-ngl` définissent `num_ctx`, `num_thread` et `num_gpu`.
- L’écran affiche chaque valeur, son option et sa provenance. `Tab` alterne entre les valeurs globales et celles du modèle actuel. `Ctrl+S` enregistre et `Ctrl+O` copie la commande `llama-server` équivalente ou les options Ollama.
- Modifier une valeur de lancement redémarre `llama-server` au message suivant. `extra_args` transmet d’autres options de `llama-server`, sauf celles qui ouvrent le réseau ou remplacent le modèle.
- Après chaque réponse, la ligne d’état affiche `[ Prompt: … t/s | Generation: … t/s ]` et le contexte utilisé.
- La forme positionnelle `/set Vulkan0 3 4 2048 0.7 512 0.95 40 1.1 -` fonctionne encore mais est obsolète. Les paramètres enregistrés sont convertis au démarrage suivant et les valeurs par défaut ne sont plus envoyées.
