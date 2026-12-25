---
title: Installing themes
description: Install the official ARGVUS theme packages with pacman.
---

The official themes are published as Arch Linux packages. Each theme is its own package named `argvus-theme-<THEME_NAME>`.

## Where to get themes

The source of every official theme lives in the ARGVUS project organization:

- Each theme is a repository named `argvus-theme-<THEME_NAME>` (for example `argvus-theme-dracula`), built as a package with the same name.

Theme packages depend on `argvus-appearance`. Install ARGVUS first, as described in [Installation](/docs/getting-started/installation/), so that the appearance component is present.


Git installation reads theme files from `src/` only. The `packaging/` directory is optional for installation and is used to build Arch Linux packages.

## Install a single theme

To install every official theme at once, install the `argvus-themes` metapackage:

```bash
sudo pacman -S argvus-themes
```

It depends on all published `argvus-theme-*` packages. ARGVUS Dark and ARGVUS
Light are already shipped by `argvus-appearance`.

Install one theme with its package name:

```bash
sudo pacman -S argvus-theme-<THEME_NAME>
```

For example:

```bash
sudo pacman -S argvus-theme-dracula
sudo pacman -S argvus-theme-rose-pine
```

The package installs the theme manifest, `/usr/share/argvus/themes/<theme-id>/theme.toml` (its name, category, wallpaper and palette, with optional `overrides/`), and the theme's wallpaper under `/usr/share/backgrounds/argvus/`. The files of every component are rendered from the palette when the theme is applied. It does not write into your home directory, and it does not change your current theme. Select it from the Control Center afterwards, see [Official themes](/docs/components/argvus-themes/official-themes/).

## Install several themes

There is no meta-package that installs every theme. Install the themes you want in one command:

```bash
sudo pacman -S argvus-theme-dracula argvus-theme-sunset
```
## Available packages

The packages below are the official theme packages published today.

**Dark themes**

| Package | Theme |
| --- | --- |
| `argvus-theme-one-dark` | One Dark |
| `argvus-theme-dracula` | Dracula |
| `argvus-theme-silver-dark` | Silver Dark |
| `argvus-theme-slate-dark` | Slate Dark |
| `argvus-theme-universe` | Universe |
| `argvus-theme-gruvbox-high-dark` | Gruvbox High Dark |
| `argvus-theme-gruvbox-dark` | Gruvbox Dark |
| `argvus-theme-rose-pine` | Rosé Pine |
| `argvus-theme-tokyo-night` | Tokyo Night |
| `argvus-theme-solitude` | Solitude |
| `argvus-theme-sunset` | Sunset |
| `argvus-theme-matrix` | Matrix |
| `argvus-theme-monokai-dark` | Monokai Dark |

**Light themes**

| Package | Theme |
| --- | --- |
| `argvus-theme-github-light` | GitHub Light |
| `argvus-theme-solarized-light` | Solarized Light |
| `argvus-theme-nord-light` | Nord Light |
| `argvus-theme-one-light` | One Light |
| `argvus-theme-everforest-light` | Everforest Light |
| `argvus-theme-catppuccin-latte` | Catppuccin Latte |
| `argvus-theme-gruvbox-light` | Gruvbox Light |
| `argvus-theme-watercolor` | Watercolor |

The built-in **ARGVUS Dark** and **ARGVUS Light** themes do not need a separate package; they come with `argvus-appearance`.

## Check what is installed

List the installed theme packages with:

```bash
pacman -Qs argvus-theme
```

Open the Control Center and go to **Appearance → Themes → Official Themes** to see the themes that are currently available in the selector. A theme that is installed but missing from that list is a packaging problem; see the troubleshooting section of the [Themes guide](/docs/components/argvus-themes/).

## Add a theme of your own

A theme is a manifest, so a theme of your own needs no package. Create
`~/.local/share/argvus/themes/<id>/theme.toml`, where the directory name is the
theme ID (lowercase letters, digits and single hyphens):

