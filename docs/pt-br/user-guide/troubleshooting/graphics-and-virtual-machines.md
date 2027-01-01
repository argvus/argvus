---
title: Gráficos e máquinas virtuais
description: Diagnostique falhas de renderização.
---

Comece pelos comandos de diagnóstico, em um terminal da sessão que falha:

```sh
systemd-detect-virt --vm
argvus virtualization environment
eglinfo -B
```

- `systemd-detect-virt --vm` mostra o hipervisor, ou `none` em hardware físico.
- `argvus virtualization environment` mostra as variáveis exportadas pela sessão: `ARGVUS_VIRTUALIZATION`, `ARGVUS_VM_RENDERER` e `AQ_NO_MODIFIERS`. Com renderização por software, mostra também `LIBGL_ALWAYS_SOFTWARE` e `ARGVUS_LOW_POWER`.
- `eglinfo -B` mostra o renderizador. Um nome de GPU indica renderização por hardware. `llvmpipe` indica renderização por software.

## Renderização por software em máquina virtual

`ARGVUS_VM_RENDERER=software` significa que a máquina virtual não tem aceleração 3D utilizável. Habilite a aceleração 3D nas configurações do hipervisor e reinicie a máquina virtual. Depois, execute `eglinfo -B` novamente.

## Gravação de tela

`gpu-screen-recorder` não funciona com renderização por software (llvmpipe). Nesse caso, o ARGVUS mostra uma mensagem. Habilite a aceleração 3D na máquina virtual para gravar a tela.

## Forçar um renderizador

Para escolher o renderizador, defina `ARGVUS_VM_RENDERING` em `/etc/environment` como `software` ou `hardware` e reinicie. Use `auto`, o padrão, para voltar à detecção. Não defina `LIBGL_ALWAYS_SOFTWARE` em `user.lua` como correção: isso afeta apenas os programas abertos depois, não o compositor. Veja [Máquinas virtuais](/pt/docs/user-guide/virtual-machines/).

Não force renderização por software em hardware físico sem confirmar que a pilha gráfica exige isso.
