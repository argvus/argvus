---
title: Install ARGVUS
description: Install, update, remove, and configure ARGVUS.
---

ARGVUS is distributed as an Arch Linux package through the signed OrbitBits package repository (packages.orbitbits.com).

## Before installing

Enable the official Arch Linux `multilib` repository before installing ARGVUS. Edit `/etc/pacman.conf` and uncomment both the `[multilib]` section and its `Include` line:

```ini
[multilib]
Include = /etc/pacman.d/mirrorlist
```

Then synchronize the package databases and perform a full system upgrade:

```sh
sudo pacman -Syu
```

The quick installer configures the OrbitBits repository, but does not enable `multilib` for you.

## Quick install

On a fresh Arch Linux installation, you can install ARGVUS directly from a TTY without installing another desktop environment first.

Run:

```sh
curl -fsSL https://argvus.orbitbits.com/install.sh | sh
```

The installer:

1. Downloads the OrbitBits signing key, checks its fingerprint, imports it and signs it locally.
2. Configures the OrbitBits package repository.
3. Updates the package database.
4. Installs the `argvus` package and its dependencies.

After installation, log out and select **ARGVUS** from your display manager.

> **Note:** The quick installer requires `curl`, `sudo`, and the standard Arch Linux package-management tools.

## Configure the repository only

To configure the OrbitBits package repository without installing the desktop, run:

```sh
curl -fsSL https://argvus.orbitbits.com/repo-install.sh | sh
```

Install ARGVUS manually afterward:

```sh
sudo pacman -Syu argvus
```

## Manual installation

If you prefer to configure the repository step by step, use the following commands.

### 1. Download the repository signing key

```sh
curl -fsSLo /tmp/orbitbits.gpg https://packages.orbitbits.com/keys/orbitbits.gpg
```

### 2. Import the signing key

```sh
sudo pacman-key --add /tmp/orbitbits.gpg
```

### 3. Locally sign the key

The first command shows the key fingerprint. Before signing the key, confirm that it is `DE28 149E 82A4 6E51 82C4 2E71 6FC4 9061 3020 3368`.

```sh
pacman-key --finger DE28149E82A46E5182C42E716FC4906130203368
sudo pacman-key --lsign-key DE28149E82A46E5182C42E716FC4906130203368
```

### 4. Configure the OrbitBits repository

```sh
curl -fsSL https://packages.orbitbits.com/arch/orbitbits.conf \
  | sudo tee /etc/pacman.d/orbitbits.conf
```

Add the repository configuration to `/etc/pacman.conf`:

```sh
echo "Include = /etc/pacman.d/orbitbits.conf" \
  | sudo tee -a /etc/pacman.conf
```

The repository configuration adds the `[orbitbits]` repository, where the ARGVUS packages are published, with `SigLevel = Required`. Pacman accepts packages only when their signatures are valid and trusted by the local keyring.

### 5. Install ARGVUS

```sh
sudo pacman -Syu argvus
```

After installation, log out and select **ARGVUS** from your display manager.

## Update

Update ARGVUS together with the rest of Arch Linux:

```sh
sudo pacman -Syu
```

To update only the ARGVUS package:

```sh
sudo pacman -S argvus
```

> **Recommendation:** Arch Linux generally recommends a full system upgrade with `sudo pacman -Syu` instead of updating individual packages.

## Remove ARGVUS

Remove ARGVUS while keeping dependencies that are still required by other installed packages:

```sh
sudo pacman -R argvus
```

Remove ARGVUS and dependencies that are no longer required by any installed package:

```sh
sudo pacman -Rns argvus
```

### Remove the OrbitBits repository

If you also want to remove the OrbitBits package repository, remove its configuration. Other packages installed from this repository, not only ARGVUS, stop receiving updates too:

```sh
sudo rm /etc/pacman.d/orbitbits.conf
```

Then remove the corresponding line from `/etc/pacman.conf`:

```text
Include = /etc/pacman.d/orbitbits.conf
```

You can edit the file with:

```sh
sudo nano /etc/pacman.conf
```

### Remove the signing key

To remove the OrbitBits repository signing key from the pacman keyring, run:

```sh
sudo pacman-key --delete DE28149E82A46E5182C42E716FC4906130203368
```

> **Warning:** Remove this key only when you are also removing the OrbitBits repository. Other OrbitBits packages may still need it.

## User configuration

Package installation does not write configuration into `$HOME`. ARGVUS reads packaged defaults from `/usr/share/argvus` and works without copying them into your home directory.

Runtime configuration follows this general priority:

```text
~/.config/argvus/data/generated/<app>  ->  ~/.config/argvus/data/<component>/<app>  ->  $XDG_CONFIG_HOME/<app>  ->  /usr/share/argvus/<app>  ->  upstream defaults
```

`argvus-config` is the only component that writes `~/.config/argvus/data/generated/`, and that projection is the active layer: a managed or native copy only takes effect while the corresponding generated file is absent.

ARGVUS-managed configuration lives under `~/.config/argvus/`. An optional `$XDG_CONFIG_HOME/<app>` override remains available for applications that support a native user configuration.

The `argvus --setup` dispatcher is optional and is for explicit manual
overrides, not recovery. If `~/.config/argvus` is deleted, `SUPER + SHIFT + R`
recreates the canonical profile and generated runtime state through the normal
reload pipeline.

```sh
argvus --setup --copy foot-tui
argvus --setup --copy kitty-tui
argvus --setup --copy-all
```

`--copy-all` is an explicit allowlist of the supported TUI profile files; it
does not clone `/usr/share/argvus` and does not copy scripts, services, assets,
generated files or `config.json`. Run `argvus --setup --help` to see the current
options. Once copied, the files become user-owned overrides and package
upgrades do not replace them.

To replace an existing copied configuration, use `--force`. ARGVUS creates a timestamped backup before replacing it:

```sh
argvus --setup --copy <app> --force
```

## Hyprland user overrides

For the complete Hyprland override guide, including the difference between a full native configuration and incremental ARGVUS fragments, see [Hyprland overrides](/docs/argvus-hyprland/hyprland-overrides/).

```sh
mkdir -p ~/.config/argvus/data/hypr
nano ~/.config/argvus/data/hypr/user.lua
```

### Virtual-machine fallback

Some virtual machines can experience rendering problems with Hyprland, Kitty, or Quickshell. ARGVUS detects virtual machines using the `vmwgfx` graphics driver and enables software rendering when necessary.

If detection does not work on your virtual machine, enable the fallback manually in `user.lua`:

```lua
-- Virtual machine compatibility
hl.env("LIBGL_ALWAYS_SOFTWARE", "1")
```

After creating or modifying `user.lua`, log out of Hyprland and log in again so the variable is applied to applications launched by the session.

Verify it with:

```sh
echo $LIBGL_ALWAYS_SOFTWARE
```

The expected output is:

```text
1
```

> **Note:** `LIBGL_ALWAYS_SOFTWARE=1` forces Mesa/OpenGL applications to use software rendering, usually through `llvmpipe`. It can reduce graphical performance and should be used as a fallback for affected virtual machines.
