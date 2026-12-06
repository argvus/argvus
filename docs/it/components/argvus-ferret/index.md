# ARGVUS Ferret

Quando ARGVUS Ferret è disponibile in `argvus-ai`, appare per primo nel menu degli agenti IA.

ARGVUS Ferret è un’applicazione di chat nel terminale per modelli linguistici locali. Esegue modelli GGUF con llama.cpp e modelli installati in Ollama. L’inferenza resta sul tuo computer: Ferret comunica con i runtime solo tramite l’interfaccia di loopback e rifiuta i modelli cloud di Ollama.

```bash
argvus ferret
argvus ferret --workspace /path/to/project
argvus ferret --help
argvus ferret -p "Rivedi le modifiche non committate" --agent reviewer --permission read-only
```

`--workspace` apre Ferret con una cartella di progetto che Plan e Build possono leggere e modificare. Se Ferret viene avviato fuori da un terminale, per esempio dal launcher, si apre in una finestra di terminale.

## Pacchetti

| Pacchetto | Obbligatorio | Fornisce |
|---|---|---|
| `argvus` | Sì | Il comando `argvus ferret`. Dipende da `llama-cpp`, `ollama` 0.40 o successivo e `bubblewrap`. |
| `argvus-ai` | Sì | Abilita Ferret e lo aggiunge al launcher e al menu IA. Senza di esso, `argvus ferret` si ferma e spiega come installarlo. |
| `llama-cpp` | Sì | `llama-server`, che esegue i modelli GGUF, e `llama-cli`. |
| `ggml` | Sì | La libreria di tensori di llama.cpp con il backend CPU. Viene installata con `llama-cpp`. |
| `ollama` | Sì | Il runtime Ollama e il comando `ollama`. |
| `bubblewrap` | Sì | La sandbox dei comandi eseguiti da Build. |

```bash
sudo pacman -S --needed argvus-ai llama-cpp ollama
```

Senza un backend GPU, entrambi i runtime usano la CPU. Rimuovere `argvus-ai` conserva conversazioni e modelli.

## Accelerazione GPU

### llama.cpp con Vulkan

Vulkan funziona con GPU AMD, Intel e NVIDIA. Installa il backend Vulkan di llama.cpp, il loader Vulkan e il driver della tua GPU.

| Pacchetto | Scopo |
|---|---|
| `ggml-vulkan` | Backend Vulkan di llama.cpp. Dipende da `ggml` e `vulkan-icd-loader`. |
| `vulkan-icd-loader` | Loader Vulkan. Trova i driver Vulkan installati. |
| `vulkan-radeon` | Driver Vulkan per GPU AMD. |
| `vulkan-intel` | Driver Vulkan per GPU Intel. |
| `nvidia-utils` | Driver Vulkan per GPU NVIDIA con il driver proprietario. |
| `vulkan-nouveau` | Driver Vulkan per GPU NVIDIA con il driver libero Nouveau. |
| `vulkan-tools` | Facoltativo. Fornisce `vulkaninfo` per verificare il driver. |

```bash
sudo pacman -S --needed ggml-vulkan vulkan-icd-loader vulkan-radeon   # AMD
sudo pacman -S --needed ggml-vulkan vulkan-icd-loader vulkan-intel    # Intel
sudo pacman -S --needed ggml-vulkan vulkan-icd-loader nvidia-utils    # NVIDIA
```

Verifica che la GPU sia visibile:

```bash
vulkaninfo --summary
llama-server --list-devices
```

```text
Available devices:
  Vulkan0: NVIDIA GeForce GTX 750 Ti (2294 MiB, 1030 MiB free)
```

In Ferret, `/devices` mostra lo stesso elenco, le versioni di llama.cpp e Ollama e la memoria del sistema. Scegli il dispositivo e quanti livelli del modello assegnargli:

```text
/set --device=Vulkan0 -ngl=all
```

Se il modello non entra nella memoria video, usa meno livelli, per esempio `-ngl=20`. I livelli restanti vengono eseguiti sulla CPU. `--device=none` usa solo la CPU. Senza un dispositivo impostato, llama.cpp ne sceglie uno; se in quel caso `llama-server` non si avvia, Ferret suggerisce `--device=none` o un dispositivo specifico.

`ggml` elenca altri backend facoltativi: `ggml-cuda` (NVIDIA CUDA), `ggml-hip` (AMD ROCm), `ggml-blas` (BLAS sulla CPU) e `ggml-openvino` (OpenVINO).

### Ollama

`ollama-vulkan` aggiunge l’accelerazione Vulkan a Ollama. Dipende da `ollama` e `vulkan-icd-loader` e usa gli stessi driver indicati sopra. Arch Linux fornisce anche `ollama-cuda` per NVIDIA CUDA e `ollama-rocm` per AMD ROCm.

```bash
sudo pacman -S --needed ollama-vulkan
```

Ferret usa il servizio Ollama su `127.0.0.1:11434`. Se non è in esecuzione, Ferret avvia `ollama serve` con i modelli cloud disattivati e un solo modello caricato alla volta, e lo arresta all’uscita. Per tenere Ollama sempre attivo, abilita il servizio con `sudo systemctl enable --now ollama`. Ollama decide quanti livelli assegnare alla GPU; `/set -ngl=N` imposta `num_gpu` per i modelli Ollama.

