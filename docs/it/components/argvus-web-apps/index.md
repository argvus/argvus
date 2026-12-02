# ARGVUS Web Apps

Apri Web Apps dal launcher o con uno dei comandi qui sotto. Inserisci un nome e un URL HTTP o HTTPS. Puoi cercare, aprire, modificare o rimuovere le app salvate.

Scegli GTK o TUI per Web Apps nel Centro di controllo con il comando seguente.

```sh
argvus control-center appearance web-apps
argvus web-apps --gtk
argvus web-apps --tui
argvus web-apps list
argvus web-apps create --name Example --url https://example.org
argvus web-apps edit <id> --profile isolated
argvus web-apps launch <id>
argvus web-apps remove <id> --yes
```

La selezione automatica preferisce il browser predefinito compatibile e passa a un altro browser installato se necessario. L’icona può provenire dal sito, da un file, da un URL o dal tema. Il profilo condiviso usa la sessione esistente. Quello isolato separa cookie e impostazioni. L’eliminazione dei dati richiede una conferma a parte.

[English reference](../../../en/components/argvus-web-apps/index.md)
