---
title: Instalar o ARGVUS
description: Instale, atualize, remova e configure o ARGVUS.
---

O ARGVUS é distribuído como um pacote Arch Linux pelo repositório de pacotes OrbitBits assinado (packages.orbitbits.com).

## Antes de instalar

Ative o repositório oficial `multilib` do Arch Linux antes de instalar o ARGVUS. Edite `/etc/pacman.conf` e descomente tanto a seção `[multilib]` quanto a linha `Include` correspondente:

```ini
[multilib]
Include = /etc/pacman.d/mirrorlist
```

Em seguida, sincronize os bancos de pacotes e faça uma atualização completa do sistema:

```sh
sudo pacman -Syu
```

O instalador rápido configura o repositório OrbitBits, mas não ativa o `multilib` automaticamente.

## Instalação rápida

Em uma instalação nova do Arch Linux, você pode instalar o ARGVUS diretamente de um TTY, sem instalar outro ambiente desktop antes.

Execute:

```sh
curl -fsSL https://argvus.orbitbits.com/install.sh | sh
```

O instalador:

1. Baixa a chave de assinatura OrbitBits, verifica sua impressão digital, importa e assina localmente.
2. Configura o repositório de pacotes OrbitBits.
3. Atualiza o banco de dados de pacotes.
4. Instala o pacote `argvus` e suas dependências.

Depois da instalação, saia da sessão e selecione **ARGVUS** no seu gerenciador de login.

> **Nota:** o instalador rápido requer `curl`, `sudo` e as ferramentas padrão de gerenciamento de pacotes do Arch Linux.

## Configurar somente o repositório

Para configurar o repositório de pacotes OrbitBits sem instalar o desktop, execute:

```sh
curl -fsSL https://argvus.orbitbits.com/repo-install.sh | sh
```

Depois, instale o ARGVUS manualmente:

```sh
sudo pacman -Syu argvus
```

## Instalação manual

Se preferir configurar o repositório passo a passo, use os comandos abaixo.

### 1. Baixe a chave de assinatura do repositório

```sh
curl -fsSLo /tmp/orbitbits.gpg https://packages.orbitbits.com/keys/orbitbits.gpg
```

### 2. Importe a chave de assinatura

```sh
sudo pacman-key --add /tmp/orbitbits.gpg
```

### 3. Assine a chave localmente

O primeiro comando mostra a impressão digital da chave. Antes de assiná-la, confirme que ela é `DE28 149E 82A4 6E51 82C4 2E71 6FC4 9061 3020 3368`.

```sh
pacman-key --finger DE28149E82A46E5182C42E716FC4906130203368
sudo pacman-key --lsign-key DE28149E82A46E5182C42E716FC4906130203368
```

### 4. Configure o repositório OrbitBits

```sh
curl -fsSL https://packages.orbitbits.com/arch/orbitbits.conf \
  | sudo tee /etc/pacman.d/orbitbits.conf
```

Adicione a configuração do repositório a `/etc/pacman.conf`:

```sh
echo "Include = /etc/pacman.d/orbitbits.conf" \
  | sudo tee -a /etc/pacman.conf
```

A configuração adiciona o repositório `[orbitbits]`, onde os pacotes do ARGVUS são publicados, com `SigLevel = Required`. O Pacman aceita pacotes somente quando suas assinaturas são válidas e confiáveis pelo chaveiro local.

### 5. Instale o ARGVUS

```sh
sudo pacman -Syu argvus
```

Depois da instalação, saia da sessão e selecione **ARGVUS** no seu gerenciador de login.

## Atualização

Atualize o ARGVUS junto com o restante do Arch Linux:

```sh
sudo pacman -Syu
```

Para atualizar somente o pacote ARGVUS:

```sh
sudo pacman -S argvus
```

> **Recomendação:** no Arch Linux, geralmente é recomendável fazer uma atualização completa com `sudo pacman -Syu` em vez de atualizar pacotes individuais.

## Remover o ARGVUS

Remova o ARGVUS mantendo as dependências que ainda são necessárias para outros pacotes instalados:

```sh
sudo pacman -R argvus
```

Remova o ARGVUS e as dependências que não são mais necessárias para nenhum pacote instalado:

```sh
sudo pacman -Rns argvus
```

### Remover o repositório OrbitBits

