---
title: Calcolatrice ARGVUS
description: Base · Scientifica · Programmazione · Finanziaria · Conversione di unità
---

# Calcolatrice ARGVUS

`argvus calculator` · `SUPER + C` · launcher: **ARGVUS Calculator**

Scegliere un profilo in Impostazioni → Profilo con ↑/↓ e Invio oppure facendo clic. Profilo e opzioni vengono salvati subito e ripristinati al prossimo avvio. Ogni profilo conserva la propria espressione durante la sessione. Invio o = sostituisce l’espressione con il risultato senza selezionarlo, con il cursore alla fine.

I tassi sono percentuali per periodo; usare lo stesso periodo per tasso, numero e pagamento. I pagamenti avvengono a fine periodo. Il tasso zero è supportato. Gli interessi semplici e composti restituiscono il totale accumulato. La conversione è offline, senza valute. La cronologia salva fino a 100 voci con profilo, opzioni e campi finanziari; selezionare un risultato ripristina il contesto. Cancellare svuota anche il file salvato.

## Impostazioni

- `s Impostazioni` → **Profilo** → Base / Scientifica / Programmazione / Finanziaria / Conversione di unità.
- ↑ / ↓ · Enter · Escape / ←.
- **Copia risultato** · **Cronologia** · **Cancella cronologia**.
- **Base**: 370 × 420; **Scientifica**: 440 × 640.
- **Programmazione**: 520 × 640; **Finanziaria**: 440 × 640; **Conversione di unità**: 440 × 520.

## Base / Scientifica

`+ - * / %` · `50% = 0.5` · `1.5 = 1,5` · `2+2` → Enter → `4` → `+2` → Enter → `6`.

`sin`, `cos`, `tan`, `asin`, `acos`, `atan`, `sqrt`, `log`, `ln`, `exp`, `pi`, `e`, `^`, `(`, `)`.

**Unità angolare**: Gradi / Radianti. `-2^2 = -4`; `2^3^2 = 512`; `2*pi`.

IEEE 754 / f64 · 15 cifre significative · 4096 byte · 64 livelli di analisi.

## Programmazione

Predefinito: decimale, 64 bit con segno. L’aritmetica ritorna entro la larghezza scelta; lo scorrimento destro con segno conserva il segno. La divisione intera tronca verso zero. Divisione per zero e scorrimenti fuori da [0, bits) sono errori. Senza prefisso si usa la base scelta. Cambiare base converte l’espressione valida; larghezza o segno reinterpretano gli stessi bit.

- **Base**: 2 / 8 / 10 / 16; **Dimensione parola (bit)**: 8 / 16 / 32 / 64.
- **Con segno** / **Senza segno** · `0b1010`, `0o12`, `0xA`.
- `+ - * / %`, `AND OR XOR NOT`, `<< >>`, `& | ^ ~`, `(`, `)`.
- `9007199254740993+2 = 9007199254740995`; `0xFF AND 0b1010 = 10` (base 10).
- 8-bit: `255+1 = 0`; `NOT 0 = -1` (Con segno); `-7/2 = -3`.

## Finanziaria

Interesse semplice · Interesse composto · Rata fissa · Valore attuale · Valore futuro · Variazione percentuale.

- `P`: Capitale iniziale; `FV`: Importo futuro; `A`: Pagamento per periodo.
- `r`: Tasso per periodo (%) / 100; `n`: Numero di periodi.
- `G=(1+r)^n`; `H=(G-1)/r` (`r=0`: `H=n`).
- Interesse semplice: `P*(1+r*n)`; Interesse composto: `P*G`.
- Rata fissa: `P*G/H`; Valore attuale: `(FV+A*H)/G`; Valore futuro: `P*G+A*H`.
- Variazione percentuale: `(Importo finale - Importo originale) / Importo originale * 100`.

## Conversione di unità

Lunghezza · Massa · Temperatura · Area · Volume · Tempo · Velocità · Archiviazione dati.

**Da** / **A**: Impostazioni · `1500 m → 1.5 km` · `32 °F → 0 °C` · `K ≥ 0`.

