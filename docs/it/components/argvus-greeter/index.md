---
title: Accogliente
description: Il saluto di accesso che accoglie gli utenti all'avvio è fornito nel pacchetto argvus.
---
`argvus-greeter` è il greeter di login per greetd. È un frontend terminale orientato alla tastiera che scopre le sessioni Wayland installate, mostra gli account con i loro avatar e applica il tema ARGVUS attivo per l'account selezionato.

Fa parte del pacchetto `argvus`, l'unico pacchetto del desktop. Il suo codice sorgente si trova in `crates/argvus-greeter` del repository `argvus`, come membro del workspace root di Cargo, ed è compilato insieme al resto di `argvus`.

Il greeter non autentica gli utenti da solo. greetd gestisce l'autenticazione tramite PAM. Il launcher apre il greeter con `argvus tui-terminal`, quindi il greeter non ha bisogno di un programma terminale separato.

I file di configurazione del greeter sono installati sotto `/etc/argvus`. Usa `argvus greeter-setup --help` per vedere le opzioni di configurazione che il pacchetto fornisce. `--enable` e `--now` reinstallano `/etc/greetd/config.toml`, ma mantengono una sezione `[initial_session]` esistente (l'accesso automatico impostato in **System Administration > Users & Groups > Users**) e stampano `Kept automatic login from the previous greetd config`. Per il flusso di login, vedere [Sessions](/docs/user-guide/sessions/).

Le sessioni vengono rilevate in `/usr/share/wayland-sessions` e `/usr/share/xsessions`. Le sessioni X11 compaiono solo quando sono installati sia `startx` (pacchetto `xorg-xinit`) sia `Xorg` (pacchetto `xorg-server`); in tal caso partono tramite `startx`. Le directory e le voci di sessione non leggibili vengono saltate e registrate, quindi un file `.desktop` difettoso non nasconde gli altri. `XDG_CURRENT_DESKTOP` riceve tutti i `DesktopNames` della sessione uniti con `:`, e `XDG_SESSION_DESKTOP` riceve il primo.

Il valore `default` nella sezione `[session]` di `greeter.toml` seleziona esattamente una sessione: prima per id (il nome del file `.desktop`), poi per nome, poi per `DesktopNames`. Per esempio, `default = "hyprland"` seleziona Hyprland semplice, non ARGVUS. Se `default` è `argvus` e la sessione ARGVUS non è installata, viene selezionata un'altra sessione Hyprland.

Un `greeter.toml` non valido o non leggibile non impedisce l'accesso: il greeter usa i valori predefiniti e mostra un avviso nella riga di stato. I cataloghi di traduzione mancanti ricorrono all'inglese integrato. Se la schermata di accesso si chiude inaspettatamente, viene riaperta. Dopo cinque errori consecutivi, il compositor del greeter termina e greetd avvia di nuovo il greeter; una schermata di accesso rimasta attiva per almeno 60 secondi riazzera il conteggio.

Il socket di login handoff autorizza ogni client con le credenziali kernel peer. Solo root, il proprietario dell’helper e l’account autenticato da greetd possono inviare comandi di controllo. Altri account locali vengono rifiutati anche se il socket consente connessioni tra utenti. Un frame DRM preparato viene condiviso con il descrittore che acquisisce il master; l’helper attende quel descrittore prima di prendere il controllo del display. Lo spinner viene mostrato su tutti i monitor attivi.

Quando il campo di autenticazione è attivo, i caratteri stampabili (inclusi `j` e `k`) vengono inseriti nella risposta. Tab e Shift-Tab spostano il focus; Backspace rimuove l’ultimo carattere. Ciò si applica sia alle richieste segrete che non segrete.

Esc cancella il testo digitato. Se non c'è nulla da cancellare, Esc annulla il tentativo di accesso in corso, anche mentre PAM sta lavorando, e sposta il focus sull'elenco degli account. Quando la sessione è già in avvio, il tentativo non può più essere annullato. Scegliere un altro account o un'altra sessione mentre un tentativo è aperto annulla quel tentativo, così una password non viene mai inviata all'account selezionato in precedenza.

Ctrl+U svuota il campo di autenticazione; le altre combinazioni con Ctrl, Alt o Super non digitano nulla. I messaggi di PAM, come un account bloccato e i minuti mancanti allo sblocco, restano visibili insieme al risultato del tentativo. Gli errori PAM comuni (account bloccato o scaduto, password scaduta, troppi tentativi e accesso non consentito) vengono tradotti.

All'avvio, la schermata di accesso applica al compositor la tastiera configurata nel sistema. Le impostazioni della tastiera provengono prima dai valori `XKB*` di `/etc/vconsole.conf`, poi da `/etc/X11/xorg.conf.d/00-keyboard.conf` e infine da `KEYMAP` in `/etc/vconsole.conf`, convertito con `/usr/share/systemd/kbd-model-map`. Questo accade solo finché `/etc/argvus/hyprland-argvus-greeter.lua` contiene ancora `kb_layout = "us"` senza variante. Un altro layout, o una variante impostata lì, viene mantenuto. Se nel sistema non è configurato nulla, o se l'applicazione non riesce, il layout resta com'è e l'accesso prosegue. Per cambiare la tastiera di accesso, esegui ad esempio `localectl set-x11-keymap br abnt2`; la nuova tastiera viene usata alla prossima apertura della schermata di accesso.

Il campo della password mostra un'icona della tastiera e il nome del layout attivo nell'angolo in basso a destra, per esempio `Portuguese (Brazil)`. Quando Bloc Maiusc è attivo, l'avviso "Bloc Maiusc attivo" sostituisce il nome del layout accanto all'icona. L'indicazione si aggiorna entro circa mezzo secondo. Se il compositor non segnala alcuna tastiera, non viene mostrato nulla.

La lista degli account si scorre per mantenere visibile l’account selezionato mentre si naviga o si ridimensiona il terminale.
