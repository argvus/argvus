# ARGVUS Ferret

Lorsqu’ARGVUS Ferret est disponible dans `argvus-ai`, il apparaît en premier dans le menu des agents IA.

ARGVUS Ferret est une application de conversation en terminal pour les modèles de langage locaux. Elle exécute les modèles GGUF avec llama.cpp et les modèles installés dans Ollama. L’inférence reste sur votre ordinateur : Ferret communique avec les runtimes uniquement par l’interface de bouclage et refuse les modèles cloud d’Ollama.

```bash
argvus ferret
argvus ferret --workspace /path/to/project
argvus ferret --help
argvus ferret -p "Relis les modifications non commitées" --agent reviewer --permission read-only
```

`--workspace` ouvre Ferret avec un dossier de projet que Plan et Build peuvent lire et modifier. Lancé hors d’un terminal, par exemple depuis le lanceur, Ferret s’ouvre dans une fenêtre de terminal.

## Paquets

| Paquet | Obligatoire | Fournit |
|---|---|---|
| `argvus` | Oui | La commande `argvus ferret`. Dépend de `llama-cpp`, `ollama` 0.40 ou plus récent et `bubblewrap`. |
| `argvus-ai` | Oui | Active Ferret et l’ajoute au lanceur et au menu IA. Sans lui, `argvus ferret` s’arrête et indique comment l’installer. |
| `llama-cpp` | Oui | `llama-server`, qui exécute les modèles GGUF, et `llama-cli`. |
| `ggml` | Oui | La bibliothèque de tenseurs de llama.cpp avec son backend CPU. Installée avec `llama-cpp`. |
| `ollama` | Oui | Le runtime Ollama et la commande `ollama`. |
| `bubblewrap` | Oui | Le bac à sable des commandes exécutées par Build. |

```bash
sudo pacman -S --needed argvus-ai llama-cpp ollama
```

Sans backend GPU, les deux runtimes fonctionnent sur le processeur. La désinstallation de `argvus-ai` conserve vos conversations et vos modèles.

## Accélération GPU

### llama.cpp avec Vulkan

Vulkan fonctionne avec les GPU AMD, Intel et NVIDIA. Installez le backend Vulkan de llama.cpp, le chargeur Vulkan et le pilote de votre GPU.

| Paquet | Rôle |
|---|---|
| `ggml-vulkan` | Backend Vulkan de llama.cpp. Dépend de `ggml` et `vulkan-icd-loader`. |
| `vulkan-icd-loader` | Chargeur Vulkan. Il trouve les pilotes Vulkan installés. |
| `vulkan-radeon` | Pilote Vulkan pour les GPU AMD. |
| `vulkan-intel` | Pilote Vulkan pour les GPU Intel. |
| `nvidia-utils` | Pilote Vulkan pour les GPU NVIDIA avec le pilote propriétaire. |
| `vulkan-nouveau` | Pilote Vulkan pour les GPU NVIDIA avec le pilote libre Nouveau. |
| `vulkan-tools` | Facultatif. Fournit `vulkaninfo` pour vérifier le pilote. |

```bash
sudo pacman -S --needed ggml-vulkan vulkan-icd-loader vulkan-radeon   # AMD
sudo pacman -S --needed ggml-vulkan vulkan-icd-loader vulkan-intel    # Intel
sudo pacman -S --needed ggml-vulkan vulkan-icd-loader nvidia-utils    # NVIDIA
```

Vérifiez que le GPU est visible :

```bash
vulkaninfo --summary
llama-server --list-devices
```

```text
Available devices:
  Vulkan0: NVIDIA GeForce GTX 750 Ti (2294 MiB, 1030 MiB free)
```

Dans Ferret, `/devices` affiche la même liste, les versions de llama.cpp et d’Ollama et la mémoire du système. Choisissez le périphérique et le nombre de couches du modèle qui y sont placées :

```text
/set --device=Vulkan0 -ngl=all
```

Si le modèle ne tient pas dans la mémoire vidéo, utilisez moins de couches, par exemple `-ngl=20`. Les couches restantes s’exécutent sur le processeur. `--device=none` utilise uniquement le processeur. Sans périphérique défini, llama.cpp en choisit un ; si `llama-server` ne démarre pas dans ce cas, Ferret propose `--device=none` ou un périphérique précis.

`ggml` indique d’autres backends facultatifs : `ggml-cuda` (NVIDIA CUDA), `ggml-hip` (AMD ROCm), `ggml-blas` (BLAS sur le processeur) et `ggml-openvino` (OpenVINO).

### Ollama

`ollama-vulkan` ajoute l’accélération Vulkan à Ollama. Il dépend de `ollama` et `vulkan-icd-loader` et utilise les mêmes pilotes que ci-dessus. Arch Linux fournit aussi `ollama-cuda` pour NVIDIA CUDA et `ollama-rocm` pour AMD ROCm.

```bash
sudo pacman -S --needed ollama-vulkan
```

Ferret utilise le service Ollama à l’adresse `127.0.0.1:11434`. S’il ne tourne pas, Ferret lance `ollama serve` avec les modèles cloud désactivés et un seul modèle chargé à la fois, puis l’arrête en quittant. Pour garder Ollama actif, activez son service avec `sudo systemctl enable --now ollama`. Ollama choisit le nombre de couches placées sur le GPU ; `/set -ngl=N` définit `num_gpu` pour les modèles Ollama.

### Exemple : GTX 750 Ti