`1 B = 8 bit`; `1 kB = 1000 B`; `1 KiB = 1024 B`; `US gal = 3.785411784 L`.

## Cronologia

100 · Profilo + `context` · `Cancella cronologia`.

`$XDG_DATA_HOME/argvus/calculator/history.json` (→ `~/.local/share/argvus/calculator/history.json`).

`$XDG_CONFIG_HOME/argvus/calculator/settings.json` (→ `~/.config/argvus/calculator/settings.json`).

`{"scientific":true}` → `{"profile":"scientific"}`; `{"scientific":false}` → `{"profile":"basic"}`.

`.desktop`: `/usr/share/applications/argvus-calculator.desktop` · `Name=ARGVUS Calculator` · `Exec=argvus calculator`.

Il testo segue Applications Font in Control Center → Appearance → Desktop Style → Fonts. Le applicazioni GTK ereditano gtk-font-name; le dimensioni di numeri e titoli restano. Il launcher legge apps_family generato e segue le modifiche.

L’intestazione unisce il badge ARGVUS nel colore di accento al nome dell’applicazione. Il piè di pagina cliccabile s Settings occupa una fascia a tutta larghezza con sfondo distinto del tema, nello stile del Control Center.

### ARGVUS Calculator (TUI)

```sh
argvus calculator --tui
argvus calculator --gui
```

- Intestazione: badge ARGVUS e **Calcolatrice ARGVUS**; il profilo attivo è mostrato a destra come `[ Profilo ]`.
- Pannello **Espressione**: il risultato è allineato a destra sull’ultima riga. A sinistra di quella riga c’è il riepilogo del profilo (gradi/radianti; base, dimensione della parola e con/senza segno; operazione finanziaria; categoria e unità di conversione) oppure un messaggio di stato o errore. In Finanziaria, il titolo del pannello è l’etichetta di capitale/importo e i campi finanziari sono elencati sotto l’espressione.
- Tastiera a 4 colonne. Il blocco numerico (`( ) ^ AC`, `7 8 9 ÷`, `4 5 6 ×`, `1 2 3 −`, `0 . % +`) è comune a tutti i profili. Scientifica aggiunge sopra `sin cos tan sqrt` e `log ln π e`; Programmazione aggiunge `A B C D`, `E F << >>` e `AND OR XOR NOT`.
- `÷ × −` inseriscono `/ * -`; `AC` cancella il campo attivo e il risultato. In Programmazione, il punto decimale e le cifre fuori dalla base selezionata sono attenuati e non fanno nulla.
- **= Calcola** è un pulsante a larghezza piena sotto la tastiera. La colonna **Cronologia** a destra elenca i risultati recenti (`espressione = risultato`) con il pulsante **Cancella cronologia**.
- `Tab` / `Shift+Tab` spostano il focus tra i campi di input, la tastiera, Calcola e Cancella cronologia. I tasti freccia si muovono sulla tastiera: ↓ dall’ultima riga va a Calcola, ↑ dalla prima riga torna ai campi. ↑/↓ si muovono anche tra i campi finanziari.
- `Invio` valuta in un campo oppure attiva il tasto o il pulsante con il focus. Digitare mentre un pulsante ha il focus riporta al campo attivo. `Ctrl+C` copia il risultato; incollare inserisce nel campo attivo.
- Mouse: un clic sinistro preme un tasto della tastiera, Calcola o Cancella cronologia, e un clic su un campo ne attiva il focus.
- Cancella cronologia (pulsante o `Canc`/`Del` nella pagina Cronologia) chiede conferma: `Invio` conferma, `Esc` annulla.
- `F2` apre le Impostazioni (profilo e opzioni del profilo). `F3` apre la pagina Cronologia (`Invio` riusa una voce con il suo profilo, `Canc`/`Del` cancella). `Esc` torna alla calcolatrice o la chiude.
- Le finestre strette (corpo sotto 76 colonne) nascondono la colonna Cronologia; F3 continua a funzionare. Le finestre basse riducono i tasti a una riga; una finestra troppo piccola mostra un messaggio.
