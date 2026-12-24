---
title: Projects
description: The project picker and the projects configuration, through argvus projects.
---

`argvus projects` lists and opens your projects. It is an in-process command of the `argvus`
package, and `SUPER + O` opens the picker.

## Commands

```text
argvus projects [--gui|--tui]      pick a project (SUPER + O), in the chosen interface
argvus projects open SELECTOR      open a project by position, full path or unique name
argvus projects add [--root] DIR   add a project, or a root holding projects
argvus projects remove DIR         remove a project or root
argvus projects list               print configured roots and paths
argvus projects pick [PROMPT]      print the path picked from the list, for other tools
```

## Interface

`argvus projects` opens the list in the interface chosen in **Control Center → Appearance → Application Style → Application Interfaces → ARGVUS Projects** (TUI by default). `--gui` and `--tui` choose one for a single run. `argvus projects pick` follows the same preference.

The TUI floats in a 1060×700 window. Type to filter, Up and Down select a project, Tab and Shift+Tab move between the list and the buttons, Left and Right move between buttons, and Enter runs the focused button. Esc closes it. Mouse click and wheel work too. The details panel shows the path, the Git branch when the project is a repository, and the shortcut (`Super + Ctrl + N`). The buttons are **Open** and **Copy path**.

## What is a project

A project is a directory listed in the configuration (`/projects/paths`), or a subdirectory of
a root listed in `/projects/roots`. At most nine projects are listed: the numbers of the
`SUPER + CTRL + N` shortcuts. Opening a project focuses its Hyprland workspace. The first time a
project opens, ARGVUS starts a terminal and the editor set in `/projects/editor` inside it.

The configuration is read and written through `argvus config`, so the Control Center and the
shell see the same list.

## Project workspaces and the taskbar

Projects use ordinary named Hyprland workspaces. `SUPER + O` opens the full catalog. Open project workspaces appear in the workspace row. The active project shows its friendly label, path and shortcut in the tooltip. Inactive project workspaces stay hidden; the suitcase icon continues to list open projects across monitors.

The canonical directory path determines a stable workspace identity; changing the list order changes the shortcut, not the workspace. Projects with the same directory name remain separate, and symbolic links to the same directory are deduplicated. Terminal and editor launches explicitly target the project's workspace. Editors that reuse an existing process/window may retain that application's own workspace behavior.

Workspaces opened before the update keep their existing windows and native names. Opening a project after the update uses its new path-derived identity; close old project windows when convenient. No automatic association or movement is attempted because an old name does not identify the directory reliably. With duplicate directory names, use the picker, a number or the full canonical path rather than an ambiguous name.

Opening a project regenerates `$XDG_RUNTIME_DIR/argvus/project-workspaces.json` atomically from the configured project list and translations. This is session metadata for workspace labels and tooltips, not configuration; do not edit it. Reopen a project after changing the list or language to refresh its labels. Update both `argvus` and `argvus-shell`, plus the `argvus-shell` configuration, for this integration.

## Projects

`argvus projects list --resolved` → `argvus launcher`

The main launcher uses Quickshell/QML with a local Rust search engine. It searches applications, open windows, settings, actions, projects, SSH hosts, files and shortcuts. With the files source enabled, file search scans the user's HOME folder automatically and excludes system folders such as .config and .cache. The index is cached and refreshed on demand (or when older than 15 minutes), with bounds of 10,000 files and 4,000 directories, so an idle launcher does not scan HOME or grow memory. Only names and paths are indexed, never document contents. Recent files depend on the XDG recent-file registry. Hidden files are excluded by default, and directory symlinks are not followed.

`Super + O` opens the picker in the chosen interface (TUI by default). **Search by name or path**. `↑` / `↓` · `Enter` · `Esc`