### Esempio: GTX 750 Ti

Con una GTX 750 Ti (2 GiB) e Qwen2.5 3B Q4_K_M, usa `Vulkan0`, 3 livelli sulla GPU, 4 thread, un contesto di 2048 e una temperatura di 0,7:

```text
/set --device=Vulkan0 -ngl=3 -t=4 -c=2048 --temp=0.7
```

Gli stessi valori in llama.cpp sono `llama-cli -m model.gguf --device Vulkan0 -ngl 3 -t 4 -c 2048 --temp 0.7`. Con gli stessi valori, la velocità indicata da Ferret corrisponde a quella di `llama-cli`.

## Ottenere i modelli

Scarica un modello GGUF da Hugging Face con llama.cpp. L’opzione `-hf` scarica il repository e la quantizzazione nella cache di llama.cpp al primo utilizzo:

```bash
llama-cli -hf bartowski/Qwen2.5-1.5B-Instruct-GGUF:Q4_K_M
```

Scarica un modello Ollama:

```bash
ollama pull qwen2.5-coder:1.5b
```

`/model` o `Alt+M` apre il selettore dei modelli. Elenca:

- i file GGUF nella cartella dei modelli, per impostazione predefinita `$XDG_DATA_HOME/argvus/ferret/models/` (modificabile con `/storage`);
- i file GGUF in `~/.cache/huggingface/hub`, `~/.cache/llama.cpp` e `$HF_HUB_CACHE` o `$HF_HOME/hub`;
- i file GGUF aggiunti con `/import`;
- i modelli di un Ollama in esecuzione.

Un modello GGUF diviso compare una volta, con la prima parte, e solo se tutte le parti sono presenti. Un punto indica il modello attivo. La seconda colonna mostra la descrizione GGUF o i dettagli Ollama. Digita per filtrare; Invio seleziona ed Esc chiude. Puoi anche digitare il percorso assoluto di un GGUF o il nome di un modello Ollama. Ferret usa solo modelli Ollama locali: i nomi che terminano con `:cloud` o `-cloud` vengono rifiutati.

## Modalità

| Modalità | Comportamento |
|---|---|
| Chat | Predefinita. Invia solo i tuoi messaggi e i valori che hai impostato, come `llama-cli` e `ollama run`: niente strumenti né istruzioni di Ferret. |
| Plan | Elenca, cerca e legge i file del progetto e risponde con un piano in Markdown. I comandi `!` sono bloccati. |
| Build | Crea e modifica file ed esegue comandi secondo il livello di autorizzazione. |

Il piè di pagina mostra la modalità attuale. Shift+Tab passa da una modalità all’altra e `/chat`, `/plan` e `/build` ne scelgono una. Ogni conversazione conserva la propria modalità; quelle meno recenti si aprono in Chat. Dopo un piano, F6 lo attua in Build e F7 continua la pianificazione. In Plan e Build risponde un agente, descritto in Agenti.

Al primo turno Plan o Build con un modello in una sessione, Ferret controlla la dimensione del modello: il numero di parametri nei metadati GGUF (`general.parameter_count` o `general.size_label`), la dimensione dei parametri riportata da Ollama o una dimensione nel nome del modello, come `3B`. Un modello con meno di 7 miliardi di parametri mostra un avviso, una volta per modello e per sessione, che può fallire con gli strumenti per i file di Plan e Build e che la modalità Chat (Shift+Tab o `/chat`) gli si addice di più. Plan e Build restano disponibili. In modalità headless l’avviso va sull’errore standard, come gli altri avvisi.

### Strumenti

Il modello lavora sul progetto con questi strumenti. Plan ha i primi quattro e `delegate`.

| Strumento | Cosa fa |
|---|---|
| `read` | Legge un file di testo in righe numerate, 400 alla volta; il modello chiede le successive con `offset` e `limit`. |
| `grep` | Cerca un’espressione regolare nel progetto, in una cartella o in un file e restituisce `percorso:riga: testo`, fino a 200 risultati. |
| `glob` | Trova file per schema di percorso, come `src/**/*.rs`. |
| `list` | Mostra una cartella ad albero, fino a tre livelli. |
| `edit` | Sostituisce un testo esatto in un file. Il modello non deve leggere prima il file. Il testo deve comparire una sola volta, a meno che il modello non chieda di sostituire tutte le occorrenze. Un file cambiato dopo la lettura del modello viene rifiutato. Un file vuoto viene riempito quando il modello passa un `old_string` vuoto. |
| `write` | Crea un file e le cartelle mancanti, oppure sostituisce per intero un file che il modello ha letto o scritto. Un file esistente vuoto viene scritto direttamente. Un file esistente che il modello non ha letto viene rifiutato: se è lungo fino a 2 KiB il suo contenuto torna al modello e ripetere la chiamata lo sostituisce; un file più lungo deve essere letto prima. |
| `delete` | Elimina un file. |
| `shell` | Esegue un comando, come descritto in Permessi. |
| `delegate` | Affida un compito a un altro agente, come descritto in Agenti. |

