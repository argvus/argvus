---
title: Empacotamento
description: Construa e inspecione pacotes Arch do ARGVUS.
---

Cada componente possui seu packaging Arch. Inspecione `packaging/archlinux/` e o payload antes de documentar ficheiros. Para verificar o runtime, compare com `pacman -Ql <pacote>` e inspecione overrides ativos separadamente.

Builds locais mantêm os objetos do Cargo em `build/cargo-target`, fora da árvore de fonte do pacote, então um `make build` repetido recompila só o que mudou. Antes de compilar, o `make build` compara uma impressão digital das entradas do pacote (o conteúdo dos ficheiros de fonte, a configuração do makepkg, a toolchain do Rust e o ambiente `CARGO_*`/`RUST*`) com a registada em `build/artifacts/argvus-<version>.inputs` pelo último build. Quando nada mudou e o pacote continua em `build/dist`, o makepkg não é executado: o pacote é mantido e o comando termina de imediato. `make build FORCE=1`, `MAKEPKG_FLAGS` ou argumentos extra do makepkg voltam sempre a compilar. `make clean` remove o diretório `build/`, e o próximo build começa do zero.

Não deduza o payload pelo nome do repositório. Um pacote pode ser responsável por binários, serviços de utilizador, padrões em `/usr/share/argvus`, configuração administrativa em `/etc/argvus` ou assets. Confirme o payload real no `PKGBUILD` e com `pacman -Ql` depois da instalação.

O hook `argvus.install` recebe do pacman a versão instalada (`pkgver-pkgrel`) e usa `pkgver` no banner de instalação. Assim, as cópias local e remota não mantêm uma versão fixa.