Avec une GTX 750 Ti (2 Gio) et Qwen2.5 3B Q4_K_M, utilisez `Vulkan0`, 3 couches GPU, 4 threads, un contexte de 2048 et une température de 0,7 :

```text
/set --device=Vulkan0 -ngl=3 -t=4 -c=2048 --temp=0.7
```

Les mêmes valeurs dans llama.cpp donnent `llama-cli -m model.gguf --device Vulkan0 -ngl 3 -t 4 -c 2048 --temp 0.7`. Avec les mêmes valeurs, la vitesse affichée par Ferret correspond à celle de `llama-cli`.

## Obtenir des modèles

Téléchargez un modèle GGUF depuis Hugging Face avec llama.cpp. L’option `-hf` télécharge le dépôt et la quantification dans le cache de llama.cpp lors de la première utilisation :

```bash
llama-cli -hf bartowski/Qwen2.5-1.5B-Instruct-GGUF:Q4_K_M
```

Téléchargez un modèle Ollama :

```bash
ollama pull qwen2.5-coder:1.5b
```

`/model` ou `Alt+M` ouvre le sélecteur de modèles. Il affiche :

- les fichiers GGUF du dossier des modèles, par défaut `$XDG_DATA_HOME/argvus/ferret/models/` (modifiable avec `/storage`) ;
- les fichiers GGUF de `~/.cache/huggingface/hub`, `~/.cache/llama.cpp` et `$HF_HUB_CACHE` ou `$HF_HOME/hub` ;
- les fichiers GGUF ajoutés avec `/import` ;
- les modèles d’un Ollama en cours d’exécution.

Un modèle GGUF découpé apparaît une seule fois, par sa première partie, et seulement quand toutes les parties sont présentes. Un point indique le modèle actif. La deuxième colonne affiche la description GGUF ou les détails Ollama. Tapez pour filtrer ; Entrée sélectionne et Échap ferme. Vous pouvez aussi saisir le chemin absolu d’un GGUF ou le nom d’un modèle Ollama. Ferret n’utilise que des modèles Ollama locaux : les noms qui finissent par `:cloud` ou `-cloud` sont refusés.

## Modes

| Mode | Comportement |
|---|---|
| Chat | Par défaut. Envoie uniquement vos messages et les valeurs que vous avez définies, comme `llama-cli` et `ollama run` : ni outils ni instructions de Ferret. |
| Plan | Liste, recherche et lit les fichiers du projet et répond avec un plan en Markdown. Les commandes `!` sont bloquées. |
| Build | Crée et modifie des fichiers et exécute des commandes selon le niveau d’autorisation. |

Le pied de page affiche le mode actuel. Maj+Tab passe d’un mode à l’autre, et `/chat`, `/plan` et `/build` en choisissent un. Chaque conversation conserve son mode ; les conversations plus anciennes s’ouvrent en Chat. Après un plan, F6 le réalise en Build et F7 poursuit la planification. En Plan et Build, c’est un agent qui répond, décrit dans Agents.

Au premier tour Plan ou Build avec un modèle dans une session, Ferret vérifie la taille du modèle : le nombre de paramètres des métadonnées GGUF (`general.parameter_count` ou `general.size_label`), la taille des paramètres indiquée par Ollama, ou une taille dans le nom du modèle, comme `3B`. Un modèle de moins de 7 milliards de paramètres affiche un avertissement, une fois par modèle et par session, indiquant qu’il peut échouer avec les outils de fichiers de Plan et Build et que le mode Chat (Shift+Tab ou `/chat`) lui convient le mieux. Plan et Build restent disponibles. En mode sans interface, l’avertissement va sur la sortie d’erreur standard, comme les autres avertissements.

### Outils

Le modèle travaille sur le projet avec ces outils. Plan dispose des quatre premiers et de `delegate`.

| Outil | Rôle |
|---|---|
| `read` | Lit un fichier texte en lignes numérotées, 400 à la fois ; le modèle demande les suivantes avec `offset` et `limit`. |
| `grep` | Cherche une expression régulière dans le projet, un dossier ou un fichier et renvoie `chemin:ligne: texte`, jusqu’à 200 résultats. |
| `glob` | Trouve des fichiers par motif de chemin, comme `src/**/*.rs`. |
| `list` | Affiche un dossier sous forme d’arbre, sur trois niveaux au plus. |
| `edit` | Remplace un texte exact dans un fichier. Le modèle n’a pas besoin de lire le fichier au préalable. Le texte doit apparaître une seule fois, sauf si le modèle demande de remplacer toutes les occurrences. Un fichier modifié depuis sa lecture par le modèle est refusé. Un fichier vide est rempli lorsque le modèle transmet un `old_string` vide. |
| `write` | Crée un fichier et les dossiers manquants, ou remplace entièrement un fichier que le modèle a lu ou écrit. Un fichier existant et vide est écrit directement. Un fichier existant que le modèle n’a pas lu est refusé : s’il fait jusqu’à 2 KiB, son contenu est renvoyé au modèle et répéter l’appel le remplace ; un fichier plus long doit d’abord être lu. |
| `delete` | Supprime un fichier. |
| `shell` | Exécute une commande, comme décrit dans Autorisations. |
| `delegate` | Confie une tâche à un autre agent, comme décrit dans Agents. |

