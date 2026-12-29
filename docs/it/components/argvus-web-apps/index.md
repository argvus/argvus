# ARGVUS Web Apps

Apri Web Apps dal launcher o con uno dei comandi qui sotto. Inserisci un nome e un URL HTTP o HTTPS. Puoi cercare, aprire, modificare o rimuovere le app salvate.

Scegli GTK o TUI per Web Apps nel Centro di controllo con il comando seguente.

```sh
argvus control-center appearance web-apps
argvus web-apps --gui
argvus web-apps --tui
argvus web-apps list
argvus web-apps create --name Example --url https://example.org
argvus web-apps edit <id> --profile isolated
argvus web-apps launch <id>
argvus web-apps remove <id> --yes
```

Nella TUI, la finestra contiene un campo di ricerca, un elenco di app web e un pannello dei dettagli. Il pannello mostra nome, URL, browser, profilo e origine dell’icona. I suoi pulsanti sono Apri, Nuova, Modifica e Rimuovi. Tab e Maiusc+Tab spostano il focus tra l’elenco e i pulsanti. Invio esegue il pulsante attivo; dall’elenco apre l’app selezionata, oppure ne crea una se non ce ne sono. Su e Giù selezionano un’app, e la rotella del mouse scorre l’elenco. In un modulo, Tab, Su e Giù spostano il focus tra i campi e i pulsanti Salva e Annulla. Invio modifica un campo di testo o passa all’opzione successiva di un campo con opzioni. Sinistra e Destra cambiano un campo con opzioni. Nell’elenco, Ctrl+N crea, Ctrl+E modifica e Ctrl+Delete rimuove. In un modulo, Ctrl+S salva. Esc chiude l’applicazione o esce dal modulo. Il mouse può cliccare su righe, campi e pulsanti.

La selezione automatica preferisce il browser predefinito compatibile e passa a un altro browser installato se necessario. L’icona può provenire dal sito, da un file, da un URL o dal tema. Il profilo condiviso usa la sessione esistente. Quello isolato separa cookie e impostazioni. L’eliminazione dei dati richiede una conferma a parte.

[English reference](../../../en/components/argvus-web-apps/index.md)
