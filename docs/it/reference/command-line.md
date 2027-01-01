---
title: Linea di comando
description: Il comando argvus, i suoi sottocomandi, i flag mantenuti per le associazioni di tasti e dove ciascuno di essi viene eseguito.
---
`/usr/bin/argvus` è il punto di accesso pubblico di ARGVUS. È un programma Rust costruito dal crate `argvus-cli`. Ogni sottocomando viene eseguito all'interno di quel programma, esegue un eseguibile di supporto dalla directory dei comandi oppure esegue uno script confezionato.

Esegui `argvus --help` per l'elenco installato con la tua versione. I sottocomandi sono scritti senza il prefisso `--`. Le forme `--` vengono mantenute solo quando un collegamento da tastiera o una voce del desktop le utilizza.

## Dove viene eseguito ogni comando

- **In-process:** il comando è una libreria del workspace e viene eseguito all'interno di `argvus`. Non esiste un eseguibile separato. Questi sono `config`, `theme`, `i18n`, `keys`, `gpg`, `projects`, `ssh`, `terminal`, `system-monitor`, `network`, `bluetooth`, `focus status`, `widget-telemetry`, `tui-terminal`, `sensors` e `setup`.
- **Assistente:** un eseguibile separato in `/usr/lib/argvus/commands/`, installato dal pacchetto `argvus`. Si tratta di `control-center` (applicazione terminale), `argvus-du` (lanciato con `argvus du`) e le applicazioni GTK 4 `taskbar-calendar`, `removable-devices`, `focus` e `clock`.
- **Eseguibile privato:** un eseguibile che un altro pacchetto installa in `/usr/lib/argvus/commands/`. `argvus` lo avvia solo. Questi includono `session`, `start`, `tty`, `sessionctl`, `launcher`, `snippets`, `git`, `app-profiles-yazi-keymap`, `notifications`, `displayctl`, `firewall`, `accounts`, `taskbar-actions` e i punti di ingresso `greeter-*`.
- **Script:** uno script di shell in pacchetto eseguito con `/bin/sh`. Questi sono i comandi dello script Hyprland elencati di seguito.

`ARGVUS_COMMANDS_DIR` cambia la directory dei comandi, per test e controlli `DESTDIR`. Un eseguibile privato che non viene trovato viene cercato su `PATH`.

## Una finestra per applicazione

La maggior parte delle applicazioni ARGVUS mantiene una sola finestra. Avviarla di nuovo non apre una seconda finestra. Se la finestra è già aperta, Hyprland la mette a fuoco (passando al suo workspace se si trova su un altro) e il nuovo comando termina senza aprire nulla. Questo vale per:

- i selettori in terminale avviati con `argvus launcher`, `clipboard`, `snippets`, `calculator`, `wallpapers`, `ai-agents` e `weather --tui`;
- gli overlay GTK `argvus clipboard --gui` e `argvus weather --gui`. Sono overlay layer-shell senza un workspace proprio, quindi una seconda chiamata non fa nulla: non apre una copia e non chiude la prima. `argvus weather-location` ha un proprio lock;
- `argvus control-center` e `argvus game-snake`;
- i pacchetti indipendenti `argvus-connect`, `argvus-todo`, `argvus-backup` e `argvus-wellness`, che applicano la stessa regola nei propri repository.

Fuori da Hyprland non si può trovare alcuna finestra: decide il file di lock `argvus-<name>.lock` in `$XDG_RUNTIME_DIR` (o `/tmp` se la variabile non è impostata).

Eccezioni: `argvus ferret` può aprire più finestre. `argvus viewer` apre una nuova finestra a ogni avvio. Anche `argvus files` apre una nuova finestra a ogni avvio. `argvus terminal`, `argvus spf` e `argvus yazi` non sono limitati a una finestra.

## Sottocomandi

