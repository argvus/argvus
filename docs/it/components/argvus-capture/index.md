---
title: ARGVUS Capture
description: Acquisizioni dello schermo, registrazione dello schermo, lettura di testo e codici QR, immagini fissate e cronologia delle acquisizioni, dalla tastiera o dal mouse.
---

ARGVUS Capture scatta immagini dello schermo e registra lo schermo. Legge anche testo e codici QR da un’immagine. Sostituisce il vecchio script `hyprshot`. Funziona per un’area, una finestra, un monitor o tutti i monitor.

Aprilo con **Print**, oppure esegui:

```sh
argvus capture                 # open the overlay in Image mode
argvus capture image window    # take the focused window now
argvus capture video toggle    # start or pause the recording of the focused monitor
argvus capture text region     # select a region and read its text
argvus capture history --gui   # open the history as a window
```

L’overlay copre lo schermo. Scegli una modalità e un ambito, poi premi **Invio** o fai doppio clic sulla selezione.

## Comandi

```text
argvus capture
argvus capture image [region|window|monitor|all] [--delay SECONDS] [--cursor] [--copy|--save|--annotate]
argvus capture video [toggle|stop|status] [region|window|monitor]
argvus capture text [region|window|monitor] [--lang LANGUAGE] [--stdout]
argvus capture history [--gui|--tui]
```