I file che Ferret ha creato o modificato con `write` o `edit` nei turni precedenti della stessa conversazione risultano letti finché il loro contenuto su disco non cambia, quindi il modello può modificarli senza leggerli di nuovo. Un `edit` su un file che il modello non ha letto non fa risultare letto l’intero file.

`grep` e `glob` saltano i file esclusi da `.gitignore` e `.ignore` e i file binari. Nessuno strumento segue i collegamenti simbolici o entra in `.git`; `list`, `grep` e `glob` saltano anche `target` e `node_modules`. Il modello riceve al massimo 16 KiB di ogni risultato.

### Strumenti ARGVUS e MCP

Quando `/usr/bin/argvus` è installato, il modello ha anche questi strumenti:

| Strumento | Cosa fa | Plan |
|---|---|---|
| `argvus__theme_list` | Elenca i temi del desktop installati (`argvus theme list`). | Sì |
| `argvus__theme_check` | Controlla una cartella di tema del progetto (`argvus theme check`). | Sì |
| `argvus__diagnostics` | Controlla i file dei pacchetti, i servizi non riusciti, la sessione e gli errori di configurazione di Hyprland (`argvus update verify`). | Sì |
| `argvus__theme_apply` | Applica un tema installato (`argvus theme apply`). | No |

Gli strumenti dei server MCP si chiamano `mcp__SERVER__STRUMENTO`. I server si configurano solo nelle tue impostazioni ARGVUS, in `ferret.mcp` di `~/.config/argvus/config/extensions.json`; un progetto non può aggiungerne:

```json
{
  "ferret": {
    "mcp": {
      "files": { "command": "mcp-server-filesystem", "args": ["/home/me/notes"], "env": {}, "enabled": true }
    }
  }
}
```

Ferret avvia i server abilitati al primo turno Plan o Build e comunica con loro tramite standard input e output. Il nome di un server può contenere lettere, cifre e `-`. Quando la configurazione cambia, i server si riavviano; un server che non si avvia viene segnalato con un avviso ed escluso. Gli strumenti che il server indica come di sola lettura vengono eseguiti senza conferma, anche in Plan. Gli altri strumenti MCP e `argvus__theme_apply` agiscono fuori dalla sandbox: sono disponibili solo in Build e chiedono conferma, a meno che il permesso sia Accesso completo.

Nel campo `tools` di un agente del progetto, un nome che termina con `__`, come `mcp__files__` o `argvus__`, consente tutti gli strumenti che iniziano così.

### Hook del progetto

In un progetto con `AGENTS.md`, `.agents/hooks.json` elenca comandi eseguiti attorno alle chiamate agli strumenti:

```json
{
  "post_edit": ["cargo fmt -- {path}"],
  "pre_shell": ["./scripts/check-command {command}"]
}
```

- I comandi di `post_edit` vengono eseguiti dopo che `edit`, `write` o `delete` ha modificato un file del progetto; `{path}` è il file. Il modello legge se ogni hook è riuscito e l’output di un hook non riuscito.
- I comandi di `pre_shell` vengono eseguiti prima di ogni chiamata a `shell`; `{command}` è il comando. Un hook non riuscito blocca la chiamata, e il modello ne legge l’output.

I valori vengono messi tra virgolette per la shell. Gli hook vengono eseguiti come le chiamate a `shell`: nella sandbox, con lo stesso permesso e le stesse approvazioni; la loro approvazione mostra `hook`. Un file non valido viene ignorato con un avviso.

## Agenti

Un agente è un insieme di istruzioni con strumenti e limiti propri. Per impostazione predefinita, `planner` risponde in Plan e `coder` in Build, e F6 attua sempre un piano con `coder`. Chat non usa agenti.

| Agente | Modalità | Strumenti | Scopo |
|---|---|---|---|
| `planner` | Plan | tutti | Scrive un piano di implementazione per passi, con i file che ogni passo modifica. |
| `coder` | Build | tutti | Implementa le modifiche e le verifica con i test del progetto. |
| `explorer` | Plan | `read`, `grep`, `glob`, `list` | Risponde dove e come si fa qualcosa nel codice, citando `percorso:riga`. |
| `reviewer` | Build, Sola lettura | `read`, `grep`, `glob`, `list`, `shell` | Esamina le modifiche Git non salvate in un commit alla ricerca di bug, rischi di sicurezza e violazioni di `AGENTS.md`. |
| `packager` | Build | tutti | Cura il pacchetto Arch Linux: `PKGBUILD`, `.SRCINFO`, `makepkg` e `namcap`. |
| `committer` | Build, Sola lettura | `read`, `grep`, `glob`, `list`, `shell` | Scrive un messaggio Conventional Commit per le modifiche in stage, senza fare il commit. |

Solo `planner` risponde con un piano per F6 e F7. `reviewer` e `committer` chiedono conferma prima di ogni comando Git che non sia in `shell_allow`, per esempio `git diff` e `git status`.

- `/agent NOME` fa rispondere l’agente ai turni Plan e Build successivi e ne sceglie la modalità. La conversazione lo conserva e il piè di pagina lo mostra accanto alla modalità. `/agent` senza nome torna a `planner` e `coder`.
- `/agents` elenca gli agenti con origine e descrizione, segna quello attuale e mostra i file del progetto non utilizzabili.
- `#NOME compito` invia un messaggio a un agente. Il modello riceve solo il compito, e il turno usa la modalità dell’agente o quella della conversazione (Plan in Chat). `#` all’inizio del prompt suggerisce gli agenti. Se NOME non è un agente, il messaggio parte così com’è scritto.