Les fichiers que Ferret a créés ou modifiés avec `write` ou `edit` lors des tours précédents de la même conversation comptent comme lus tant qu’ils ne changent pas sur le disque ; le modèle peut donc les modifier sans les relire. Un `edit` sur un fichier que le modèle n’a pas lu ne rend pas le fichier entier « lu ».

`grep` et `glob` ignorent les fichiers exclus par `.gitignore` et `.ignore` ainsi que les fichiers binaires. Aucun outil ne suit les liens symboliques ni n’entre dans `.git` ; `list`, `grep` et `glob` ignorent aussi `target` et `node_modules`. Le modèle reçoit au plus 16 Kio de chaque résultat.

### Outils ARGVUS et MCP

Quand `/usr/bin/argvus` est installé, le modèle dispose aussi de ces outils :

| Outil | Ce qu’il fait | Plan |
|---|---|---|
| `argvus__theme_list` | Liste les thèmes de bureau installés (`argvus theme list`). | Oui |
| `argvus__theme_check` | Vérifie un dossier de thème du projet (`argvus theme check`). | Oui |
| `argvus__diagnostics` | Vérifie les fichiers des paquets, les services en échec, la session et les erreurs de configuration de Hyprland (`argvus update verify`). | Oui |
| `argvus__theme_apply` | Applique un thème installé (`argvus theme apply`). | Non |

Les outils des serveurs MCP s’appellent `mcp__SERVEUR__OUTIL`. Les serveurs se configurent uniquement dans vos paramètres ARGVUS, sous `ferret.mcp` dans `~/.config/argvus/config/extensions.json` ; un projet ne peut pas en ajouter :

```json
{
  "ferret": {
    "mcp": {
      "files": { "command": "mcp-server-filesystem", "args": ["/home/me/notes"], "env": {}, "enabled": true }
    }
  }
}
```

Ferret démarre les serveurs activés au premier tour Plan ou Build et communique avec eux par l’entrée et la sortie standard. Le nom d’un serveur peut contenir des lettres, des chiffres et `-`. Quand la configuration change, les serveurs redémarrent ; un serveur qui ne démarre pas est signalé par un avertissement et laissé de côté. Les outils que le serveur marque en lecture seule s’exécutent sans confirmation, y compris en Plan. Les autres outils MCP et `argvus__theme_apply` agissent hors du bac à sable : ils ne sont disponibles qu’en Build et demandent une confirmation, sauf si l’autorisation est Accès complet.

Dans le champ `tools` d’un agent du projet, un nom terminé par `__`, comme `mcp__files__` ou `argvus__`, autorise tous les outils qui commencent ainsi.

### Hooks du projet

Dans un projet avec `AGENTS.md`, `.agents/hooks.json` liste des commandes exécutées autour des appels d’outils :

```json
{
  "post_edit": ["cargo fmt -- {path}"],
  "pre_shell": ["./scripts/check-command {command}"]
}
```

- Les commandes de `post_edit` s’exécutent après qu’`edit`, `write` ou `delete` a modifié un fichier du projet ; `{path}` est le fichier. Le modèle lit si chaque hook a réussi, et la sortie d’un hook en échec.
- Les commandes de `pre_shell` s’exécutent avant chaque appel à `shell` ; `{command}` est la commande. Un hook en échec bloque l’appel, et le modèle lit sa sortie.

Les valeurs sont mises entre guillemets pour le shell. Les hooks s’exécutent comme les appels à `shell` : dans le bac à sable, avec la même autorisation et les mêmes approbations ; leur approbation affiche `hook`. Un fichier invalide est ignoré avec un avertissement.

## Agents

Un agent est un ensemble d’instructions avec ses propres outils et limites. Par défaut, `planner` répond en Plan et `coder` en Build, et F6 réalise toujours un plan avec `coder`. Chat n’utilise aucun agent.

| Agent | Mode | Outils | Rôle |
|---|---|---|---|
| `planner` | Plan | tous | Écrit un plan de mise en œuvre par étapes, avec les fichiers que chaque étape modifie. |
| `coder` | Build | tous | Réalise les modifications et les vérifie avec les tests du projet. |
| `explorer` | Plan | `read`, `grep`, `glob`, `list` | Indique où et comment une chose est faite dans le code, en citant `chemin:ligne`. |
| `reviewer` | Build, Lecture seule | `read`, `grep`, `glob`, `list`, `shell` | Relit les modifications Git non validées à la recherche de bogues, de risques de sécurité et d’écarts à `AGENTS.md`. |
| `packager` | Build | tous | Maintient l’empaquetage Arch Linux : `PKGBUILD`, `.SRCINFO`, `makepkg` et `namcap`. |
| `committer` | Build, Lecture seule | `read`, `grep`, `glob`, `list`, `shell` | Écrit un message Conventional Commit pour les modifications indexées, sans valider. |

Seul `planner` répond par un plan pour F6 et F7. `reviewer` et `committer` demandent confirmation avant chaque commande Git absente de `shell_allow`, par exemple `git diff` et `git status`.

- `/agent NOM` fait répondre l’agent aux tours Plan et Build suivants et choisit son mode. La conversation le conserve et le pied de page l’affiche à côté du mode. `/agent` sans nom revient à `planner` et `coder`.
- `/agents` liste les agents avec leur origine et leur description, marque l’agent actuel et affiche les fichiers du projet inutilisables.
- `#NOM tâche` envoie un message à un agent. Le modèle reçoit seulement la tâche, et le tour utilise le mode de l’agent ou celui de la conversation (Plan en Chat). `#` au début du prompt propose les agents. Si NOM n’est pas un agent, le message part tel qu’il a été écrit.