- `image` senza ambito, o con `region`, apre l’overlay. Con `window`, `monitor` o `all`, acquisisce subito.
- `--delay` accetta `0`, `3`, `5` o `10` secondi. Prima viene mostrato un conto alla rovescia.
- `--cursor` include il puntatore nell’immagine.
- `--copy`, `--save` e `--annotate` scelgono l’azione solo per questa acquisizione. Senza di essi, un’acquisizione immediata (`window`, `monitor` o `all`) viene salvata e copiata. Un’area nell’overlay usa l’azione impostata nelle Preferenze.
- `video toggle` senza ambito registra il monitor attivo. `video region` apre l’overlay in modalità Video. `video window` registra la finestra attiva. `all` non è disponibile per le registrazioni.
- `video stop` interrompe la registrazione e salva il file.
- `video status` stampa una riga di stato. `video status --taskbar --follow` stampa una riga JSON ogni volta che lo stato cambia. La barra delle applicazioni usa questa forma.
- `text` legge il testo dell’area scelta. `--lang` accetta un codice di lingua, ad esempio `por`. `--stdout` stampa il testo invece di mostrarlo.
- `history` elenca le acquisizioni. La sua interfaccia segue la preferenza impostata in Aspetto. Vedi [Cronologia](#cronologia).

`argvus capture --help` mostra l’uso.

## Scorciatoie da tastiera

Le scorciatoie predefinite sono elencate in [Scorciatoie da tastiera](/docs/argvus-hyprland/keyboard-shortcuts/).

| Scorciatoia | Azione |
| --- | --- |
| `Print` | Apri ARGVUS Capture |
| `SHIFT + Print` | Apri la cronologia delle acquisizioni (`argvus capture history`) |
| `SUPER + Print` | Acquisisci la finestra attiva (senza bisogno di clic) |
| `SUPER + Shift + Print` | Acquisisci il monitor attivo |
| `SUPER + Ctrl + Print` | Leggi il testo (`argvus ocr`, vedi [Testo e codici QR](#testo-e-codici-qr)) |
| `SUPER + G` | Avvia, metti in pausa o riprendi una registrazione dello schermo |
| `SUPER + Shift + G` | Interrompi e salva la registrazione |

## Tasti nell’overlay

Ogni tasto funziona nelle modalità indicate. Un tasto non elencato per una modalità non fa nulla in quella modalità.

| Tasto | Azione | Modalità |
| --- | --- | --- |
| `1` | Modalità Immagine | Tutte |
| `2` | Modalità Video | Tutte |
| `3` | Modalità Testo | Tutte |
| `R` | Area | Tutte |
| `W` | Finestra | Tutte |
| `M` | Monitor | Tutte |
| `A` | Tutti i monitor | Immagine |
| `D` | Ritardo: passa tra 0, 3, 5 e 10 secondi | Tutte |
| `K` | Includi il puntatore | Immagine |
| `O` | Audio di sistema nella registrazione | Video |
| `N` | Microfono nella registrazione | Video |
| `L` | Lingua per il testo | Testo |
| `C` | Copia l’immagine | Immagine |
| `S` | Salva e copia l’immagine | Immagine |
| `E` | Annota | Immagine |
| `T` | Estrai il testo | Immagine |
| `Q` | Leggi un codice QR | Immagine, Testo |
| `P` | Fissa l’immagine sullo schermo | Immagine |
| `H` | Apri la cronologia | Tutte |
| `?` o `F1` | Mostra l’aiuto | Tutte |
| `Esc` | Torna indietro | Tutte |
| `Invio` | Esegui l’azione principale della modalità | Tutte |
| Frecce | Sposta il mirino, la selezione o il bersaglio | Tutte |
| `Ctrl` + Frecce | Sposta di un pixel | Tutte |
| `Shift` + Frecce | Ridimensiona la selezione | Tutte |
| `Spazio` | Imposta il primo angolo, poi il secondo | Tutte |
| `Tab` | Finestra, monitor o controllo successivo | Tutte |

Le lettere funzionano in maiuscolo o minuscolo. Se **Dopo la selezione di un’area** è impostato su **Attendi il tasto di un’azione**, premi uno dei tasti azione (`C`, `S`, `E`, `T`, `Q` o `P`) dopo aver selezionato un’area. In modalità Testo, `Invio` legge il testo. In modalità Video, `Invio` avvia la registrazione.

## Mouse

Il mouse svolge lo stesso lavoro della tastiera.

- Sposta il puntatore per evidenziare una finestra o un monitor.
- Trascina per selezionare un’area. Trascina all’interno di una selezione per spostarla, oppure trascina i suoi bordi per ridimensionarla.
- Fai doppio clic per confermare l’area evidenziata.
- Fai clic destro per tornare indietro.

## Immagini

- **Copia** mette l’immagine negli appunti.
- **Salva e copia** salva un file PNG e lo copia. Se il file non può essere salvato, l’immagine resta negli appunti e un messaggio lo indica.
- **Annota** salva l’immagine e la apre nell’editor di annotazioni (`satty`). Il file originale non cambia. La copia annotata viene salvata accanto a esso, con `- annotated` nel nome.
- **Estrai testo** e **Leggi codice QR** sono descritti più avanti.
- **Fissa** salva l’immagine e la mostra in una piccola finestra sopra le altre finestre. Vedi [Fissa](#fissa).
- **Ritardo** attende prima dell’acquisizione, con un conto alla rovescia. Riavviare ARGVUS Capture durante il conto alla rovescia lo annulla. Anche un clic sul conto alla rovescia lo annulla.

Ogni immagine salvata è seguita da una notifica. Offre **Apri**, **Apri cartella** e **Annota**.

## Registrazione

- Premere `2` apre la modalità Video. Seleziona un’area e premi **Invio**. Un sottile bordo indica l’area registrata.
- **SUPER + G** registra il monitor attivo. Premilo di nuovo per mettere in pausa, e ancora per riprendere.
- **SUPER + Shift + G** interrompe la registrazione e salva il file. Segue una notifica, con **Apri** e **Apri cartella**.
- Le registrazioni sono scritte con `gpu-screen-recorder`. Continuano a funzionare anche quando termina il comando che le ha avviate.
- Audio di sistema e microfono sono miscelati in un’unica traccia audio. Attivali o disattivali con `O` e `N` nell’overlay, oppure nelle Preferenze.

**Limite noto:** la registrazione di una finestra registra il punto in cui si trova la finestra. Non segue la finestra quando questa si sposta.

L’indicatore della barra delle applicazioni mostra lo stato della registrazione. Il suo suggerimento indica anche quando il microfono viene registrato.

## Testo e codici QR

- **Testo** richiede il pacchetto opzionale `argvus-assistive-tools` e almeno una lingua Tesseract. Senza di essi, l’overlay mostra: «Install argvus-assistive-tools and a Tesseract language to extract text».
- Senza `--stdout`, il testo è mostrato da `argvus ocr`. Con `--stdout`, viene stampato.
- Premi `L` in modalità Testo, oppure usa `--lang`, per scegliere un’altra lingua installata per una sola acquisizione. La lingua salvata non cambia.
- **SUPER + Ctrl + Print** esegue `argvus ocr`. La selezione dell’area apre ARGVUS Capture in modalità Testo. La scorciatoia viene creata solo quando gli strumenti di assistenza sono installati.
- **Codici QR:** `Q` legge i codici presenti nell’immagine. I codici sono mostrati come testo in una finestra. Non vengono mai aperti, perché un codice può contenere qualsiasi indirizzo. Se non viene trovato alcun codice, una notifica lo segnala.

## Fissa

Un’immagine fissata è una finestra normale con una propria classe. Hyprland la rende mobile e la fissa, quindi anche le normali scorciatoie delle finestre funzionano su di essa.

Nella finestra fissata:

| Tasto | Azione |
| --- | --- |
| Frecce | Sposta l’immagine |
| `+` o `-` | Ingrandiscila o rimpicciolisci |
| `C` | Copia l’immagine |
| `E` | Annota l’immagine |
| `Esc` o `Q` | Chiudi la finestra fissata |

## Cronologia

`argvus capture history` elenca le immagini e le registrazioni delle due cartelle, dalla più recente alla più vecchia. Premi **SHIFT + Print** per aprirla. La sua interfaccia si imposta in Centro di Controllo → Aspetto → Stile applicazioni → Interfacce applicazioni → **ARGVUS Capture**.

- **Grafica** apre una finestra. Resta sopra tutte le altre finestre e si chiude quando si apre un file.
- **Terminale** (predefinita) apre una finestra del terminale. Resta aperta dopo **Invio** o **F**, e l’applicazione si apre come finestra flottante davanti a essa.

La cronologia elenca tutte le immagini e le registrazioni presenti direttamente nelle due cartelle delle acquisizioni. Le sottocartelle e le altre cartelle non vengono elencate. Se una preferenza di cartella cambia, le acquisizioni precedenti restano sul disco, ma non vengono elencate.

I tasti sono gli stessi in entrambe le interfacce:

| Tasto | Azione | Funziona per |
| --- | --- | --- |
| `Invio` | Apri il file con l’applicazione predefinita per il suo tipo (visualizzatore di immagini o lettore video, impostata in Centro di Controllo → App predefinite) | Immagini e registrazioni |
| `F` | Apri la sua cartella | Immagini e registrazioni |
| `C` | Copia l’immagine | Solo immagini |
| `E` | Annota l’immagine | Solo immagini |
| `P` | Fissa l’immagine sullo schermo | Solo immagini |
| `Canc` | Sposta il file nel cestino, dopo conferma | Immagini e registrazioni |
| `/` | Cerca per nome o data | Tutte |
| `N` | Avvia una nuova acquisizione | Tutte |
| `1` | Mostra tutte le acquisizioni | Tutte |
| `2` | Mostra solo le immagini | Tutte |
| `3` | Mostra solo le registrazioni | Tutte |
| `Esc` | Cancella prima la ricerca, poi chiudi la cronologia | Tutte |

`C`, `E` e `P` non fanno nulla per una registrazione, e la cronologia mostra un messaggio. **Canc** chiede conferma in entrambe le interfacce. Nella finestra, **Esc** annulla prima la conferma. Nel terminale, le frecce, `Pag Su`, `Pag Giù`, `Home` e `Fine` scorrono l’elenco.

**/** avvia una ricerca per nome o data. Scrivi un giorno nel formato `AAAA-MM-GG`; l’ora non viene cercata. Ogni parola digitata deve corrispondere. Un tasto freccia torna all’elenco e mantiene la ricerca.

**N** chiude prima la cronologia, poi avvia una nuova acquisizione, quindi la cronologia non compare nell’immagine.

I filtri, la ricerca e i suggerimenti dei tasti si possono cliccare in entrambe le interfacce. Nel terminale, un clic seleziona una riga, un clic sulla riga selezionata la apre, e la rotella del mouse sposta la selezione. Nella finestra, un doppio clic apre il file.

## Preferenze

Le preferenze si trovano in **Centro di Controllo → Strumenti e diagnostica → Capture**, oppure esegui `argvus control-center capture`. La pagina ha due gruppi: **Immagini** e **Registrazioni**. Ogni modifica viene salvata subito. Sono memorizzate nella configurazione sotto `/extensions/capture`.

| Etichetta nella pagina | Chiave salvata | Predefinito | Opzioni (valore salvato) |
| --- | --- | --- | --- |
| Dopo la selezione di un’area | `region_action` | Annota | Annota (`annotate`), Salva e copia (`save`), Copia (`copy`), Attendi il tasto di un’azione (`ask`) |
| Includi il puntatore nelle immagini | `show_cursor` | Disattivato | Attivato (`true`), Disattivato (`false`) |
| Ritardo | `delay` | Nessun ritardo | Nessun ritardo (`0`), 3, 5 o 10 secondi (`3`, `5`, `10`) |
| Cartella delle immagini | `image_directory` | Cartella Immagini → `Screenshots` | Percorso assoluto o `~/...` |
| Fotogrammi al secondo | `video_fps` | 60 | `30`, `60` |
| Formato del file | `video_format` | MKV | `mkv`, `mp4` |
| Registra l’audio di sistema | `system_audio` | Attivato | `true`, `false` |
| Registra il microfono | `microphone` | Quando non è disattivato | Quando non è disattivato (`auto`), Sempre (`on`), Mai (`off`) |
| Cartella delle registrazioni | `video_directory` | Cartella Video → `Screen recordings` | Percorso assoluto o `~/...` |

- **Quando non è disattivato** registra il microfono quando esiste un ingresso predefinito e non è disattivato. **Sempre** lo registra quando esiste un ingresso predefinito. **Mai** non lo registra.
- Una preferenza di cartella vuota o relativa viene ignorata, e viene usata la cartella predefinita.
- Un valore non valido torna al suo predefinito. Le altre preferenze restano attive.
- Una preferenza di cartella cambia solo dove vengono salvati i nuovi file. I file esistenti non vengono spostati.

## File e cartelle

Senza una cartella scelta, i file vanno nelle cartelle utente XDG:

| Tipo | Cartella (nome inglese) | Nome del file |
| --- | --- | --- |
| Immagine | `Pictures/Screenshots` | `Screenshot 2026-12-26_13-00-00.png` |
| Immagine annotata | Stessa cartella | `Screenshot 2026-12-26_13-00-00 - annotated.png` |
| Registrazione | `Videos/Screen recordings` | `Screen recording 2026-12-26_13-00-00.mkv` (o `.mp4`) |

- I nomi delle cartelle provengono dalle traduzioni e qui sono mostrati in inglese. Se una cartella non esiste, viene creata.
- Un file non viene mai sostituito. Un nome già in uso riceve un numero, ad esempio `Screenshot 2026-12-26_13-00-00 (2).png`.
- Il file compare solo quando è completo.
- Lo stato della registrazione è conservato nella cache, in `$XDG_CACHE_HOME/argvus/hypr` (o `~/.cache/argvus/hypr`). La barra delle applicazioni lo legge. Non modificare questi file.

## Compatibilità con hypr-screenshot

`argvus hypr-screenshot` continua a funzionare. Chiama `argvus capture`:

| Opzione precedente | Ora |
| --- | --- |
| `--image-region` | `argvus capture image region` |
| `--image-window` | `argvus capture image window` |
| `--image-full` | `argvus capture image monitor` |
| `--video-full` | `argvus capture video toggle` |
| `--video-full-stop` | `argvus capture video stop` |
| `--video-full-status` | `argvus capture video status` |
| `status --taskbar --follow` | `argvus capture video status --taskbar --follow` |

Una copia di `hypr-screenshot.sh` nella configurazione utente sostituisce solo questo percorso. Le scorciatoie predefinite e la barra delle applicazioni non usano quella copia. Chiamano direttamente `argvus capture`.

## Pacchetti

ARGVUS Capture usa questi programmi:

- `grim` scatta le immagini.
- `satty` modifica le annotazioni.
- `gpu-screen-recorder` registra lo schermo.
- `wl-clipboard` (`wl-copy`) riempie gli appunti.
- `xdg-user-dirs` fornisce le cartelle per immagini e registrazioni.
- `libnotify` (`notify-send`) mostra le notifiche.
- `libpulse` (`pactl`) controlla il microfono.

Il pacchetto `argvus` dipende da `grim`, `satty`, `gpu-screen-recorder`, `xdg-user-dirs`, `libnotify` e `libpulse`. Il pacchetto `argvus-desktop` dipende da `wl-clipboard`. `argvus-assistive-tools` è opzionale e serve solo per la lettura del testo.

## Risoluzione dei problemi

- **L’overlay non si apre, oppure mostra un errore sul layer shell.** ARGVUS Capture richiede un compositor con supporto layer-shell. Hyprland lo fornisce.
- **Non viene scattata alcuna immagine.** Controlla che `grim` sia installato e che Hyprland sia in esecuzione.
- **Annota non fa nulla.** Controlla che `satty` sia installato.
- **La lettura del testo chiede di installare argvus-assistive-tools.** Installa il pacchetto opzionale e una lingua Tesseract. Poi esegui `argvus ocr languages` per elencare le lingue installate.
- **Una registrazione non parte.** Il registratore deve aprire il suo file entro 10 secondi. Se lo schermo è disegnato dal processore (rendering software, come `llvmpipe`), ARGVUS indica che la registrazione richiede una GPU. È tipico di una macchina virtuale senza accelerazione 3D: attiva l’accelerazione 3D nelle impostazioni della macchina virtuale. Controlla che `gpu-screen-recorder` sia installato ed esegui `argvus capture video status` per vedere lo stato.
- **Una registrazione dice che non è stata salvata.** Controlla lo spazio libero della cartella. Interrompere una registrazione lunga può richiedere fino a due minuti.
- **Il microfono non viene registrato.** Controlla **Registra il microfono** nelle Preferenze. Con **Quando non è disattivato**, l’ingresso predefinito deve esistere e non essere disattivato. Controlla il suggerimento della barra delle applicazioni.
- **Un’immagine fissata non si chiude.** Fai clic sulla finestra fissata e premi **Esc** o **Q**.
- **Una preferenza non viene applicata.** Il valore potrebbe non essere valido. Un valore non valido torna al predefinito. Imposta di nuovo la preferenza nel Centro di Controllo.

## Vedi anche

- [Scorciatoie da tastiera](/docs/argvus-hyprland/keyboard-shortcuts/)
- [Barra delle applicazioni](/docs/argvus-shell/taskbar/)
- [Riga di comando](/docs/reference/command-line/)
- [Centro di Controllo](/docs/components/argvus-control-center/)