Se também quiser remover o repositório de pacotes OrbitBits, remova sua configuração. Outros pacotes instalados a partir desse repositório, não só o ARGVUS, também deixarão de receber atualizações:

```sh
sudo rm /etc/pacman.d/orbitbits.conf
```

Depois, remova a linha correspondente de `/etc/pacman.conf`:

```text
Include = /etc/pacman.d/orbitbits.conf
```

Você pode editar o arquivo com:

```sh
sudo nano /etc/pacman.conf
```

### Remover a chave de assinatura

Para remover a chave do repositório OrbitBits do chaveiro do pacman, execute:

```sh
sudo pacman-key --delete DE28149E82A46E5182C42E716FC4906130203368
```

> **Atenção:** remova essa chave somente se também estiver removendo o repositório OrbitBits. Outros pacotes OrbitBits podem precisar dela.

## Configuração do usuário

A instalação do pacote não grava configurações em `$HOME`. O ARGVUS lê os padrões empacotados de `/usr/share/argvus` e funciona sem copiá-los para sua pasta pessoal.

A configuração de runtime segue esta prioridade geral:

```text
~/.config/argvus/data/generated/<app>  ->  ~/.config/argvus/data/<component>/<app>  ->  $XDG_CONFIG_HOME/<app>  ->  /usr/share/argvus/<app>  ->  padrões do aplicativo
```

O `argvus-config` é o único componente que escreve em `~/.config/argvus/data/generated/`, e essa projeção é a camada ativa: uma cópia gerenciada ou nativa só entra em vigor enquanto o arquivo gerado correspondente estiver ausente.

A configuração gerenciada pelo ARGVUS fica em `~/.config/argvus/`. Um override opcional em `$XDG_CONFIG_HOME/<app>` continua disponível para aplicativos que oferecem configuração nativa do usuário.

O dispatcher `argvus --setup` é opcional e serve para overrides manuais
explícitos, não para recovery. Se `~/.config/argvus` for apagado,
`SUPER + SHIFT + R` recria o perfil canônico e o estado de runtime gerado pelo
fluxo normal de reload.

```sh
argvus --setup --copy foot-tui
argvus --setup --copy kitty-tui
argvus --setup --copy-all
```

`--copy-all` é uma allowlist explícita dos arquivos de perfil TUI suportados; não
clona `/usr/share/argvus` e não copia scripts, serviços, assets, arquivos
gerados ou `config.json`. Execute `argvus --setup --help` para consultar as
opções atuais. Depois de copiados, os arquivos passam a ser overrides
pertencentes ao usuário e não são substituídos por atualizações do pacote.

Para substituir uma configuração já copiada, use `--force`. O ARGVUS cria um backup com timestamp antes de substituí-la:

```sh
argvus --setup --copy <app> --force
```

## Overrides do Hyprland

Para o guia completo de overrides do Hyprland, incluindo a diferença entre uma configuração nativa completa e os fragmentos incrementais do ARGVUS, veja [Overrides do Hyprland](/pt/docs/argvus-hyprland/hyprland-overrides/).

```sh
mkdir -p ~/.config/argvus/data/hypr
nano ~/.config/argvus/data/hypr/user.lua
```

### Fallback para máquinas virtuais

Algumas máquinas virtuais podem apresentar problemas de renderização com Hyprland, Kitty ou Quickshell. O ARGVUS detecta máquinas virtuais que usam o driver gráfico `vmwgfx` e habilita renderização por software quando necessário.

Se a detecção não funcionar na sua máquina virtual, habilite o fallback manualmente em `user.lua`:

```lua
-- Compatibilidade com máquina virtual
hl.env("LIBGL_ALWAYS_SOFTWARE", "1")
```

Depois de criar ou modificar `user.lua`, saia do Hyprland e entre novamente para que a variável seja aplicada aos aplicativos iniciados pela sessão.

Verifique com:

```sh
echo $LIBGL_ALWAYS_SOFTWARE
```

A saída esperada é:

```text
1
```

> **Nota:** `LIBGL_ALWAYS_SOFTWARE=1` força aplicativos Mesa/OpenGL a usar renderização por software, normalmente através do `llvmpipe`. Isso pode reduzir o desempenho gráfico e deve ser usado como fallback para máquinas virtuais afetadas.
