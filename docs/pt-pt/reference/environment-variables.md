---
title: Variáveis de ambiente
description: Contratos de ambiente usados pela sessão.
---

A sessão configura integração XDG e Wayland e exporta as variáveis de máquina virtual quando corre numa. `ARGVUS_CONFIG_HOME`, `ARGVUS_SYSTEM_CONFIG` e `ARGVUS_BOOTSTRAP` são usados para resolver raízes de configuração.

Trate essas variáveis como contratos de runtime e verifique o helper instalado antes de criar overrides persistentes.

O estado derivado fica na raiz de estado, e não na raiz de configuração.
`XDG_STATE_HOME` (normalmente `~/.local/state`) recebe
`argvus/config-projection.json`, o manifesto de projeção que o `argvus-config`
reconstrói e o `argvus sessionctl reload` aplica, além de `argvus/session.log`.
Nenhum dos dois é uma fonte de verdade.

## Ambiente de idioma

A única preferência geral de idioma é `LANG` em `$XDG_CONFIG_HOME/locale.conf` (padrão `~/.config/locale.conf`). Sem valor válido, o ARGVUS usa inglês (`en-US`), mesmo quando `/etc/locale.conf`, PAM ou o gestor de login fornecem português. Valores como `pt_BR.UTF-8` são normalizados para `pt-BR` nos catálogos.

A sessão aplica essa preferência antes de iniciar os componentes e importar os ambientes do systemd de utilizador e da ativação D-Bus. Substitui `LANG`, `LC_MESSAGES` e `LANGUAGE` herdados e limpa `LC_ALL`; definições regionais `LC_*` do mesmo ficheiro são preservadas. O inglês usa `en_US.UTF-8` quando gerado, ou `C.UTF-8` caso contrário. Nenhum ficheiro de preferência é criado automaticamente. Saia e entre novamente após trocar o idioma.

`session.language`, `argvus/data/language` e `argvus/data/internal/language` são dados legados ignorados. Não são importados nem regenerados; os ficheiros existentes são preservados. `argvus config set` e `patch` recusam novas gravações de `session.language` e orientam o uso de `locale.conf`.

Para diagnóstico, compare `argvus i18n locale`, `cat "${XDG_CONFIG_HOME:-$HOME/.config}/locale.conf"` e `systemctl --user show-environment`. `localectl status` descreve o sistema, não o idioma do ARGVUS do utilizador. `ARGVUS_I18N_DIR` seleciona o diretório de catálogos para desenvolvimento, não o idioma.

## Máquinas virtuais

`ARGVUS_VM_RENDERING` substitui o renderizador escolhido para uma máquina virtual: `auto` (predefinido), `software` ou `hardware`. Defina-a no ambiente do sistema, por exemplo em `/etc/environment`, para que o ecrã de início de sessão e a sessão leiam o valor.

A sessão exporta `ARGVUS_VIRTUALIZATION`, `ARGVUS_VM_RENDERER` e `AQ_NO_MODIFIERS=1` em toda a máquina virtual. Com renderização por software, exporta também `LIBGL_ALWAYS_SOFTWARE=1` e `ARGVUS_LOW_POWER=1`. Estes valores são recalculados a cada início de sessão. `argvus virtualization environment` os mostra; veja [Máquinas virtuais](/pt/docs/user-guide/virtual-machines/).