### Agents du projet

Dans un projet avec `AGENTS.md`, le fichier `.agents/agents/NOM.md` ajoute un agent ou remplace l’agent intégré du même nom. Ferret le lit seulement dans le projet, sans suivre les liens symboliques, jusqu’à 32 Kio.

```markdown
---
name: docs
description: Updates the documentation of a change
tools: [read, grep, glob, list, edit, write]
mode: build
permission: ask
model: qwen2.5-coder:7b
max_steps: 24
temperature: 0.3
---
You update the Markdown pages under docs/.
```

| Champ | Valeurs |
|---|---|
| `name` | Obligatoire. Le nom du fichier sans `.md` : lettres, chiffres, `-` et `_`, 64 caractères au plus. |
| `description` | Obligatoire. Une ligne ; le modèle la lit pour choisir à qui déléguer. |
| `tools` | Noms d’outils, y compris `delegate`, sous la forme `[a, b]`, en lignes commençant par `- ` ou séparés par des virgules. Sans lui, tous les outils du mode. |
| `mode` | `plan` ou `build`. |
| `permission` | `ask`, `auto`, `full` ou `read_only`. |
| `model` | Nom d’un modèle Ollama ou chemin absolu d’un GGUF. Sans lui, le modèle de la conversation. |
| `max_steps` | 1 à 1024. |
| `temperature` | 0 à 5. |

Le texte après le frontmatter constitue les instructions de l’agent et ne peut pas être vide. Les autres champs sont ignorés. Un agent n’obtient jamais plus que ce que la session permet : un agent `plan` ne modifie jamais de fichiers, un tour Plan reste en lecture seule et `permission` peut seulement rendre plus strict le niveau de `/permissions`. Quand un agent utilise un autre modèle, Ferret affiche un avertissement et charge ce modèle pour son tour.

### Délégation

Avec `delegate`, un agent confie une tâche autonome à un autre agent. L’agent délégué démarre sans la conversation : il reçoit seulement ses instructions et la tâche. Il s’exécute dans les limites du tour appelant et de son propre fichier, et ne peut pas déléguer à son tour. Ses étapes s’affichent sous l’appel, les trois dernières sauf si Ctrl+T les déplie, et ses demandes d’approbation commencent par son nom. L’appelant reçoit sa réponse finale, jusqu’à 2 Kio, et les fichiers modifiés avec `edit`, `write` et `delete` ; les fichiers modifiés par des commandes ne sont pas listés.

## Clavier

| Touche | Action |
|---|---|
| Entrée | Envoyer |
| Maj+Entrée, Alt+Entrée, Ctrl+J | Nouvelle ligne |
| ↑ / ↓ | Prompts envoyés, de toutes les conversations ; ↓ après le plus récent restaure votre brouillon |
| Début / Ctrl+A, Fin / Ctrl+E | Début ou fin de ligne |
| Maj+Tab | Chat / Plan / Build |
| Alt+M | Sélecteur de modèles |
| Alt+S | Paramètres d’inférence |
| ← | Centre des fils : filtrer par statut avec Tab, grouper par projet avec g. Ouvrir, créer ou supprimer attend la fin d’une réponse en cours |
| F2 | Avertissements : k conserver · Échap ignorer · Ctrl+O copier |
| F3 | Rechercher du texte |
| Ctrl+T | Déplier la sortie des commandes, des outils et le raisonnement |
| PgPréc / PgSuiv | Faire défiler la conversation |
| Ctrl+O | Copier la dernière réponse en Markdown |
| y / n / a / s | Lors de l’approbation d’un outil : autoriser, refuser avec un motif facultatif, toujours autoriser cet outil, arrêter le tour |
| F6 / F7 | Autoriser ou refuser un plan ou une opération sur un fichier |
| Échap | Interrompre la réponse ou la commande |
| Ctrl+C / Ctrl+C Ctrl+C | Vider la saisie / quitter |
| Ctrl+D × 2 | Supprimer la conversation |
| ? | Raccourcis clavier |

La saisie revient à la ligne et s’agrandit jusqu’à six lignes. Tapez `/` pour filtrer les commandes et Tab pour compléter. La conversation affiche le Markdown mis en forme avec coloration syntaxique ; les délimiteurs de blocs et les marques de titre restent visibles. Ctrl+O copie le Markdown original avec les délimiteurs et le nom du langage.

## Commandes

