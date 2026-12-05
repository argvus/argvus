# ARGVUS Ferret

ARGVUS Ferret offre chat locale con modelli GGUF e Ollama. Installa il pacchetto facoltativo `argvus-ai` per renderlo disponibile nel launcher e nel menu IA.

```bash
argvus ferret
argvus ferret --workspace /path/to/project
```

```text
/models
```

`Enter` invia · `Shift+Enter` nuova riga · `F2` Avvisi · `?` scorciatoie · `← / /resume` conversazioni.

Ogni avvio apre una nuova conversazione. Usa `/sessions` per riprenderne una. Invio conferma il cambio di directory ed Esc annulla.

- Directory di lavoro — `/cd ../` · `!pwd`
- Elimina conversazione — `/sessions` → `Ctrl+D` → `Ctrl+D`
- Cronologia di input — `↑` / `↓`
- Cancella / Esci — `Ctrl+C` / `Ctrl+C Ctrl+C`
- `.agents/skills/example/SKILL.md` → `$example`

Digita `/` per filtrare i comandi e premi Tab per completare. Un comando come `!pwd` usa la shell locale. Il risultato (fino a 32 KiB) viene salvato nella conversazione e inviato al modello con il messaggio successivo. Esc interrompe il comando.

Il testo va a capo automaticamente fino a sei righe visibili. Accanto agli avvisi appare la modalità attuale (Chat, Plan o Build). Shift+Tab passa da una modalità all’altra e `/chat`, `/plan` e `/build` ne scelgono una.

`?` → `Ctrl+T` · `F3` · `PgUp` / `PgDn` · `@path/to/file` · `Alt+M` (`/models`)

Il selettore si apre in basso. Un punto indica il modello attivo. La seconda colonna mostra i metadati GGUF o i dettagli Ollama disponibili.

L’output della shell appare compresso sotto il comando. Ctrl+T lo espande. I suggerimenti usano AGENTS.md e la cartella delle skill del progetto.

La conversazione mostra Markdown formattato con evidenziazione della sintassi per i blocchi di codice riconosciuti. I delimitatori dei blocchi e i segni dei titoli restano visibili. `Ctrl+O` copia il Markdown originale con delimitatori e linguaggio.

Plan può consultare i file. F6 avvia la proposta in Build, che può creare e modificare file. Ctrl+T mostra i risultati.

Elimina file / Sovrascrivi file modificato → `F6` Approva · `F7` Rifiuta.

`/sessions` · Dettagli sessione · ↑/↓ · Enter · Esc · n · Ctrl+D ×2.

`F2` — Avvisi. k Mantieni · Esc Ignora · Ctrl+O Copia.

`/permissions` — Permessi

- **Chiedi** — Conferma accessi esterni e di rete.
- **Automatico** — Consenti una richiesta di rete predefinita.
- **Accesso completo** — Esegui gli strumenti Build senza conferma.
- **Sola lettura** — Conferma le modifiche ai file.

Per le modifiche ai file vengono mostrati solo l’operazione e il percorso.

## Sessioni e impostazioni

Le nuove conversazioni iniziano in Chat, che invia solo i tuoi messaggi e i valori che hai impostato, come `llama-cli` e `ollama run`: niente strumenti né istruzioni di Ferret. Plan legge i file e propone un piano in Markdown, mentre Build può modificare i file. Ogni conversazione conserva la propria modalità; quelle meno recenti si aprono in Chat. `/regen` rigenera l’ultima risposta e `/clear` avvia una nuova conversazione.

- Sessioni (SQLite) — `$XDG_DATA_HOME/argvus/ferret/history.sqlite3` (`~/.local/share/argvus/ferret/history.sqlite3`).
- Modelli gestiti — `$XDG_DATA_HOME/argvus/ferret/models/`.
- Configurazione condivisa di ARGVUS — `~/.config/argvus/config/extensions.json` → `ferret.default_model`, `ferret.model_directory`, `ferret.inference`, `ferret.models`.

`$XDG_DATA_HOME/argvus/prompt` → `$XDG_DATA_HOME/argvus/ferret`.

## Impostazioni di inferenza

`Alt+S`, `/settings` o `/set` senza argomenti apre la schermata delle impostazioni. I valori non impostati usano i predefiniti del modello e del runtime, come con `llama-cli` e `ollama run`. Ferret imposta solo il contesto, di 4096 token per impostazione predefinita.

- `/set -c=2048 -t=4 -ngl=4 --temp=0.7` imposta i valori con le opzioni di llama.cpp o con nomi lunghi come `context=2048`. `/set reset --temp` e `/set reset all` li cancellano. Con un modello Ollama, `-c`, `-t` e `-ngl` impostano `num_ctx`, `num_thread` e `num_gpu`.
- La schermata mostra ogni valore, la sua opzione e la sua origine. `Tab` alterna tra i valori globali e quelli del modello attuale. `Ctrl+S` salva e `Ctrl+O` copia il comando `llama-server` equivalente o le opzioni di Ollama.
- Cambiare un valore di avvio riavvia `llama-server` al messaggio successivo. `extra_args` passa altre opzioni di `llama-server`, tranne quelle che aprono la rete o sostituiscono il modello.
- Dopo ogni risposta, la riga di stato mostra `[ Prompt: … t/s | Generation: … t/s ]` e il contesto in uso.
- La forma posizionale `/set Vulkan0 3 4 2048 0.7 512 0.95 40 1.1 -` funziona ancora ma è deprecata. Le impostazioni salvate vengono convertite all’avvio successivo e i valori predefiniti non vengono più inviati.