### Agenti del progetto

In un progetto con `AGENTS.md`, il file `.agents/agents/NOME.md` aggiunge un agente o sostituisce l’agente integrato con lo stesso nome. Ferret lo legge solo all’interno del progetto, senza seguire collegamenti simbolici, fino a 32 KiB.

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

| Campo | Valori |
|---|---|
| `name` | Obbligatorio. Il nome del file senza `.md`: lettere, cifre, `-` e `_`, fino a 64 caratteri. |
| `description` | Obbligatorio. Una riga; il modello la legge per scegliere a chi delegare. |
| `tools` | Nomi di strumenti, incluso `delegate`, come `[a, b]`, in righe che iniziano con `- ` o separati da virgole. Senza, tutti gli strumenti della modalità. |
| `mode` | `plan` o `build`. |
| `permission` | `ask`, `auto`, `full` o `read_only`. |
| `model` | Nome di un modello Ollama o percorso assoluto di un GGUF. Senza, il modello della conversazione. |
| `max_steps` | Da 1 a 1024. |
| `temperature` | Da 0 a 5. |

Il testo dopo il frontmatter sono le istruzioni dell’agente e non può essere vuoto. Gli altri campi vengono ignorati. Un agente non ottiene mai più di quanto permette la sessione: un agente `plan` non modifica mai file, un turno Plan resta in sola lettura e `permission` può solo rendere più restrittivo il livello di `/permissions`. Quando un agente usa un altro modello, Ferret mostra un avviso e carica quel modello per il suo turno.

### Delega

Con `delegate`, un agente affida un compito autonomo a un altro agente. L’agente delegato parte senza la conversazione: riceve solo le proprie istruzioni e il compito. Lavora entro i limiti del turno chiamante e del proprio file e non può delegare a sua volta. I suoi passi compaiono sotto la chiamata, gli ultimi tre a meno che Ctrl+T non li espanda, e le sue richieste di approvazione iniziano con il suo nome. Il chiamante riceve la risposta finale, fino a 2 KiB, e i file modificati con `edit`, `write` e `delete`; i file modificati dai comandi non sono elencati.

## Tastiera

| Tasto | Azione |
|---|---|
| Invio | Invia |
| Shift+Invio, Alt+Invio, Ctrl+J | Nuova riga |
| ↑ / ↓ | Prompt inviati, da qualsiasi conversazione; ↓ dopo il più recente ripristina la bozza |
| Home / Ctrl+A, Fine / Ctrl+E | Inizio o fine della riga |
| Shift+Tab | Chat / Plan / Build |
| Alt+M | Selettore dei modelli |
| Alt+S | Impostazioni di inferenza |
| ← | Centro thread: filtra per stato con Tab, raggruppa per progetto con g. Aprire, creare o eliminare attende la fine della risposta in corso |
| F2 | Avvisi: k mantieni · Esc ignora · Ctrl+O copia |
| F3 | Cerca testo |
| Ctrl+T | Espandi l’output di comandi, strumenti e ragionamento |
| PagSu / PagGiù | Scorri la conversazione |
| Ctrl+O | Copia l’ultima risposta in Markdown |
| y / n / a / s | All’approvazione di uno strumento: consenti, rifiuta con un motivo facoltativo, consenti sempre questo strumento, ferma il turno |
| F6 / F7 | Approva o rifiuta un piano o un’operazione sui file |
| Esc | Interrompi la risposta o il comando |
| Ctrl+C / Ctrl+C Ctrl+C | Svuota l’input / esci |
| Ctrl+D × 2 | Elimina la conversazione |
| ? | Scorciatoie da tastiera |

Il testo va a capo e l’input cresce fino a sei righe. Digita `/` per filtrare i comandi e premi Tab per completare. La conversazione mostra Markdown formattato con evidenziazione della sintassi; i delimitatori dei blocchi e i segni dei titoli restano visibili. Ctrl+O copia il Markdown originale con delimitatori e linguaggio.

## Comandi