| Commande | Action |
|---|---|
| `/chat`, `/plan`, `/build` | Choisir le mode. |
| `/agent [NOM]`, `/agents` | Choisit ou liste les agents, comme décrit dans Agents. |
| `/new`, `/clear` | Démarrer une nouvelle conversation en Chat. |
| `/sessions`, `/resume` | Ouvre le centre des fils : Tab/Maj+Tab filtrer · g grouper · ↑/↓ · Entrée · Échap · n nouvelle · Ctrl+D ×2 supprimer. |
| `/rename TITRE` | Renommer la conversation. |
| `/delete confirm` | Supprimer la conversation. |
| `/export FICHIER` | Enregistrer la conversation en Markdown dans le dossier de travail. Le fichier ne doit pas exister. |
| `/retry`, `/regen` | Générer à nouveau la dernière réponse. |
| `/edit TEXTE` | Remplacer votre dernier message et générer à nouveau. |
| `/system TEXTE` | Définir le message système de la conversation. |
| `/compact` | Résumer les anciens tours avec le modèle actuel, comme décrit dans Vitesse et contexte. |
| `/undo` | Restaurer les fichiers modifiés par le dernier tour Build et retirer ce tour, comme décrit dans Checkpoints. |
| `/bench` | Mesurer la vitesse du modèle actuel, comme décrit dans Benchmark. |
| `/model`, `/gguf` | Ouvrir le sélecteur de modèles et son panneau de niveau de raisonnement ; `/gguf` n’affiche que les fichiers GGUF. |
| `/default MODÈLE` | Enregistrer le modèle par défaut. |
| `/import CHEMIN` | Ajouter au sélecteur un fichier GGUF par son chemin absolu. |
| `/forget CHEMIN` | Retirer du sélecteur un GGUF importé. Le fichier est conservé. |
| `/inspect CHEMIN` | Afficher les métadonnées d’un fichier GGUF. |
| `/storage DOSSIER` | Changer le dossier des modèles (chemin absolu). |
| `/devices` | Afficher les versions des runtimes, les périphériques de llama.cpp et la mémoire. |
| `/set`, `/settings` | Paramètres d’inférence, décrits plus bas. |
| `/permissions` | Choisir le niveau d’autorisation de Build. |
| `/cd [DOSSIER]` | Afficher ou changer le dossier de travail. |
| `/workspace DOSSIER` | Ouvrir un dossier de projet dans une nouvelle conversation. |
| `/read CHEMIN` | Afficher un fichier du projet, jusqu’à 32 Kio. |

Autres saisies :

- `!commande` exécute une commande du shell dans le dossier de travail, par exemple `!pwd`. Sa sortie, jusqu’à 32 Kio, est repliée sous la commande, conservée dans la conversation et envoyée avec votre message suivant. Échap l’interrompt. Indisponible en Plan.
- `@path/to/file` joint un fichier du projet au message.
- `#explorer tâche` envoie le message à un agent.
- `$example` utilise la skill `.agents/skills/example/SKILL.md`. Les suggestions proviennent de `AGENTS.md` et du dossier de skills du projet.

Chaque lancement ouvre une nouvelle conversation. En reprenant une conversation d’un autre dossier, Entrée passe dans son dossier et Échap annule.

### Checkpoints

Avant chaque tour Build, Ferret enregistre les fichiers du projet, puis les enregistre de nouveau après le tour. `/undo` restaure les fichiers modifiés par le tour le plus récent qui a encore un checkpoint et retire ce tour et les messages suivants de la conversation. Répéter `/undo` remonte d’un tour de plus. Un fichier modifié après le tour, par exemple dans votre éditeur, est conservé et listé. Ferret garde les 20 derniers checkpoints de chaque conversation.

Dans un dépôt Git, les checkpoints sont des commits sous `refs/ferret/` créés avec un index séparé : votre index, vos branches et votre stash ne changent pas. Dans les autres dossiers, Ferret copie jusqu’à 2000 fichiers et 64 Mio dans `$XDG_STATE_HOME/argvus/ferret/checkpoints/`, en ignorant `.git`, `target` et `node_modules`. Les fichiers modifiés par des commandes hors du projet ne sont pas restaurés.

### Benchmark

`/bench` envoie le même prompt au modèle actuel, génère 128 tokens avec une température de 0 et la graine 1, et affiche la vitesse du prompt et de la génération. Chaque exécution est enregistrée avec les paramètres de lancement du modèle, et le résultat montre les cinq dernières exécutions du même modèle avec l’écart de vitesse, pour comparer des valeurs de `/set`.

## Mode headless

`-p TÂCHE` exécute un tour sans l’interface, pour les scripts et les Makefiles :

```bash
argvus ferret -p "Relis les modifications non commitées" --agent reviewer --permission read-only
git diff | argvus ferret -p - --mode plan
```

| Option | Valeurs |
|---|---|
| `-p`, `--prompt` | La tâche. `-` la lit sur l’entrée standard. |
| `--agent` | Le nom d’un agent. |
| `--mode` | `chat`, `plan` ou `build`. Par défaut : `build`. |
| `--permission` | `ask`, `auto`, `full` ou `read-only`. Par défaut : `ask`. |
| `--model` | Un modèle Ollama ou un chemin GGUF absolu. Par défaut : le modèle par défaut enregistré. |
| `--workspace` | Le dossier du projet. Par défaut : le dossier courant. |

La réponse va sur la sortie standard ; les appels d’outils, les étapes des agents délégués et les avertissements vont sur la sortie d’erreur. Personne ne peut approuver un appel : les appels qui demanderaient une confirmation sont refusés et le modèle en apprend la raison ; choisissez avec `--permission` ce dont la tâche a besoin. La conversation n’est pas enregistrée. Le code de sortie est 0 quand le tour se termine par une réponse, 1 quand il s’arrête ou échoue et 2 pour des options invalides ou un modèle manquant.

## Paramètres d’inférence

Les valeurs non définies utilisent les réglages par défaut du modèle et du runtime, comme avec `llama-cli` et `ollama run`, et ne sont pas envoyées. Ferret fixe seulement le contexte : 4096 jetons en Chat et 8192 en Plan et Build, sauf si vous choisissez une autre valeur.

### La commande /set