| Comando | Corre | Note |
| --- | --- | --- |
| `argvus config ...` | In elaborazione | Modello di configurazione e strumenti. Raggiunto anche da `theme-switch` e `effects-toggle`. |
| `argvus theme ...` | In elaborazione | `apply ID` è l'interruttore del tema (lo stesso di `theme-switch`). Costruzioni del tema: `list` i temi installati, `check DIRECTORY` un tema rispetto ai modelli installati, `render ID [--variant sticky\|spaced] [--accent #RRGGBB] [--output DIRECTORY]`. Vedi [Aspetto e temi](/docs/developer-guide/subsystems/appearance-and-themes/). |
| `argvus i18n ...` | In elaborazione | Traduzioni: `get DOMAIN KEY [name=value...]`, `locale`, `list`, `validate [LOCALE]`. |
| `argvus keys ...` | In elaborazione | Gestore chiavi SSH. `gpg` è un alias per i sottocomandi GPG. |
| `argvus gpg ...` | In elaborazione | Chiavi GPG: `list`, `status`, `generate`, `export-public`, `export-private`, `import`, `import-private`, `delete`, `edit`, `keyserver`. |
| `argvus projects ...` | In lavorazione | Selettore di progetti, nell'interfaccia scelta per ARGVUS Projects (`--gui` o `--tui` per una singola esecuzione). |
| `argvus ssh ...` | In lavorazione | Selettore di host SSH, nell'interfaccia scelta per ARGVUS SSH: `[--gui\|--tui]`, `open HOST`, `list`. Tranne per `list`, richiede il servizio SSH (`sshd.service` o `sshd.socket`) attivo. |
| `argvus terminal ...` | In lavorazione | Il profilo del terminale ARGVUS. |
| `argvus system-monitor ...` | In lavorazione | Il monitor di sistema btop; `--gpu` seleziona solo le schede GPU, e `--panel [--cpu|--mem|--gpu]` lo incorpora nella shell TUI di ARGVUS. |
| `argvus du` | Helper (applicazione terminale) | Apre l'ARGVUS Disk Usage Analyzer in una finestra dedicata di Kitty ed esegue ncdu. |
| `argvus network ...` | In lavorazione | Stato e controlli di NetworkManager (`networkctl` viene mantenuto come alias). |
| `argvus bluetooth ...` | In lavorazione | Stato e controlli del Bluetooth (`bluetoothctl` viene mantenuto come alias). |
| `argvus widget-telemetry block ...` | In lavorazione | Il blocco di telemetria di Taskbar. Questo è il percorso principale della barra. |
| `argvus widget-telemetry toggle ...` | In lavorazione | Attiva e disattiva i blocchi di telemetria, e ne gestisce l'ordine. |
| `argvus game-snake` | Eseguibile privato | Il gioco del serpente nel terminale, dal progetto indipendente `argvus-game-snake`, un pacchetto opzionale. Fuori da un terminale ne apre uno. |
| `argvus connect` | Eseguibile privato | ARGVUS Connect, Google Drive come cartella in lettura e scrittura, dal pacchetto indipendente `argvus-connect`, un pacchetto opzionale. Se non è installato, il comando si interrompe e mostra come installarlo (`sudo pacman -S argvus-connect`). Forme: `argvus connect [--gui\|--tui\|status\|login\|logout\|mount\|unmount\|sync]`. |
| `argvus todo` | Eseguibile privato | ARGVUS TODO, gestore di attività locale (progetti, sezioni e attività) con finestra GTK e TUI, dal pacchetto indipendente `argvus-todo`, un pacchetto opzionale. Se non è installato, il comando si interrompe e mostra come installarlo (`sudo pacman -S argvus-todo`). Forme: `argvus todo [--gui\|--tui\|quick-add\|backup\|backups\|verify\|restore\|export-json\|import-json]`. Tutti gli argomenti vengono inoltrati senza modifiche. |
| `argvus backup` | Eseguibile privato | ARGVUS Backup, strumento di backup basato su restic con finestra GTK e TUI, dal pacchetto indipendente `argvus-backup`, un pacchetto opzionale. Se non è installato, il comando si interrompe e mostra come installarlo (`sudo pacman -S argvus-backup`). Forme: `argvus backup [--gui\|--tui\|quick\|presets\|run\|snapshots\|restore\|status]`. Tutti gli argomenti vengono inoltrati senza modifiche. |
| `argvus wellness` | Eseguibile privato | ARGVUS Wellness, promemoria per pause dello sguardo, acqua e movimento, con finestra GTK e TUI, dal pacchetto indipendente `argvus-wellness`, un pacchetto opzionale. Se non è installato, il comando si interrompe e mostra come installarlo (`sudo pacman -S argvus-wellness`). Forme: `argvus wellness [--gui\|--tui\|status\|hydration\|break\|done\|snooze\|skip\|pause\|resume\|stats]`. Tutti gli argomenti vengono inoltrati senza modifiche. |
| `argvus viewer` | Eseguibile privato | ARGVUS Viewer, visualizzatore di immagini e PDF con finestra GTK, dal pacchetto indipendente `argvus-viewer`, che `argvus` installa come dipendenza. Se non è installato, il comando si interrompe e mostra come installarlo (`sudo pacman -S argvus-viewer`). Forme: `argvus viewer [--fullscreen] [--slideshow] [--page NUMBER] [PATH...]`. Tutti gli argomenti vengono inoltrati senza modifiche. |
| `argvus files` | Eseguibile privato | ARGVUS Files, gestore di file con finestra GTK 4, dal pacchetto indipendente `argvus-files`, che `argvus` installa come dipendenza. Se non è installato, il comando si interrompe e mostra come installarlo (`sudo pacman -S argvus-files`). Forme: `argvus files [--select] [--split] [PATH...]`. Tutti gli argomenti vengono inoltrati senza modifiche. |
| `argvus wallpapers [--gui\|--tui]` | Dispatcher → finestra GTK o galleria del terminale | ARGVUS Wallpapers, la galleria degli sfondi. Senza opzioni apre l’interfaccia scelta per ARGVUS Wallpapers in Interfacce delle applicazioni (per impostazione predefinita la galleria del terminale); `--tui` apre la galleria del terminale e `--gui` la finestra GTK, per una sola esecuzione. |
| `argvus firewall` | Eseguibile privato | ARGVUS Firewall, il firewall di questo computer, con finestra GTK e TUI, dal pacchetto `argvus-firewall`. Senza comando apre l'interfaccia scelta per ARGVUS Firewall. Forme: `argvus firewall [--gui\|--tui]`, `on [--yes]`, `off`, `status [--json]`, `rules`, `apply FILE [--yes]`, `export`. |
| `argvus control-center [page]` | Helper (applicazione da terminale) | Apre il Centro di Controllo o mette a fuoco la finestra già aperta. |
| `argvus welcome [--if-needed]` | Dispatcher → Centro di Controllo | Apre la pagina di Benvenuto integrata nel Centro di Controllo. `--if-needed` si apre una volta sola a meno che i record di progresso per utente non indichino che la Benvenuto sia già stata mostrata, completata o chiusa. |
| `argvus taskbar-calendar [args]` | Applicazione GTK 4 | Predefinito su `toggle`. |
| `argvus removable-devices [args]` | Applicazione GTK 4 | Predefinito su `menu`. |
| `argvus focus [--toggle] [--start\|--pause] [--x X --y Y] [--bar-bottom PX --bar-right PX]` | Applicazione GTK 4 | Popup di focus ARGVUS. Un'istanza per sessione. |
| `argvus focus status --taskbar [--follow]` | In lavorazione | Emette l'indicatore della barra delle applicazioni Focus come JSON di Taskbar; `--follow` trasmette le modifiche senza caricare GTK. |
| `argvus capture ...` | Eseguibili privati | Acquisizioni dello schermo, registrazione dello schermo, lettura del testo e cronologia delle acquisizioni. Vedi [ARGVUS Capture](#argvus-capture). |
| `argvus clock [--toggle] [--background] [--page PAGE] [--x X --y Y] [--bar-bottom PX --bar-right PX]` | Applicazione GTK 4 | Popup dell'orologio ARGVUS. Un'istanza per sessione; `--background` mantiene gli allarmi attivi senza un popup. |
| `argvus loading-theme ...` | Pacchettizzato `splash` a `/usr/lib/argvus/loading-theme/splash` | Il sovrapposizione dei ricaricamenti diretti della sessione; un cambio tema non lo utilizza. |
| `argvus session`, `start`, `tty`, `sessionctl` | Eseguibili privati | Punti di ingresso della sessione e controllore della sessione. |
| `argvus greeter`, `greeter-session`, `greeter-tui`, `greeter-setup` | Eseguibili privati | Punti di ingresso del greeter. |
| `argvus accounts` | Eseguibili privati | Strumenti per account. |
| `argvus launcher`, `snippets`, `git` | Eseguibili privati | Strumenti di avvio e selezione. |
| `argvus tui-terminal` | In-process | Wrapper del terminale per applicazioni TUI. |
| `argvus sensors` | In-process | Panoramica della temperatura in tempo reale da `sensors -j`. |
| `argvus virtualization [environment]` | In-process | Mostra l'hypervisor di questa macchina, oppure `none` su hardware fisico. `environment` mostra le variabili di sessione per le macchine virtuali (`ARGVUS_VIRTUALIZATION`, `ARGVUS_VM_RENDERER`, `AQ_NO_MODIFIERS` e, con il rendering software, `LIBGL_ALWAYS_SOFTWARE` e `ARGVUS_LOW_POWER`). Vedi [Macchine virtuali](/docs/user-guide/virtual-machines/). |
| `app-profiles-yazi-keymap` | Eseguibile privato | Assistente per la mappatura dei tasti. |
| `argvus notifications`, `displayctl`, `taskbar-actions` | Eseguibili privati | Notifiche, visualizzazione e azioni nella barra delle applicazioni. |
| `argvus setup [options]` | In-process | Copia i valori predefiniti confezionati nella configurazione dell'utente. Vedi sotto. |

L’indicatore delle notifiche segue la modalità Non disturbare di Dunst con `argvus notifications taskbar --follow`. Se il monitoraggio tramite eventi non è disponibile, la barra delle applicazioni usa il comando di stato esistente ogni due secondi.

L’indicatore di registrazione riceve lo stato da `argvus capture video status --taskbar --follow`, una riga JSON per ogni cambiamento. Se il monitoraggio degli eventi non è disponibile, la barra delle applicazioni esegue `argvus capture video status` ogni secondo.

Gli argomenti vengono inoltrati senza modifiche, inclusi gli spazi e i valori vuoti. L'input standard, l'output, l'errore, i segnali e lo stato di uscita appartengono al comando che viene eseguito. Un nome sconosciuto fallisce mostrando un suggerimento per eseguire `argvus --help`. Un comando eseguito in-process rifiuta un argomento che non è valido UTF-8 (stato di uscita 2) invece di passare un valore alterato; i comandi che eseguono un programma separato ricevono i byte senza modifiche.

## Flag e alias

Questi nomi esistono affinché keybindings, voci del desktop e script più vecchi continuino a funzionare. Preferire la forma con sottocomando nel nuovo codice.

| Flag o alias | Equivalente |
| --- | --- |
| `--control-center`, `--about`, `--default-apps` | `control-center` (con pagine `about` e `apps`) |
| Pagina `--displays`, `--monitors` | `control-center displays` |
| `--network-interfaces` | `control-center network interfaces` |
| `--printers` (`argvus printers`) | `control-center printers` |
| `--system-monitor`, `--terminal`, `--game-snake` | `system-monitor`, `terminal`, `game-snake` |
| `--calendar`, `--removable-devices`, `--storage` | `taskbar-calendar`, `removable-devices` |
| `--focus`, `--clock` | `focus`, `clock` |
| `--spf`, `--superfile` | il file manager (`spf`) |
| `--yazi`, `--yazy` | il browser dei file (`yazi`) |
| `--setup` | `setup` |
| `--start-desktop` | avvia `tty` (nessun argomento viene inoltrato) |
| `--version`, `-V`, `version` | stampe `ARGVUS <version>` |
| `help`, `--help`, `-h` | stampa l'utilizzo |
| `networkctl`, `bluetoothctl` | `network`, `bluetooth` |
| `widget-telemetry-toggle`, `widget-telemetry-block` | `widget-telemetry toggle`, `widget-telemetry block` |
| `theme-switch` | `config theme-apply` |
| `effects-toggle` | `config effects` |

Il Centro di controllo accetta i flag di pagina legacy come primo argomento e li associa ai nomi delle pagine. Esempi: `--apps` diventa `apps`, `--keyboard-layout` diventa `locale` e `--hostname` diventa `system`.

## Comandi script Hyprland

Questi eseguono script pacchettizzati e sono utilizzati dalla configurazione di Hyprland:

`scratchpad`, `spaces-switch`, `toggle-sidebar`, `brightness-switch`, `toggle-mode`, `keep-awake [status|status-json|on|off|toggle]`, `hypr-power-menu`.

`argvus hypr-screenshot` è il nome precedente di `argvus capture`, e le sue opzioni vengono tradotte in `argvus capture`. Una copia utente di `hypr-screenshot.sh` sostituisce solo questo percorso. Vedi [ARGVUS Capture](#argvus-capture).

Uno script nella configurazione dell'utente sostituisce quello pacchettizzato. Ordine di ricerca: la copia della configurazione dell'utente, poi la copia dei dati ARGVUS, poi la copia dello stato, poi la copia generata, e solo allora il file pacchettizzato sotto `/usr/share/argvus`.

## ARGVUS Emoji

`.desktop`: `/usr/share/applications/argvus-emoji.desktop` · `Exec=argvus emoji-picker` · `Icon=argvus-emoji`.

`argvus emoji-picker` (`Super + .`). ←↑↓→  Tab   / Cerca per nome o parola chiave   Enter Inserisci   Ctrl+C Copia   Ctrl+D Preferiti   Esc.

Il selettore si apre su Tutti. Le frecce sinistra e destra cambiano categoria. Nella versione da terminale (`--tui`) Tab fa scorrere il focus tra l'elenco, Inserisci, Copia e Preferita; Maiusc+Tab torna indietro. Invio esegue il pulsante in focus; dall'elenco inserisce l'emoji. Con un pulsante in focus, le frecce sinistra e destra scelgono la tonalità della pelle. Le frecce su e giù scorrono l'elenco delle emoji.

## Esempi

```sh
argvus control-center displays
argvus taskbar-calendar toggle
argvus widget-telemetry block header system
argvus widget-telemetry toggle status
argvus i18n get widget-telemetry label.device
argvus config get /appearance/theme
argvus network status
argvus bluetooth status
argvus gpg list
```
## Configurazione

`argvus setup` copia i valori predefiniti confezionati da `/usr/share/argvus/<app>` in `~/.config/argvus/data/<app>`, in modo che tu possa personalizzarli. Non modifica mai i file confezionati.

```sh
argvus setup --copy <app>          # copy one packaged app
argvus setup --copy-all            # copy every packaged app directory
argvus setup --copy <app> --force  # back up the existing destination first
argvus setup --copy <app> --dry-run
```
Una destinazione che esiste già viene segnalata e lasciata intatta, a meno che non sia fornito `--force`. Con `--force`, la directory esistente viene rinominata in `<name>.bak-<timestamp>` prima della copia.

L'app `argvus` è speciale: copia il contenuto della sua directory pacchettizzata nella radice di configurazione. Poiché la radice di configurazione esiste già quando viene eseguita l'installazione, `--copy argvus` ha bisogno di `--force` nel codice corrente.

L'installazione valida ogni opzione prima di modificare qualsiasi cosa. I nomi delle app non validi (vuoti, che iniziano con `.` o che contengono `/`) vengono respinti.

## Sessione e ricarica

`SUPER + SHIFT + R` esegue `argvus sessionctl reload`. Il controller di sessione applica la configurazione generata e riavvia solo i componenti di sua proprietà. Non copia `/usr/share/argvus` nella directory home e non sostituisce un file JSON malformato.

## Luce notturna

Apri **Desktop e Input > Schermi > Luce Notturna** oppure esegui `argvus control-center displays night-light`. Configura temperatura, attivazione manuale e orari locali fissi tramite `argvus config display night-light`. Vedi [Luce Notturna](/docs/user-guide/night-light/) per comandi, stato e requisiti di esecuzione.

`argvus tui-terminal --frame TITLE FOOTER COMMAND [ARG...]` esegue un comando interattivo all'interno del frame terminale condiviso ARGVUS. Ctrl+E chiude il frame; il chiamante fornisce il footer localizzato. Usa questo all'interno di un terminale, oppure come comando passato a `argvus tui-terminal --term kitty -- ...`. Il frame cattura sempre il mouse e conserva 10.000 righe di cronologia. Quando il comando richiede la segnalazione del mouse, il frame inoltra clic, trascinamenti ed eventi della rotella. Altrimenti la rotella scorre la cronologia del frame per un comando nella schermata principale (l'intestazione mostra “↑ N”, il numero di righe scorse indietro), e invia tasti freccia a un comando a schermo intero. Un trascinamento con il pulsante sinistro seleziona il testo nell'area del contenuto e lo copia negli appunti quando il pulsante viene rilasciato. Premere un tasto o incollare torna alla schermata in tempo reale.

`argvus tui-terminal --term kitty --profile ai-agents` utilizza una configurazione Kitty dedicata con schede nascoste e solo scorciatoie per gli appunti. Il chiamante fornisce il comando e il titolo; la posizione della finestra è gestita dalla regola Hyprland per la classe `argvus-ai`.

## Lanciatore e ricerca

`argvus control-center launcher` · `argvus launcher`

`argvus config get /launcher --effective`

Configura ricerca: Preferiti, Mostra file recenti, Indicizza nomi dei file, Cartella indicizzata, Cartella esclusa, Sospendi indicizzazione, Includi file nascosti, Riduci animazioni.

`argvus launcher-engine serve`: JSON Lines. `argvus control-center --search-catalog`: JSON. `argvus control-center --search-id ID`. `argvus projects list --resolved`.

Apri dal lanciatore di applicazioni: **ARGVUS Theme Selector** · **ARGVUS Layout Mode**.

**ARGVUS Layout Mode** (`argvus layout-mode-menu`) (SUPER + Shift + M). Scegli la modalità, la disposizione delle finestre e la posizione della barra delle applicazioni. **Tab**: Sticky / Spaced ⇄ Tile / Floating · Top / Bottom. **↑ / ↓ / ← / →**: Seleziona. **Enter**: Applica. **Esc**: Chiudi. L’applicazione di un layout mantiene lo sfondo attuale.

Le applicazioni avviate dai selettori mostrano il progresso nel selettore, senza schermata di caricamento della sessione. I modi preparano la posizione finale della barra prima del ricaricamento; i riavvii necessari sono raggruppati in una transazione systemd.

`argvus-lifecycle` · `SUPER + Esc`

`argvus lock` · Hyprlock

ARGVUS Lifecycle segue il raggio effettivo degli angoli e la sfocatura globale di Hyprland. Usa sempre una dissolvenza quando le animazioni sono attive.

Quando Lifecycle è aperto, blocca clic e scorrimento sul desktop su tutti i monitor e sospende le normali scorciatoie di Hyprland.

## ARGVUS Keybindings

`argvus keybindings` · `SUPER + Shift + ?`

`↑ / ↓` Sfoglia · `Tab` Cambia pannello · `/` Ricerca · `Esc` Chiudi

Gli angoli del pannello seguono l’arrotondamento impostato nel Centro di controllo o nel selettore di modalità.

**ARGVUS Appunti** · `argvus clipboard` · `Super + H` · `↑` `↓` (Naviga) · `/` (Cerca) · `Enter` (Copia) · `Delete` (Cancella cronologia) · `Esc` (Chiudi)

**ARGVUS Appunti (TUI)** · `argvus clipboard --tui` · `↑` `↓` (Naviga) · Digita (Cerca) · `Enter` (Copia) · `Ctrl+D` (Cancella cronologia) · `Esc` (Chiudi)

**ARGVUS Tempo di blocco** · `argvus idle-timeout` · `Super + Shift + L` · `↑` `↓` (Naviga) · `Enter` (Seleziona) · `Esc` (Chiudi)

**ARGVUS Tempo atmosferico** · `argvus weather` · `Super + Shift + W` · Ora · Prossime 24 ore · 7 giorni

- `argvus weather --gui` · Oraria / Giornaliera · Tab Schede · ←/→ Naviga · R Aggiorna · L Località · U Unità di temperatura · Esc Chiudi
- `argvus weather --tui` · Ora / Prossime 24 ore / 7 giorni · `Tab` / `← →` Schede · `↑ ↓` Scorri · `R` Aggiorna · `L` Località · `Esc` Chiudi

Località · `argvus weather-location`

**Azioni** → **Unità di temperatura** · `Enter` · °C ↔ °F

## ARGVUS Generatore di password

**ARGVUS Generatore di password** · `argvus password-generator` · `Super + Shift + P` · Lanciatore → **ARGVUS Password Generator**

Control Center → Aspetto → Stile dell'applicazione → Interfacce delle applicazioni → ARGVUS Password Generator · TUI (Predefinito) / GTK

- **Casuale** · 8–100 caratteri · Numeri · Simboli
- **Parole** · 3–20 parti · Inizia con una maiuscola · Usa parole intere
- **PIN** · 3–12

`↑` `↓` / `Tab` Naviga · `←` `→` Scegli il tipo di password / Caratteri / Parti · `Enter` / `Space` Attiva/disattiva

`C` **Copia password** · `R` **Genera un’altra password** · `Esc` Chiudi

### ARGVUS Emoji / ARGVUS Clipboard

```sh
argvus emoji-picker --tui
argvus emoji-picker --gui
argvus clipboard --tui
argvus clipboard --gui
```

### ARGVUS Launcher (TUI)

```sh
argvus launcher --tui
argvus launcher --gui
```

### ARGVUS AI Agents / ARGVUS Removable Devices (TUI)

```sh
argvus ai-agents --tui
argvus-ai uninstall --tui
argvus removable-devices --tui
argvus removable-devices --tui devices
```

Invio apre l’agente in una finestra separata e chiude il selettore.

### ARGVUS Calculator (TUI)

```sh
argvus calculator --tui
argvus calculator --gui
```

- `F2` · ⚙
- `F3` · Cronologia

### ARGVUS Snippets (TUI)

```sh
argvus snippets --tui
argvus snippets --gui
```

### ARGVUS Wallpapers (TUI)

```sh
argvus wallpapers --tui
argvus wallpapers --gui
```

Le frecce spostano la selezione; `/` o la digitazione cerca; `Invio` seleziona; `Tab` passa tra ricerca e griglia; `Esc` cancella la ricerca, torna indietro e poi chiude.

### ARGVUS TUI

Le applicazioni TUI di ARGVUS si aprono in finestre flottanti centrate e senza schede. Il Launcher sfoca lo sfondo quando trasparenza e sfocatura sono attive.

**ARGVUS Emoji (TUI)** · 110 × 28 celle

`Enter` Inserisci · `Ctrl+C` Copia

Fai clic su una categoria, su un emoji, sulla sua stella o su un pulsante; la rotella del mouse scorre l’elenco.

## ARGVUS Capture

```text
argvus capture
argvus capture image [region|window|monitor|all] [--delay SECONDS] [--cursor] [--copy|--save|--annotate]
argvus capture video [toggle|stop|status] [region|window|monitor]
argvus capture text [region|window|monitor] [--lang LANGUAGE] [--stdout]
argvus capture history [--gui|--tui]
argvus capture video status --taskbar --follow
```

`argvus capture` apre l’overlay. Una `region` apre l’overlay nella modalità corrispondente. `window`, `monitor` e `all` agiscono subito: `image` scatta l’immagine, `video toggle` avvia o mette in pausa la registrazione, e `text` legge il testo. `video stop` salva la registrazione. `video status` stampa una riga di stato, e `video status --taskbar --follow` trasmette lo stato per la barra delle applicazioni. `history` apre la cronologia delle acquisizioni nell’interfaccia scelta in Aspetto, salvo che non sia indicato `--gui` o `--tui`.

`--delay` accetta `0`, `3`, `5` o `10` secondi. `argvus capture --help` mostra l’uso. Tasti, preferenze e file sono descritti in [ARGVUS Capture](/docs/components/argvus-capture/).

## OCR · Tesseract

```text
argvus ocr
argvus ocr --active-window --stdout
argvus ocr --lang por
argvus ocr --region '0,0 800x600' --stdout
argvus ocr languages
argvus ocr languages --json
argvus ocr language por
```

Usa `--lang` con il codice del modello per una singola cattura, senza modificare la preferenza salvata.

`tesseract` · `tesseract-data-eng` · `tesseract-data-por` · `grim`

`argvus ocr` senza `--active-window` né `--region` chiede ad ARGVUS Capture l’area. L’area si seleziona in ARGVUS Capture in modalità Testo. `slurp` non viene usato.

## Orca · AT-SPI

```text
argvus accessibility reader
argvus accessibility reader start
argvus accessibility scale
argvus accessibility scale MONITOR VALUE
argvus accessibility contrast on
argvus accessibility contrast off
argvus accessibility motion on
argvus accessibility motion off
argvus accessibility motion
```

## Dettatura · whisper.cpp


```text
argvus dictation language pt
argvus dictation toggle
argvus dictation stop
argvus dictation cancel
argvus dictation status
```

`auto` · `en` · `pt`

`argvus dictation model import FILE`

**Riconoscimento vocale** · GTK / TUI. Scegli il visualizzatore della trascrizione in Interfacce delle applicazioni. L’indicatore di registrazione usa GTK.

- GTK · `Enter` Interrompi · `Esc` Annulla
- GTK / TUI · `Enter` Copia · `Esc` Chiudi
  > Non hai copiato la trascrizione. Vuoi davvero chiudere la finestra?

Il microfono è silenziato. Riattivalo per usare la dettatura.

### Strumenti assistivi · `argvus-assistive-tools`

- Lettore dello schermo (Orca) · `Super+Ctrl+S` · `argvus screen-reader toggle`
- Riconoscimento vocale (Whisper) · `Super+Ctrl+D` · `argvus dictation toggle`

Se Orca è in esecuzione, si riavvia automaticamente quando cambia la lingua dell’interfaccia ARGVUS.
