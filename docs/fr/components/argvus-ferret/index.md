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

La saisie revient automatiquement à la ligne et affiche jusqu’à six lignes. Plan mode apparaît à côté des avertissements pendant la planification. Maj+Tab change de mode.

`?` → `Ctrl+T` · `F3` · `PgUp` / `PgDn` · `@path/to/file` · `Alt+M` (`/models`)

Le sélecteur s’ouvre en bas de l’écran. Un point indique le modèle actif. La deuxième colonne affiche les métadonnées GGUF ou les détails Ollama disponibles.

La sortie du shell est repliée sous la commande. Ctrl+T la développe. Les suggestions utilisent AGENTS.md et le dossier de skills du projet.

La conversation affiche le Markdown mis en forme avec une coloration syntaxique pour les blocs de code reconnus. `Ctrl+O` copie le Markdown original avec les délimiteurs et le nom du langage.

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

Les sessions démarrent en Build. Plan lit les fichiers et propose un plan en Markdown.

- Sessions (SQLite) — `$XDG_DATA_HOME/argvus/ferret/history.sqlite3` (`~/.local/share/argvus/ferret/history.sqlite3`).
- Modèles gérés — `$XDG_DATA_HOME/argvus/ferret/models/`.
- Configuration partagée ARGVUS — `~/.config/argvus/config/extensions.json` → `ferret.default_model`, `ferret.model_directory`, `ferret.inference`.

`$XDG_DATA_HOME/argvus/prompt` → `$XDG_DATA_HOME/argvus/ferret`.
