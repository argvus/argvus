---
title: Progetti
description: Il selettore di progetti e la configurazione dei progetti, tramite i progetti argvus.
---
`argvus projects` elenca e apre i tuoi progetti. È un comando in corso di elaborazione del pacchetto `argvus`, e `SUPER + O` apre il selettore.

## Comandi

```text
argvus projects [--gui|--tui]      sceglie un progetto (SUPER + O), nell'interfaccia scelta
argvus projects open SELECTOR      open a project by position, full path or unique name
argvus projects add [--root] DIR   add a project, or a root holding projects
argvus projects remove DIR         remove a project or root
argvus projects list               print configured roots and paths
argvus projects pick [PROMPT]      print the path picked from the list, for other tools
```
## Interfaccia

`argvus projects` apre l'elenco nell'interfaccia scelta in Control Center → Aspetto → Stile dell'applicazione → Interfacce delle applicazioni → **ARGVUS Projects** (TUI di default). `--gui` e `--tui` ne scelgono una per una singola esecuzione. `argvus projects pick` segue la stessa preferenza.

La TUI si apre in una finestra fluttuante di 1060×700. Digitare filtra; ↑ e ↓ selezionano; Tab e Shift+Tab passano tra elenco e pulsanti; ← e → si spostano tra i pulsanti; Invio esegue il pulsante attivo; Esc chiude. Anche clic e rotellina del mouse funzionano. Il pannello dei dettagli mostra il percorso, il branch Git e la scorciatoia. I pulsanti sono **Apri** e **Copia percorso**.

## Cos'è un progetto

Un progetto è una directory elencata nella configurazione (`/projects/paths`), o una sottodirectory di una root elencata in `/projects/roots`. Al massimo nove progetti sono elencati: i numeri dei collegamenti `SUPER + CTRL + N`. Aprire un progetto concentra lo spazio di lavoro di Hyprland. La prima volta che si apre un progetto, ARGVUS avvia un terminale e l'editor impostato in `/projects/editor` al suo interno.

La configurazione viene letta e scritta tramite `argvus config`, quindi il Centro di Controllo e la shell vedono la stessa lista.

## Spazi di lavoro del progetto e la barra delle applicazioni

Open project workspaces appear in the workspace row. The active project shows its friendly label, path and shortcut in the tooltip. Inactive project workspaces stay hidden; the suitcase icon continues to list open projects across monitors.

Passa il puntatore sulla cartella Progetti accanto ad Agenti IA nelle Utilità per vedere i progetti aperti su tutti i monitor. Fai clic su un progetto per passare alla sua area di lavoro.

Il percorso della directory canonica determina un'identità stabile dello spazio di lavoro; cambiare l'ordine della lista cambia il collegamento, non lo spazio di lavoro. I progetti con lo stesso nome di directory restano separati e i collegamenti simbolici alla stessa directory vengono deduplicati. Il lancio di terminali e editor punta esplicitamente allo spazio di lavoro del progetto. Gli editor che riutilizzano un processo/finestra esistente possono mantenere il comportamento dello spazio di lavoro proprio di quell'applicazione.

Gli spazi di lavoro aperti prima dell'aggiornamento mantengono le finestre esistenti e i nomi nativi. Aprire un progetto dopo l'aggiornamento utilizza la sua nuova identità derivata dal percorso; chiudere le vecchie finestre del progetto quando conveniente. Non viene tentata alcuna associazione o spostamento automatico perché un vecchio nome non identifica la directory in modo affidabile. In caso di nomi di directory duplicati, utilizzare il selettore, un numero o il percorso canonico completo anziché un nome ambiguo.

Aprire un progetto rigenera `$XDG_RUNTIME_DIR/argvus/project-workspaces.json` in modo atomico dalla lista di progetti configurata e dalle traduzioni. Questi sono metadati di sessione per etichette e suggerimenti degli spazi di lavoro, non configurazione; non modificarli. Riaprire un progetto dopo aver modificato la lista o la lingua per aggiornare le sue etichette. Aggiornare sia `argvus` che `argvus-shell`, oltre alla configurazione `argvus-shell`, per questa integrazione.

## Progetti

`argvus projects list --resolved` → `argvus launcher`

Il lanciatore principale usa Quickshell/QML con un motore locale Rust per applicazioni, finestre, impostazioni, azioni, progetti, host SSH, file e scorciatoie. L’indicizzazione è inizialmente disattivata e richiede cartelle scelte esplicitamente. Indicizza solo nomi e percorsi, mai il contenuto. I file recenti dipendono dal registro XDG. I file nascosti sono esclusi per impostazione predefinita e i collegamenti simbolici alle cartelle non vengono seguiti.

`Super + O` apre il selettore nell’interfaccia scelta (TUI di default). **Cerca per nome o percorso**. `↑` / `↓` · `Enter` · `Esc`
