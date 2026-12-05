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

Il testo va a capo automaticamente fino a sei righe visibili. Durante la pianificazione, Plan mode appare accanto agli avvisi. Shift+Tab cambia modalità.

`?` → `Ctrl+T` · `F3` · `PgUp` / `PgDn` · `@path/to/file` · `Alt+M` (`/models`)

Il selettore si apre in basso. Un punto indica il modello attivo. La seconda colonna mostra i metadati GGUF o i dettagli Ollama disponibili.

L’output della shell appare compresso sotto il comando. Ctrl+T lo espande. I suggerimenti usano AGENTS.md e la cartella delle skill del progetto.

La conversazione mostra Markdown formattato con evidenziazione della sintassi per i blocchi di codice riconosciuti. `Ctrl+O` copia il Markdown originale con delimitatori e linguaggio.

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

Le sessioni iniziano in Build. Plan legge i file e propone un piano in Markdown.

- Sessioni (SQLite) — `$XDG_DATA_HOME/argvus/ferret/history.sqlite3` (`~/.local/share/argvus/ferret/history.sqlite3`).
- Modelli gestiti — `$XDG_DATA_HOME/argvus/ferret/models/`.
- Configurazione condivisa di ARGVUS — `~/.config/argvus/config/extensions.json` → `ferret.default_model`, `ferret.model_directory`, `ferret.inference`.

`$XDG_DATA_HOME/argvus/prompt` → `$XDG_DATA_HOME/argvus/ferret`.
