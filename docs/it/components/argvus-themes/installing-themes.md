---
title: Installazione dei temi
description: Installa i pacchetti del tema ufficiale ARGVUS con pacman.
---
I temi ufficiali sono pubblicati come pacchetti Arch Linux. Ogni tema è un pacchetto a sé stante chiamato `argvus-theme-<THEME_NAME>`.

## Dove reperire i temi

La sorgente di ogni tema ufficiale si trova nell'organizzazione del progetto ARGVUS:

- Ogni tema è un repository chiamato `argvus-theme-<THEME_NAME>` (per esempio `argvus-theme-dracula`), costruito come pacchetto con lo stesso nome.

I pacchetti dei temi dipendono da `argvus-appearance`. Installa prima ARGVUS, come descritto in [Installation](/docs/getting-started/installation/), affinché il componente dell'aspetto sia presente.


L’installazione Git legge i file del tema solo da `src/`. La cartella `packaging/` è facoltativa per l’installazione e serve a creare pacchetti Arch Linux.

## Installare un singolo tema

Per installare tutti i temi ufficiali contemporaneamente, installa il metapacchetto `argvus-themes`:

```bash
sudo pacman -S argvus-themes
```
Dipende da tutti i pacchetti pubblicati `argvus-theme-*`. ARGVUS Dark e ARGVUS Light sono già spediti da `argvus-appearance`.

Installa un tema con il suo nome di pacchetto:

```bash
sudo pacman -S argvus-theme-<THEME_NAME>
```
Per esempio:

```bash
sudo pacman -S argvus-theme-dracula
sudo pacman -S argvus-theme-rose-pine
```
Il pacchetto installa il manifesto del tema, `/usr/share/argvus/themes/<theme-id>/theme.toml` (il suo nome, categoria, sfondo e palette, con opzionale `overrides/`), e lo sfondo del tema sotto `/usr/share/backgrounds/argvus/`. I file di ogni componente vengono generati dalla palette quando il tema viene applicato. Non scrive nella tua directory personale e non cambia il tema attuale. Selezionalo dal Centro di Controllo successivamente, vedi [Temi ufficiali](/docs/components/argvus-themes/official-themes/).

## Installare più temi

Non esiste un meta-pacchetto che installi tutti i temi. Installa i temi che desideri con un solo comando:

```bash
sudo pacman -S argvus-theme-dracula argvus-theme-sunset
```
## Pacchetti disponibili

I pacchetti sottostanti sono i pacchetti di temi ufficiali pubblicati oggi.

**Temi scuri**

| Pacchetto | Tema |
| --- | --- |
| `argvus-theme-one-dark` | Uno scuro |
| `argvus-theme-dracula` | Dracula |
| `argvus-theme-silver-dark` | Argento Scuro |
| `argvus-theme-slate-dark` | Ardesia scura |
| `argvus-theme-universe` | Universo |
| `argvus-theme-gruvbox-high-dark` | Gruvbox Alto Scuro |
| `argvus-theme-gruvbox-dark` | Gruvbox Scuro |
| `argvus-theme-rose-pine` | Pino Rosato |
| `argvus-theme-tokyo-night` | Notte di Tokio |
| `argvus-theme-solitude` | Solitudine |
| `argvus-theme-sunset` | Tramonto |
| `argvus-theme-matrix` | Matrice |
| `argvus-theme-monokai-dark` | Monokai scuro |

**Temi chiari**

| Pacchetto | Tema |
| --- | --- |
| `argvus-theme-github-light` | GitHub Chiaro |
| `argvus-theme-solarized-light` | Solarized Chiaro |
| `argvus-theme-nord-light` | Nord Chiaro |
| `argvus-theme-one-light` | One Chiaro |
| `argvus-theme-everforest-light` | Everforest Chiaro |
| `argvus-theme-catppuccin-latte` | Catppuccin Latte |
| `argvus-theme-gruvbox-light` | Gruvbox Chiaro |
| `argvus-theme-watercolor` | Acquerello |

I temi integrati **ARGVUS Dark** e **ARGVUS Light** non richiedono un pacchetto separato; sono inclusi in `argvus-appearance`.

## Controlla cosa è installato

Elenca i pacchetti di temi installati con:

```bash
pacman -Qs argvus-theme
```
Apri il Centro di Controllo e vai su **Aspetto → Temi → Temi Ufficiali** per vedere i temi attualmente disponibili nel selettore. Un tema che è installato ma manca da quell'elenco è un problema di impacchettamento; consulta la sezione di risoluzione dei problemi della guida [Themes](/docs/components/argvus-themes/).