| Comando | Azione |
|---|---|
| `/chat`, `/plan`, `/build` | Sceglie la modalità. |
| `/agent [NOME]`, `/agents` | Sceglie o elenca gli agenti, come descritto in Agenti. |
| `/new`, `/clear` | Avvia una nuova conversazione in Chat. |
| `/sessions`, `/resume` | Apre il centro thread: Tab/Maiusc+Tab filtra · g raggruppa · ↑/↓ · Invio · Esc · n nuova · Ctrl+D ×2 elimina. |
| `/rename TITOLO` | Rinomina la conversazione. |
| `/delete confirm` | Elimina la conversazione. |
| `/export FILE` | Salva la conversazione in Markdown nella cartella di lavoro. Il file non deve esistere. |
| `/retry`, `/regen` | Rigenera l’ultima risposta. |
| `/edit TESTO` | Sostituisce il tuo ultimo messaggio e rigenera. |
| `/system TESTO` | Imposta il messaggio di sistema della conversazione. |
| `/compact` | Riassume i turni precedenti con il modello attuale, come descritto in Velocità e contesto. |
| `/undo` | Ripristina i file modificati dall’ultimo turno Build e rimuove il turno, come descritto in Checkpoints. |
| `/bench` | Misura la velocità del modello attuale, come descritto in Benchmark. |
| `/model`, `/gguf` | Apre il selettore dei modelli e il pannello del livello di ragionamento; `/gguf` elenca solo file GGUF. |
| `/default MODELLO` | Salva il modello predefinito. |
| `/import PERCORSO` | Aggiunge al selettore un file GGUF tramite il percorso assoluto. |
| `/forget PERCORSO` | Rimuove dal selettore un GGUF importato. Il file resta. |
| `/inspect PERCORSO` | Mostra i metadati di un file GGUF. |
| `/storage CARTELLA` | Cambia la cartella dei modelli (percorso assoluto). |
| `/devices` | Mostra le versioni dei runtime, i dispositivi di llama.cpp e la memoria. |
| `/set`, `/settings` | Impostazioni di inferenza, descritte sotto. |
| `/permissions` | Sceglie il livello di autorizzazione di Build. |
| `/cd [CARTELLA]` | Mostra o cambia la cartella di lavoro. |
| `/workspace CARTELLA` | Apre una cartella di progetto in una nuova conversazione. |
| `/read PERCORSO` | Mostra un file del progetto, fino a 32 KiB. |

Altri input:

- `!comando` esegue un comando della shell nella cartella di lavoro, per esempio `!pwd`. L’output, fino a 32 KiB, appare compresso sotto il comando, viene salvato nella conversazione e inviato con il messaggio successivo. Esc lo interrompe. Non è disponibile in Plan.
- `@path/to/file` allega un file del progetto al messaggio.
- `#explorer compito` invia il messaggio a un agente.
- `$example` usa la skill `.agents/skills/example/SKILL.md`. I suggerimenti provengono da `AGENTS.md` e dalla cartella delle skill del progetto.

Ogni avvio apre una nuova conversazione. Riprendendo una conversazione di un’altra cartella, Invio passa alla sua cartella ed Esc annulla.

### Checkpoints

Prima di ogni turno Build, Ferret registra i file del progetto e, dopo il turno, li registra di nuovo. `/undo` ripristina i file modificati dal turno più recente che ha ancora un checkpoint e rimuove quel turno e i messaggi successivi dalla conversazione. Ripetere `/undo` torna indietro di un altro turno. Un file modificato dopo il turno, per esempio nel tuo editor, viene mantenuto ed elencato. Ferret conserva gli ultimi 20 checkpoint di ogni conversazione.

In un repository Git, i checkpoint sono commit sotto `refs/ferret/` creati con un indice separato: il tuo indice, i tuoi branch e il tuo stash non cambiano. In altre cartelle, Ferret copia fino a 2000 file e 64 MiB in `$XDG_STATE_HOME/argvus/ferret/checkpoints/`, saltando `.git`, `target` e `node_modules`. I file modificati da comandi fuori dal progetto non vengono ripristinati.

### Benchmark

`/bench` invia lo stesso prompt al modello attuale, genera 128 token con temperatura 0 e seed 1 e mostra la velocità del prompt e della generazione. Ogni esecuzione viene salvata con le impostazioni di avvio del modello, e il risultato mostra le ultime cinque esecuzioni dello stesso modello con la variazione di velocità, così puoi confrontare valori di `/set`.

## Modalità headless

`-p ATTIVITÀ` esegue un turno senza interfaccia, per script e Makefile:

```bash
argvus ferret -p "Rivedi le modifiche non committate" --agent reviewer --permission read-only
git diff | argvus ferret -p - --mode plan
```

| Opzione | Valori |
|---|---|
| `-p`, `--prompt` | L’attività. `-` la legge dallo standard input. |
| `--agent` | Il nome di un agente. |
| `--mode` | `chat`, `plan` o `build`. Predefinito: `build`. |
| `--permission` | `ask`, `auto`, `full` o `read-only`. Predefinito: `ask`. |
| `--model` | Un modello Ollama o un percorso GGUF assoluto. Predefinito: il modello predefinito salvato. |
| `--workspace` | La cartella del progetto. Predefinito: la cartella corrente. |

La risposta va sullo standard output; le chiamate agli strumenti, i passi degli agenti delegati e gli avvisi vanno sullo standard error. Nessuno può approvare una chiamata, quindi le chiamate che chiederebbero conferma vengono rifiutate e il modello ne riceve il motivo; scegli con `--permission` ciò che serve all’attività. La conversazione non viene salvata. Il codice di uscita è 0 quando il turno termina con una risposta, 1 quando si ferma o fallisce e 2 con opzioni non valide o senza modello.

## Impostazioni di inferenza

I valori non impostati usano i predefiniti del modello e del runtime, come con `llama-cli` e `ollama run`, e non vengono inviati. Ferret imposta solo il contesto: 4096 token in Chat e 8192 in Plan e Build, a meno che tu non scelga un altro valore.

### Il comando /set

```text
/set --temp=0.7 -c=4096            imposta i valori con le opzioni di llama.cpp
/set temperature=0.7 context=4096  o con i nomi delle impostazioni
/set reset --temp                  cancella un valore
/set reset all                     cancella tutti i valori globali
/set                               apre la schermata delle impostazioni
```