```text
/set --temp=0.7 -c=4096            définir des valeurs avec les options de llama.cpp
/set temperature=0.7 context=4096  ou avec les noms des paramètres
/set reset --temp                  effacer une valeur
/set reset all                     effacer toutes les valeurs globales
/set                               ouvrir l’écran des paramètres
```

Chaque valeur demande `=`, et une ligne peut en définir plusieurs. `/set` modifie les valeurs globales puis affiche la commande équivalente. Avec un modèle Ollama, `-c`, `-t`, `-ngl` et `-b` définissent `num_ctx`, `num_thread`, `num_gpu` et `num_batch`. `extra_args` prend le reste de la ligne, par exemple `/set extra_args=--no-warmup --mlock`.

La forme positionnelle `/set Vulkan0 3 4 2048 0.7 512 0.95 40 1.1 -` fonctionne encore mais est obsolète.

### Écran des paramètres

`Alt+S`, `/settings` ou `/set` sans argument ouvre l’écran des paramètres. Chaque ligne affiche la valeur, son option et sa provenance : défaut du modèle, défaut de Ferret, global ou ce modèle. Les lignes que le runtime actuel n’utilise pas sont estompées. Le bas de l’écran affiche la commande équivalente.

| Touche | Action |
|---|---|
| ↑ / ↓, PgPréc / PgSuiv, Début / Fin | Se déplacer |
| Entrée | Modifier la valeur ; Entrée applique, Échap annule et une valeur vide l’efface |
| ← / → | Choisir parmi les valeurs permises ou les périphériques détectés |
| Suppr, Retour arrière | Effacer la valeur |
| Tab | Basculer entre les valeurs globales et celles du modèle actuel |
| Ctrl+S | Enregistrer |
| Ctrl+O | Copier la commande `llama-server` équivalente ou les options Ollama |
| Échap | Fermer ; s’il reste des modifications, Entrée les abandonne et toute autre touche reprend l’édition |

Les valeurs d’un modèle remplacent les valeurs globales pour ce modèle uniquement. Les modèles GGUF sont identifiés par leur chemin et les modèles Ollama par leur nom.

### Paramètres de lancement (llama.cpp)

Ce sont des options de `llama-server`. Une modification redémarre `llama-server` au message suivant.

| Paramètre | Options | Valeurs | Signification |
|---|---|---|---|
| `device` | `--device`, `-dev` | `none` ou des noms séparés par des virgules, comme `Vulkan0` | Périphériques utilisés pour l’inférence. `none` utilise uniquement le processeur. |
| `gpu_layers` | `-ngl`, `--gpu-layers`, `--n-gpu-layers` | nombre, `auto`, `all` | Couches du modèle placées sur le GPU. |
| `threads` | `-t`, `--threads` | 1 ou plus | Threads du processeur pour la génération. |
| `threads_batch` | `-tb`, `--threads-batch` | 1 ou plus | Threads du processeur pour la lecture du prompt. |
| `context` | `-c`, `--ctx-size` | 256 à 4194304 | Taille du contexte en jetons. Défaut : 4096 en Chat, 8192 en Plan et Build. |
| `batch` | `-b`, `--batch-size` | 1 ou plus | Taille logique du lot à la lecture du prompt. |
| `ubatch` | `-ub`, `--ubatch-size` | 1 ou plus | Taille physique du lot. |
| `flash_attn` | `-fa`, `--flash-attn` | `on`, `off`, `auto` | Flash attention. |
| `cache_type_k` | `-ctk`, `--cache-type-k` | `f32`, `f16`, `bf16`, `f8_e4m3`, `q8_0`, `q4_0`, `q4_1`, `iq4_nl`, `q5_0`, `q5_1` | Type de données du cache K. Les types quantifiés utilisent moins de mémoire. |
| `cache_type_v` | `-ctv`, `--cache-type-v` | comme `cache_type_k` | Type de données du cache V. |
| `load_mode` | `-lm`, `--load-mode` | `auto`, `none`, `mmap`, `mlock`, `mmap+mlock`, `dio` | Manière de charger le fichier du modèle en mémoire. |
| `extra_args` | — | arguments de `llama-server` | Autres options de `llama-server`. |

### Paramètres d’échantillonnage (llama.cpp et Ollama)

Ces valeurs accompagnent chaque requête et s’appliquent dès le message suivant, sans redémarrage.

| Paramètre | Options | Valeurs | Signification |
|---|---|---|---|
| `temperature` | `--temp`, `--temperature` | 0 à 5 | Part d’aléatoire de la réponse. Les petites valeurs sont plus prévisibles. |
| `top_k` | `--top-k` | 0 à 100000 | Choisir seulement parmi les k jetons les plus probables. 0 le désactive. |
| `top_p` | `--top-p` | 0 à 1 | Choisir parmi les jetons les plus probables jusqu’à cette probabilité cumulée. |
| `min_p` | `--min-p` | 0 à 1 | Écarter les jetons moins probables que cette fraction du jeton le plus probable. |
| `typical_p` | `--typical`, `--typical-p` | 0 à 1 | Échantillonnage localement typique. 1 le désactive. |
| `repeat_penalty` | `--repeat-penalty` | 0 à 5 | Pénalité des jetons répétés. 1 la désactive. |
| `repeat_last_n` | `--repeat-last-n` | -1 ou plus | Jetons récents examinés pour les répétitions. -1 utilise tout le contexte. |
| `presence_penalty` | `--presence-penalty` | -2 à 2 | Pénalité des jetons déjà apparus. |
| `frequency_penalty` | `--frequency-penalty` | -2 à 2 | Pénalité qui augmente avec la fréquence d’un jeton. |
| `seed` | `-s`, `--seed` | 0 à 4294967295 | Graine aléatoire. La même graine et les mêmes valeurs reproduisent la réponse. |
| `max_tokens` | `-n`, `--n-predict`, `--predict` | 1 ou plus, inférieur au contexte | Longueur maximale de la réponse. Envoyé à Ollama sous le nom `num_predict`. |

