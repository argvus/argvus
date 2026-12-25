---
title: Overlay de carregamento
description: O overlay exibido enquanto a sessão recarrega diretamente.
---

O overlay de carregamento é uma superfície GTK 4 de layer-shell exibida enquanto o ARGVUS recarrega a
sessão diretamente (`argvus sessionctl reload`). A troca de tema não o usa: o desktop muda no lugar. É um auxiliar do pacote `argvus` em
`/usr/lib/argvus/loading-theme/splash`, e não fica em `/usr/bin`.

O login não o usa: o splash do greeter e o indicador do início da sessão são o modo Wayland do helper
do handoff, que desenha o mesmo indicador sem GTK e mostra o primeiro quadro em milissegundos (veja
[Greeter, bloqueio e splash](/pt/docs/developer-guide/subsystems/greeter-lock-and-splash/)). Com
`--spinner-only` o overlay mostra apenas esse indicador e encerra com `SIGTERM`. Com `--detached` ele não encerra quando o processo que o iniciou sai; um reload da sessão usa as duas opções e o para pelo ficheiro de pid. Ele lê o tema selecionado do diretório de dados do ARGVUS (ARGVUS Dark se nenhum tema estiver selecionado) e obtém as cores do manifesto instalado desse tema (`theme.toml`). Ele só informa que está pronto depois do primeiro quadro de cada
superfície que exibe, e não quando o processo inicia.