Ogni valore richiede `=`, e una riga può impostarne più di uno. `/set` modifica i valori globali e poi mostra il comando equivalente. Con un modello Ollama, `-c`, `-t`, `-ngl` e `-b` impostano `num_ctx`, `num_thread`, `num_gpu` e `num_batch`. `extra_args` prende il resto della riga, per esempio `/set extra_args=--no-warmup --mlock`.

La forma posizionale `/set Vulkan0 3 4 2048 0.7 512 0.95 40 1.1 -` funziona ancora ma è deprecata.

### Schermata delle impostazioni

`Alt+S`, `/settings` o `/set` senza argomenti apre la schermata delle impostazioni. Ogni riga mostra il valore, la sua opzione e la sua origine: predefinito del modello, predefinito di Ferret, globale o questo modello. Le righe che il runtime attuale non usa sono attenuate. In basso compare il comando equivalente.

| Tasto | Azione |
|---|---|
| ↑ / ↓, PagSu / PagGiù, Home / Fine | Spostarsi |
| Invio | Modifica il valore; Invio applica, Esc annulla e un valore vuoto lo cancella |
| ← / → | Scegli tra i valori consentiti o i dispositivi rilevati |
| Canc, Backspace | Cancella il valore |
| Tab | Passa tra i valori globali e quelli del modello attuale |
| Ctrl+S | Salva |
| Ctrl+O | Copia il comando `llama-server` equivalente o le opzioni di Ollama |
| Esc | Chiudi; con modifiche non salvate, Invio le scarta e qualsiasi altro tasto continua la modifica |

I valori di un modello sostituiscono quelli globali solo per quel modello. I modelli GGUF sono identificati dal percorso e i modelli Ollama dal nome.

### Impostazioni di avvio (llama.cpp)

Sono opzioni di `llama-server`. Una modifica riavvia `llama-server` al messaggio successivo.

| Impostazione | Opzioni | Valori | Significato |
|---|---|---|---|
| `device` | `--device`, `-dev` | `none` o nomi separati da virgole, come `Vulkan0` | Dispositivi usati per l’inferenza. `none` usa solo la CPU. |
| `gpu_layers` | `-ngl`, `--gpu-layers`, `--n-gpu-layers` | numero, `auto`, `all` | Livelli del modello assegnati alla GPU. |
| `threads` | `-t`, `--threads` | 1 o più | Thread della CPU per la generazione. |
| `threads_batch` | `-tb`, `--threads-batch` | 1 o più | Thread della CPU per la lettura del prompt. |
| `context` | `-c`, `--ctx-size` | da 256 a 4194304 | Dimensione del contesto in token. Predefinito: 4096 in Chat, 8192 in Plan e Build. |
| `batch` | `-b`, `--batch-size` | 1 o più | Dimensione logica del batch nella lettura del prompt. |
| `ubatch` | `-ub`, `--ubatch-size` | 1 o più | Dimensione fisica del batch. |
| `flash_attn` | `-fa`, `--flash-attn` | `on`, `off`, `auto` | Flash attention. |
| `cache_type_k` | `-ctk`, `--cache-type-k` | `f32`, `f16`, `bf16`, `f8_e4m3`, `q8_0`, `q4_0`, `q4_1`, `iq4_nl`, `q5_0`, `q5_1` | Tipo di dati della cache K. I tipi quantizzati usano meno memoria. |
| `cache_type_v` | `-ctv`, `--cache-type-v` | come `cache_type_k` | Tipo di dati della cache V. |
| `load_mode` | `-lm`, `--load-mode` | `auto`, `none`, `mmap`, `mlock`, `mmap+mlock`, `dio` | Come il file del modello viene caricato in memoria. |
| `extra_args` | — | argomenti di `llama-server` | Altre opzioni di `llama-server`. |

### Impostazioni di campionamento (llama.cpp e Ollama)

Questi valori accompagnano ogni richiesta e valgono dal messaggio successivo, senza riavvio.

| Impostazione | Opzioni | Valori | Significato |
|---|---|---|---|
| `temperature` | `--temp`, `--temperature` | da 0 a 5 | Casualità della risposta. Valori bassi sono più prevedibili. |
| `top_k` | `--top-k` | da 0 a 100000 | Sceglie solo tra i k token più probabili. 0 lo disattiva. |
| `top_p` | `--top-p` | da 0 a 1 | Sceglie tra i token più probabili fino a questa probabilità complessiva. |
| `min_p` | `--min-p` | da 0 a 1 | Scarta i token meno probabili di questa frazione del token più probabile. |
| `typical_p` | `--typical`, `--typical-p` | da 0 a 1 | Campionamento localmente tipico. 1 lo disattiva. |
| `repeat_penalty` | `--repeat-penalty` | da 0 a 5 | Penalità per i token ripetuti. 1 la disattiva. |
| `repeat_last_n` | `--repeat-last-n` | -1 o più | Token recenti controllati per le ripetizioni. -1 usa tutto il contesto. |
| `presence_penalty` | `--presence-penalty` | da -2 a 2 | Penalità per i token già comparsi. |
| `frequency_penalty` | `--frequency-penalty` | da -2 a 2 | Penalità che cresce con la frequenza di un token. |
| `seed` | `-s`, `--seed` | da 0 a 4294967295 | Seme casuale. Lo stesso seme e gli stessi valori ripetono la risposta. |
| `max_tokens` | `-n`, `--n-predict`, `--predict` | 1 o più, inferiore al contesto | Lunghezza massima della risposta. Inviato a Ollama come `num_predict`. |