### Paramètres Ollama

| Paramètre | Options | Valeurs | Signification |
|---|---|---|---|
| `num_ctx` | `-c` avec un modèle Ollama | 256 à 4194304 | Taille du contexte. Défaut : 4096 en Chat, 8192 en Plan et Build. |
| `num_gpu` | `-ngl` avec un modèle Ollama | -1 ou plus | Couches placées sur le GPU. |
| `num_thread` | `-t` avec un modèle Ollama | 1 ou plus | Threads du processeur. |
| `num_batch` | `-b` avec un modèle Ollama | 1 ou plus | Taille du lot à la lecture du prompt. |
| `keep_alive` | — | durée comme `5m`, `1h`, `0` ou `-1` | Durée pendant laquelle Ollama garde le modèle chargé. `-1` le garde chargé. |

### Paramètres de l’agent (Plan et Build)

| Paramètre | Options | Valeurs | Signification |
|---|---|---|---|
| `max_steps` | — | 1 à 1024 | Étapes du modèle autorisées pour un tour Plan ou Build. Par défaut : 16. |

Un tour s’arrête aussi quand le modèle demande le même appel d’outil, avec les mêmes arguments, pour la troisième fois.

### Paramètres du shell (Build)

Ces valeurs sont globales : un modèle ne peut pas les remplacer.

| Paramètre | Options | Valeurs | Signification |
|---|---|---|---|
| `shell_allow` | — | commandes séparées par des virgules, comme `cargo check, cargo test, git status, git diff` | Commandes exécutées dans le bac à sable sans confirmation : en Automatique même avec le réseau, en Lecture seule même si les commandes demandent normalement. Une commande correspond quand ses premiers mots forment une entrée et qu’elle ne contient ni `;`, `&`, `\|`, `>`, `<`, accent grave ni `$(`. Vide par défaut. |
| `ro_binds` | — | dossiers séparés par des virgules, comme `~/.cargo/bin, ~/.rustup` | Dossiers montés en lecture seule dans le bac à sable, au même chemin. `~/` désigne votre dossier personnel. Leurs dossiers `bin` passent en tête du `PATH`. |

Dans `/set`, une liste prend les mots suivants jusqu’au paramètre suivant, par exemple `/set shell_allow=cargo check, cargo test`.

### Arguments gérés par Ferret

Ferret lance toujours `llama-server` avec le modèle, `--host 127.0.0.1`, un port libre, une clé d’API aléatoire, `--offline`, `--no-webui`, `--jinja`, `--parallel 1` et `--no-context-shift`. `extra_args` refuse les options qui ouvrent le serveur au réseau, activent son interface web, ses outils ou son agent, ou chargent un autre modèle, comme `--host`, `--port`, `--api-key`, `-m` et `-hf`. Une option qui a son propre paramètre, comme `-c`, est refusée avec le nom de ce paramètre.

### Raisonnement

| Paramètre | Options | Valeurs | Signification |
|---|---|---|---|
| `effort` | — | `off`, `on`, `low`, `medium`, `high` | Niveau de raisonnement pour Ollama et llama.cpp. Réglable dans le groupe Raisonnement des paramètres ou avec `/set effort=high` ; `reasoning` et `think` sont des alias. |

Certains modèles, comme `qwen3`, raisonnent avant de répondre et diffusent d’abord ce raisonnement. Ferret l’affiche en direct dans un bloc atténué « Réflexion… » avec les six dernières lignes. Quand la réponse commence, le bloc se replie en une ligne, « Réflexion · N lignes · Ctrl+T », et Ctrl+T le déplie. Ferret n’enregistre pas le raisonnement et ne le renvoie pas au modèle. Plan et Build l’affichent pour chaque étape ; le raisonnement des agents délégués reste masqué. Pour des réponses plus rapides avec un modèle Ollama, désactivez-le avec `/set effort=off` ou dans les paramètres (Alt+S). En mode headless, Ferret écrit l’avis « Réflexion… » sur la sortie d’erreur quand le modèle commence à raisonner ; le raisonnement lui-même n’est pas affiché.

Choisir un modèle qui accepte un niveau de raisonnement ouvre le panneau « Choisir le niveau de raisonnement de <model> ». Entrée enregistre le niveau comme valeur par défaut de ce modèle pour toutes les conversations et annule un choix fait pour la conversation seule. `s` ne l’utilise que dans la conversation en cours ; il est enregistré avec elle et conservé à la reprise. Échap revient à la liste des modèles. « (par défaut) » indique la valeur propre au modèle et « (actuel) » le niveau utilisé. Les modèles sans contrôle du raisonnement sont sélectionnés directement. Les niveaux dépendent du modèle : gpt-oss accepte faible, moyen (par défaut) et élevé ; les modèles de raisonnement comme qwen3 acceptent désactivé et activé (par défaut activé) ; les autres ne reçoivent aucun réglage. Un niveau non accepté est adapté : activé devient la valeur par défaut du modèle, désactivé sur gpt-oss devient faible (gpt-oss ne peut pas arrêter son raisonnement), et tout niveau sur un modèle désactivé/activé devient activé. Le niveau appliqué est le choix de la conversation, puis le réglage du modèle, puis le réglage global.

