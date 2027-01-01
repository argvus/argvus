---
title: Máquinas virtuais
description: Execute ARGVUS com hardware gráfico virtual.
---

O ARGVUS deteta uma máquina virtual com `systemd-detect-virt --vm`. Quando essa ferramenta não consegue responder, lê os nomes do firmware (dados DMI). A deteção não depende do controlador gráfico.

O ecrã de início de sessão e a sessão consultam `argvus virtualization environment`, por isso ambos desenham da mesma forma.

## Renderizador

O ARGVUS não força renderização por software em todas as máquinas virtuais. Pergunta ao Mesa qual é o renderizador real, com `eglinfo`:

- Com aceleração 3D ativada na máquina virtual, por exemplo `virtio-vga-gl` no QEMU/KVM ou aceleração 3D no VMware ou no VirtualBox, a sessão usa o renderizador de hardware.
- Sem aceleração 3D, a sessão usa renderização por software. Exporta `LIBGL_ALWAYS_SOFTWARE=1` e `ARGVUS_LOW_POWER=1`, que reduzem o trabalho feito pelo ambiente de trabalho.

Toda a sessão numa máquina virtual exporta também estas variáveis:

| Variável | Valor |
| --- | --- |
| `ARGVUS_VIRTUALIZATION` | O hipervisor, como `kvm` ou `oracle`. `none` em hardware físico. |
| `ARGVUS_VM_RENDERER` | `hardware` ou `software`. |
| `AQ_NO_MODIFIERS` | `1`. As GPUs virtuais anunciam modificadores de buffer que o scanout depois recusa. |

Os efeitos visuais continuam ativados em máquinas virtuais.

A gravação de ecrã com `gpu-screen-recorder` não funciona com renderização por software (llvmpipe). Nesse caso, o ARGVUS mostra uma mensagem clara. A gravação funciona quando a máquina virtual tem aceleração 3D ativada.

## Substituição

Defina `ARGVUS_VM_RENDERING` no ambiente do sistema, por exemplo em `/etc/environment`:

```sh
ARGVUS_VM_RENDERING=software
```

Os valores são `auto` (predefinido), `software` e `hardware`. Como o ecrã de início de sessão também lê o ambiente do sistema, reinicie a máquina depois da alteração.

Definir `LIBGL_ALWAYS_SOFTWARE` em `user.lua` deixou de ser o fallback recomendado. Isso afeta apenas os programas abertos depois, não o compositor. Use `ARGVUS_VM_RENDERING` em vez disso.

## Configurações testadas

O QEMU/KVM foi testado com e sem aceleração 3D. VirtualBox, VMware e Hyper-V não foram testados com esta versão, por isso o comportamento deles não está verificado.

## Integração do convidado

Estes pacotes do convidado são opcionais:

- `virtualbox-guest-utils` para VirtualBox. Quando está instalado, a sessão inicia o cliente do convidado do VirtualBox automaticamente.
- `qemu-guest-agent` para QEMU/KVM.
- `open-vm-tools` para VMware.
- `hyperv` para Hyper-V.

O ARGVUS não garante a partilha da área de transferência em nenhuma máquina virtual.

## Diagnóstico

```sh
systemd-detect-virt --vm
argvus virtualization environment
eglinfo -B
```

`systemd-detect-virt --vm` mostra o hipervisor, ou `none`. `argvus virtualization environment` mostra as variáveis da sessão. `eglinfo -B` mostra o renderizador em uso: um nome de GPU indica renderização por hardware, enquanto `llvmpipe` indica renderização por software.

Se uma máquina virtual continuar a falhar na renderização, veja [solução de problemas gráficos](/pt/docs/user-guide/troubleshooting/graphics-and-virtual-machines/).