```toml
schema = 2
id = "mist"
name = "Mist"
category = "dark"
wallpaper = "/usr/share/backgrounds/argvus/argvus-dark.jxl"

[palette]
bg = "#101418"
fg = "#D8DEE9"
accent = "#88C0D0"
```

Only `bg`, `fg` and `accent` are required: every other colour has a default
derived from them, and the manifest defines one only to change it. Check it,
then apply it like any other theme:

```bash
argvus theme check ~/.local/share/argvus/themes/mist
argvus theme apply mist
```

`argvus theme list` shows your themes next to the official ones (an official
theme with the same ID wins). Your themes appear in the theme menu
(`SUPER + Shift + T`); the pre-login greeter cannot read your home directory, so
it keeps the last official theme you applied while one of your themes is active.

The per-theme copies that older ARGVUS versions wrote under
`~/.config/argvus/data/<app>/themes/` are no longer read. The first theme switch
after the update moves them to `~/.config/argvus/data/backups/theme-copies-<time>/`;
to keep a file you edited, put it in a theme of your own under `overrides/` and
name it in the manifest's `[overrides]` table.

## Remove a theme

Remove a single theme package with:

```bash
sudo pacman -R argvus-theme-<THEME_NAME>
```

Removing a theme package does not delete your imported profiles. If the removed theme is the one currently applied, select another theme from the Control Center before removing it.

## Create a theme with the skeleton

Rename the theme directory as below, then edit `theme.toml`: set `id = "ocean-night"`, the display name, `name_i18n`, category, palette and wallpaper. Validate after editing. Publish the repository to your Git host before running `argvus theme install URL` and applying the theme.

```sh
git clone https://github.com/argvus/argvus-skeleton-theme.git argvus-theme-ocean-night
cd argvus-theme-ocean-night
mv src/usr/share/argvus/themes/skeleton src/usr/share/argvus/themes/ocean-night
```

```sh
argvus theme check src/usr/share/argvus/themes/ocean-night
```

For Arch Linux `.pkg.tar.zst` packages, use `argvus-skeleton-theme-zst`, which provides the packaging tools. The Git skeleton has no Makefile, tools or packaging directory.

## Install a community theme from Git

Publish the skeleton-format repository, including its wallpaper, then install it:

```sh
argvus theme install https://github.com/USER/argvus-theme-NAME.git
argvus theme install https://gitlab.com/USER/argvus-theme-NAME.git --ref v1.0
argvus theme install git@host:USER/argvus-theme-NAME.git --replace
argvus theme apply NAME
argvus theme uninstall NAME
```

HTTPS and SSH use your existing Git authentication. Install `git`, and `openssh`
for SSH. Installation uses the default branch unless `--ref` selects a branch or
tag. The repository must contain exactly one schema-2 theme under
`src/usr/share/argvus/themes/<id>/`. The manifest ID must match its directory.
Wallpaper and preview assets must be committed regular files, either relative to
the theme or shipped under `src/usr/share/`. Submodules and Git LFS are unsupported.
Repository scripts and package build instructions are never executed.

Installation is per user in `$XDG_DATA_HOME/argvus/themes/<id>` and does not apply
the theme. Select it in Control Center → Appearance → Themes → Custom themes;
press `r` to refresh an already open page. Existing custom IDs require `--replace`;
official installed IDs cannot be replaced. Reapply an active theme after replacing
it to see changes. Apply another theme before uninstalling the active one, including
when deleting through the Control Center. Official packages remain managed by pacman.

## Wallpapers

```sh
argvus wallpapers
```

Type to search as soon as the selector opens. Press `Tab` to switch between the search field and the grid, then use the arrow keys to browse. `Esc` clears the search, goes back, then closes.

```toml
wallpaper = "wallpapers/default.jxl"
wallpapers = ["wallpapers/alternate.jxl"]
```