### Vitesse et contexte

Après chaque réponse, la ligne d’état affiche `[ Prompt: … t/s | Generation: … t/s ]`, comme `llama-cli`, ainsi que le contexte utilisé. Quand une conversation ne tient plus dans le contexte, Ferret retire de la requête les tours les plus anciens et affiche un avertissement. Ils restent dans la conversation enregistrée. Ferret réserve `max_tokens`, ou un quart du contexte, pour la réponse.

En Plan et Build, Ferret remplace d’abord les résultats d’outils les plus anciens par une courte note qui indique au modèle comment les relire, en gardant entier le résultat le plus récent ; ensuite seulement il retire des tours. Si vous ne définissez pas le contexte, Plan et Build utilisent 8192 jetons. Une valeur inférieure à 8192 que vous avez définie affiche un avertissement en Plan et Build : Alt+S ouvre les paramètres pour l’augmenter.

`/compact` demande au modèle actuel de résumer tous les tours sauf les deux derniers. Les requêtes suivantes envoient le résumé à la place de ces tours, et un nouveau `/compact` le complète. La conversation enregistrée garde tous les messages ; modifier ou régénérer un message résumé supprime le résumé.

## Autorisations

`/permissions` choisit ce que Build peut faire :

- **Demander** : confirmer les accès réseau et hors du projet. Les commandes s’exécutent dans un bac à sable Bubblewrap sans réseau.
- **Automatique** : comme Demander, et exécute aussi les commandes de `shell_allow` avec le réseau sans confirmation.
- **Accès complet** : exécuter les outils Build sans confirmation, directement avec votre compte, sauf pour les fichiers hors du dossier de travail.
- **Lecture seule** : confirmer les modifications de fichiers et les commandes. Les commandes voient le projet en lecture seule ; celles de `shell_allow` s’exécutent sans confirmation.

La suppression d’un fichier, l’écrasement d’un fichier modifié et tout fichier hors du dossier de travail demandent toujours une confirmation. Lors d’une approbation, y ou F6 autorise ; n refuse et permet de saisir un motif que le modèle lit (Entrée l’envoie, F7 refuse sans motif) ; a autorise le même outil pour le même motif jusqu’à ce que vous commenciez ou ouvriez une autre conversation ou changiez de dossier de travail ; s arrête le tour. Dans le bac à sable, le dossier personnel est vide hormis les dossiers de `ro_binds`, Cargo utilise un `CARGO_HOME` temporaire, et `/etc/ssl` et `/etc/ld.so.cache` sont disponibles. L’approbation d’une modification ou du remplacement d’un fichier affiche le changement sous forme de diff, sur 40 lignes au plus. Dans la conversation, les modifications de fichiers affichent uniquement l’opération et le chemin ; Ctrl+T affiche les résultats des outils. Changer de dossier de travail remet l’autorisation sur Demander.

## Fichiers et configuration

- Conversations, historique des saisies (les 1000 plus récents) et résultats de `/bench` (SQLite): `$XDG_DATA_HOME/argvus/ferret/history.sqlite3` (`~/.local/share/argvus/ferret/history.sqlite3`).
- Checkpoints hors Git : `$XDG_STATE_HOME/argvus/ferret/checkpoints/` (`~/.local/state/argvus/ferret/checkpoints/`).
- Hooks du projet : `.agents/hooks.json` dans un projet avec `AGENTS.md`.
- Modèles gérés : `$XDG_DATA_HOME/argvus/ferret/models/`.
- Configuration ARGVUS : `~/.config/argvus/config/extensions.json`, sous `ferret` :
  - `default_model` : le modèle sélectionné au démarrage ;
  - `model_directory` : le dossier des modèles ;
  - `inference` : les paramètres d’inférence globaux ;
  - `models` : les valeurs de chaque modèle ;
  - `shell` : `allow` et `ro_binds`, les paramètres du shell ;
  - `mcp` : les serveurs MCP, chacun avec `command`, `args`, `env` et `enabled`.

Les paramètres enregistrés par d’anciennes versions sont convertis au démarrage suivant. Les valeurs égales aux anciens défauts sont retirées pour que les défauts du modèle s’appliquent. Les données de `$XDG_DATA_HOME/argvus/prompt` sont déplacées vers `$XDG_DATA_HOME/argvus/ferret`.

## Dépannage

- **Ferret indique que `argvus-ai` manque** : installez-le avec `sudo pacman -S argvus-ai`.
- **Aucun GPU dans `llama-server --list-devices`** : installez `ggml-vulkan` et le pilote Vulkan de votre GPU, puis vérifiez `vulkaninfo --summary`.
- **`llama-server` ne démarre pas ou manque de mémoire** : réduisez `-ngl` ou le contexte (`-c`), ou utilisez `-ctk=q8_0 -ctv=q8_0`. `--device=none` fonctionne sur le processeur.
- **Un modèle Ollama manque dans le sélecteur** : téléchargez-le avec `ollama pull` et vérifiez avec `ollama --version` qu’Ollama est en version 0.40 ou plus récente.
- **Ferret indique que le dernier message dépasse le contexte** : augmentez le contexte avec `-c` ou raccourcissez le message.