## Aggiungere un tema proprio

Un tema è un manifesto, quindi un tema proprio non ha bisogno di un pacchetto. Crea `~/.local/share/argvus/themes/<id>/theme.toml`, dove il nome della directory è l'ID del tema (lettere minuscole, cifre e trattini singoli):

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
Solo `bg`, `fg` e `accent` sono richiesti: ogni altro colore ha un valore predefinito derivato da essi, e il manifesto ne definisce uno solo per modificarlo. Controllalo, quindi applicalo come qualsiasi altro tema:

```bash
argvus theme check ~/.local/share/argvus/themes/mist
argvus theme apply mist
```
`argvus theme list` mostra i tuoi temi accanto a quelli ufficiali (vince un tema ufficiale con lo stesso ID). I tuoi temi appaiono nel menu dei temi (`SUPER + Shift + T`); il greeter pre-login non può leggere la tua directory home, quindi mantiene l'ultimo tema ufficiale che hai applicato mentre uno dei tuoi temi è attivo.

Le copie per tema che le versioni precedenti di ARGVUS scrivevano sotto `~/.config/argvus/data/<app>/themes/` non vengono più lette. Il primo cambio di tema dopo l'aggiornamento le sposta in `~/.config/argvus/data/backups/theme-copies-<time>/`; per mantenere un file che hai modificato, mettilo in un tema tuo sotto `overrides/` e nominalo nella tabella `[overrides]` del manifesto.

## Rimuovere un tema

Rimuovi un singolo pacchetto tema con:

```bash
sudo pacman -R argvus-theme-<THEME_NAME>
```
Rimuovere un pacchetto di temi non elimina i profili importati. Se il tema rimosso è quello attualmente applicato, seleziona un altro tema dal Centro di Controllo prima di rimuoverlo.

## Creare un tema con lo skeleton

Rinomina la cartella come indicato e modifica `theme.toml`: imposta `id = "ocean-night"`, nome, `name_i18n`, categoria, palette e sfondo. Verifica dopo le modifiche. Pubblica il repository sul tuo server Git prima di eseguire `argvus theme install URL` e applicare il tema.

```sh
git clone https://github.com/argvus/argvus-skeleton-theme.git argvus-theme-ocean-night
cd argvus-theme-ocean-night
mv src/usr/share/argvus/themes/skeleton src/usr/share/argvus/themes/ocean-night
```

```sh
argvus theme check src/usr/share/argvus/themes/ocean-night
```

Per i pacchetti Arch Linux `.pkg.tar.zst`, usa `argvus-skeleton-theme-zst`, che include gli strumenti di creazione dei pacchetti. Lo skeleton Git non contiene Makefile, tools o packaging.

## Installare temi da Git

Installa un repository dello skeleton tramite HTTPS o SSH con le credenziali Git esistenti. L’installazione è per utente e non attiva il tema. `--ref` seleziona un branch o tag; `--replace` sostituisce un tema personale. Gli ID ufficiali installati sono protetti.

```sh
argvus theme install https://github.com/USER/argvus-theme-NAME.git
argvus theme install https://gitlab.com/USER/argvus-theme-NAME.git --ref v1.0
argvus theme install git@host:USER/argvus-theme-NAME.git --replace
argvus theme apply NAME
argvus theme uninstall NAME
```

Il tema appare in **Custom themes**; `r` aggiorna la pagina. Applica un altro tema prima di rimuovere quello attivo dal CLI o Control Center. Riapplica un tema sostituito.

Serve un solo tema schema 2 in `src/usr/share/argvus/themes/<id>/`, con ID corrispondente. Includi le immagini nel tema o in `src/usr/share/`. Gli script non vengono eseguiti. Sottomoduli e Git LFS non sono supportati. Installa `git` e `openssh` per SSH. Destinazione: `$XDG_DATA_HOME/argvus/themes/<id>`. I pacchetti ufficiali restano gestiti da pacman.

## Sfondi

```sh
argvus wallpapers
```

Digita per cercare appena si apre il selettore. Premi `Tab` per passare dal campo di ricerca alla griglia, poi usa le frecce per sfogliare. `Esc` cancella prima la ricerca, torna indietro e poi chiude.

```toml
wallpaper = "wallpapers/default.jxl"
wallpapers = ["wallpapers/alternate.jxl"]
```
