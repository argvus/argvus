---
title: Confezionamento
description: Costruisci e ispeziona pacchetti ARGVUS Arch.
---
Ogni componente possiede il suo pacchetto Arch sotto il proprio repository. Ispeziona `packaging/archlinux/`, le funzioni del pacchetto e l'elenco dei file installati prima di documentare un payload. I valori predefiniti del pacchetto sotto `/usr/share/argvus` e la configurazione dell'amministratore sotto `/etc/argvus` non sono intercambiabili.

Per la verifica in fase di esecuzione, confronta i contenuti del pacchetto con `pacman -Ql <package>` e ispeziona separatamente le modifiche attive dell'utente.

Le build locali conservano gli oggetti Cargo in `build/cargo-target`, fuori dall'albero delle sorgenti del pacchetto, quindi una successiva `make build` ricompila solo ciò che è cambiato. Prima di compilare, `make build` confronta un'impronta degli input del pacchetto (il contenuto dei file sorgente, la configurazione di makepkg, la toolchain Rust e l'ambiente `CARGO_*`/`RUST*`) con quella registrata in `build/artifacts/argvus-<version>.inputs` dall'ultima build. Se non è cambiato nulla e il pacchetto è ancora in `build/dist`, makepkg non viene eseguito affatto: il pacchetto viene conservato e il comando termina subito. `make build FORCE=1`, `MAKEPKG_FLAGS` o argomenti aggiuntivi per makepkg ricompilano sempre. `make clean` rimuove la directory `build/` e la build successiva parte da zero.

Non dedurre il payload in fase di esecuzione solo dal nome del repository. Un pacchetto può possedere binari, servizi utente, valori predefiniti `/usr/share/argvus`, configurazione dell'amministratore `/etc/argvus` o risorse. Conferma il payload reale con `PKGBUILD` e `pacman -Ql` del repository dopo l'installazione.