### Impostazioni di Ollama

| Impostazione | Opzioni | Valori | Significato |
|---|---|---|---|
| `num_ctx` | `-c` con un modello Ollama | da 256 a 4194304 | Dimensione del contesto. Predefinito: 4096 in Chat, 8192 in Plan e Build. |
| `num_gpu` | `-ngl` con un modello Ollama | -1 o più | Livelli assegnati alla GPU. |
| `num_thread` | `-t` con un modello Ollama | 1 o più | Thread della CPU. |
| `num_batch` | `-b` con un modello Ollama | 1 o più | Dimensione del batch nella lettura del prompt. |
| `keep_alive` | — | durata come `5m`, `1h`, `0` o `-1` | Per quanto tempo Ollama tiene caricato il modello. `-1` lo tiene sempre caricato. |

### Impostazioni dell’agente (Plan e Build)

| Impostazione | Flag | Valori | Significato |
|---|---|---|---|
| `max_steps` | — | da 1 a 1024 | Passi del modello consentiti in un turno Plan o Build. Predefinito: 16. |

Un turno si ferma anche quando il modello richiede la stessa chiamata di strumento, con gli stessi argomenti, per la terza volta.

### Impostazioni della shell (Build)

Questi valori sono globali: un modello non può sostituirli.

| Impostazione | Flag | Valori | Significato |
|---|---|---|---|
| `shell_allow` | — | comandi separati da virgole, come `cargo check, cargo test, git status, git diff` | Comandi eseguiti nella sandbox senza conferma: in Automatico anche con la rete, in Sola lettura anche se i comandi normalmente chiedono. Un comando corrisponde quando le sue prime parole sono una voce e non contiene `;`, `&`, `\|`, `>`, `<`, un backtick né `$(`. Vuoto per impostazione predefinita. |
| `ro_binds` | — | cartelle separate da virgole, come `~/.cargo/bin, ~/.rustup` | Cartelle montate in sola lettura nella sandbox, allo stesso percorso. `~/` è la tua cartella home. Le loro cartelle `bin` vengono prima nel `PATH`. |

In `/set`, un elenco prende le parole seguenti fino all’impostazione successiva, per esempio `/set shell_allow=cargo check, cargo test`.

### Argomenti gestiti da Ferret

Ferret avvia sempre `llama-server` con il modello, `--host 127.0.0.1`, una porta libera, una chiave API casuale, `--offline`, `--no-webui`, `--jinja`, `--parallel 1` e `--no-context-shift`. `extra_args` rifiuta le opzioni che aprono il server alla rete, attivano la sua interfaccia web, i suoi strumenti o il suo agente, o caricano un altro modello, come `--host`, `--port`, `--api-key`, `-m` e `-hf`. Un’opzione che ha una propria impostazione, come `-c`, viene rifiutata indicando il nome di quell’impostazione.

### Ragionamento

| Impostazione | Opzioni | Valori | Significato |
|---|---|---|---|
| `effort` | — | `off`, `on`, `low`, `medium`, `high` | Livello di ragionamento per Ollama e llama.cpp. Si imposta nel gruppo Ragionamento delle impostazioni o con `/set effort=high`; `reasoning` e `think` sono alias. |

Alcuni modelli, come `qwen3`, ragionano prima di rispondere e ne trasmettono per primo il ragionamento. Ferret lo mostra in tempo reale in un blocco attenuato "Sta pensando…" con le ultime sei righe. Quando inizia la risposta, il blocco si riduce a una riga, "Ragionamento · N righe · Ctrl+T", e Ctrl+T lo espande. Ferret non salva il ragionamento e non lo rimanda al modello. Plan e Build lo mostrano per ogni passo; il ragionamento degli agenti delegati resta nascosto. Per risposte più rapide con un modello Ollama, disattivalo con `/set effort=off` o nelle impostazioni (Alt+S). In modalità headless, Ferret scrive l’avviso "Sta pensando…" sullo standard error quando il modello inizia a ragionare; il ragionamento stesso non viene stampato.

Scegliere un modello che accetta un livello di ragionamento apre il pannello «Seleziona il livello di ragionamento per <model>». Invio salva il livello come predefinito di quel modello per tutte le conversazioni e annulla una scelta fatta solo per la conversazione corrente. `s` lo usa solo nella conversazione corrente; viene salvato con essa e resta al ripristino. Esc torna all’elenco dei modelli. «(predefinito)» indica il valore del modello e «(attuale)» il livello in uso. I modelli senza controllo del ragionamento vengono selezionati direttamente. I livelli dipendono dal modello: gpt-oss accetta basso, medio (predefinito) e alto; i modelli di ragionamento come qwen3 accettano disattivato e attivato (predefinito attivato); gli altri non ricevono alcuna impostazione. Un livello non accettato viene adattato: attivato diventa il predefinito del modello, disattivato su gpt-oss diventa basso (gpt-oss non può smettere di ragionare), e un livello su un modello disattivato/attivato diventa attivato. Il livello effettivo è la scelta della conversazione, poi l’impostazione del modello, poi quella globale.

### Velocità e contesto

Dopo ogni risposta, la riga di stato mostra `[ Prompt: … t/s | Generation: … t/s ]`, come `llama-cli`, e il contesto in uso. Quando una conversazione non entra più nel contesto, Ferret esclude dalla richiesta i turni più vecchi e mostra un avviso. Restano nella conversazione salvata. Ferret riserva `max_tokens`, o un quarto del contesto, per la risposta.

In Plan e Build, Ferret sostituisce prima i risultati degli strumenti più vecchi con una breve nota che spiega al modello come rileggerli, mantenendo intero il risultato più recente; solo dopo esclude dei turni. Se non imposti il contesto, Plan e Build usano 8192 token. Un valore inferiore a 8192 impostato da te mostra un avviso in Plan e Build: Alt+S apre le impostazioni per aumentarlo.

`/compact` chiede al modello attuale di riassumere tutti i turni tranne gli ultimi due. Le richieste successive inviano il riassunto al posto di quei turni, e un nuovo `/compact` lo amplia. La conversazione salvata conserva tutti i messaggi; modificare o rigenerare un messaggio riassunto rimuove il riassunto.

## Permessi

`/permissions` sceglie cosa può fare Build:

- **Chiedi**: conferma gli accessi di rete e fuori dal progetto. I comandi vengono eseguiti in una sandbox Bubblewrap senza rete.
- **Automatico**: come Chiedi, e inoltre esegue con la rete e senza conferma i comandi di `shell_allow`.
- **Accesso completo**: esegue gli strumenti Build senza conferma, direttamente con il tuo account, tranne per i file fuori dalla cartella di lavoro.
- **Sola lettura**: conferma le modifiche ai file e i comandi. I comandi vedono il progetto in sola lettura; quelli di `shell_allow` vengono eseguiti senza conferma.

Eliminare un file, sovrascrivere un file modificato e qualsiasi file fuori dalla cartella di lavoro richiedono sempre conferma. All’approvazione, y o F6 consente; n rifiuta e permette di scrivere un motivo che il modello legge (Invio lo invia, F7 rifiuta senza motivo); a consente lo stesso strumento per lo stesso motivo finché non inizi o apri un’altra conversazione o cambi la cartella di lavoro; s ferma il turno. Nella sandbox, la cartella home è vuota tranne le cartelle di `ro_binds`, Cargo usa un `CARGO_HOME` temporaneo, e `/etc/ssl` e `/etc/ld.so.cache` sono disponibili. L’approvazione di una modifica o della sostituzione di un file mostra il cambiamento come diff, fino a 40 righe. Nella conversazione, per le modifiche ai file vengono mostrati solo l’operazione e il percorso; Ctrl+T mostra i risultati degli strumenti. Cambiare la cartella di lavoro riporta il permesso su Chiedi.

## File e configurazione

- Conversazioni, cronologia dei prompt (i 1000 più recenti) e risultati di `/bench` (SQLite): `$XDG_DATA_HOME/argvus/ferret/history.sqlite3` (`~/.local/share/argvus/ferret/history.sqlite3`).
- Checkpoint fuori da Git: `$XDG_STATE_HOME/argvus/ferret/checkpoints/` (`~/.local/state/argvus/ferret/checkpoints/`).
- Hook del progetto: `.agents/hooks.json` in un progetto con `AGENTS.md`.
- Modelli gestiti: `$XDG_DATA_HOME/argvus/ferret/models/`.
- Configurazione di ARGVUS: `~/.config/argvus/config/extensions.json`, sotto `ferret`:
  - `default_model`: il modello selezionato all’avvio;
  - `model_directory`: la cartella dei modelli;
  - `inference`: le impostazioni di inferenza globali;
  - `models`: i valori di ciascun modello;
  - `shell`: `allow` e `ro_binds`, le impostazioni della shell;
  - `mcp`: i server MCP, ognuno con `command`, `args`, `env` e `enabled`.

Le impostazioni salvate da versioni precedenti vengono convertite all’avvio successivo. I valori uguali ai vecchi predefiniti vengono rimossi, così valgono i predefiniti del modello. I dati in `$XDG_DATA_HOME/argvus/prompt` vengono spostati in `$XDG_DATA_HOME/argvus/ferret`.

## Risoluzione dei problemi

- **Ferret segnala che manca `argvus-ai`**: installalo con `sudo pacman -S argvus-ai`.
- **Nessuna GPU in `llama-server --list-devices`**: installa `ggml-vulkan` e il driver Vulkan della tua GPU, poi verifica `vulkaninfo --summary`.
- **`llama-server` non si avvia o esaurisce la memoria**: riduci `-ngl` o il contesto (`-c`), oppure usa `-ctk=q8_0 -ctv=q8_0`. `--device=none` usa la CPU.
- **Un modello Ollama non compare nel selettore**: scaricalo con `ollama pull` e verifica con `ollama --version` che Ollama sia 0.40 o successivo.
- **Ferret segnala che l’ultimo messaggio supera il contesto**: aumenta il contesto con `-c` o accorcia il messaggio.
