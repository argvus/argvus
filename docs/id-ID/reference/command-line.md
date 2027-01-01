---
title: Baris perintah
description: Perintah argvus, sub-perintahnya, flag yang disimpan untuk pengikatan kunci, dan di mana masing-masing perintah dijalankan.
---

`/usr/bin/argvus` adalah titik masuk publik ARGVUS. Ini adalah salah satu program Rust yang dibuat dari peti `argvus-cli`. Setiap subperintah dijalankan di dalam program itu, menjalankan helper yang dapat dieksekusi dari direktori perintah, atau menjalankan skrip yang dikemas.

Jalankan `argvus --help` untuk daftar yang diinstal dengan versi Anda. Sub-perintah ditulis tanpa awalan `--`. Formulir `--` disimpan hanya jika pengikatan kunci atau entri desktop menggunakannya.

## Tempat setiap perintah dijalankan

- **Dalam proses:** perintahnya adalah pustaka ruang kerja dan dijalankan di dalam `argvus`. Tidak ada executable terpisah. Ini adalah `config`, `theme`, `i18n`, `keys`, `gpg`, `projects`, `ssh`, `terminal`, `system-monitor`, `network`, `bluetooth`, `focus status`, `widget-telemetry`, `tui-terminal`, `sensors` dan `setup`.
- **Helper:** executable terpisah di `/usr/lib/argvus/commands/`, diinstal oleh paket `argvus`. Ini adalah `control-center` (aplikasi terminal), `argvus-du` (diluncurkan dengan `argvus du`) dan aplikasi GTK 4 `taskbar-calendar`, `removable-devices`, `focus` dan `clock`.
- **Private executable:** executable yang diinstal paket lain di `/usr/lib/argvus/commands/`. `argvus` hanya memulainya. Ini termasuk `session`, `start`, `tty`, `sessionctl`, `launcher`, `snippets`, `git`, `app-profiles-yazi-keymap`, `notifications`, `displayctl`, `firewall`, `accounts`, `taskbar-actions` dan `greeter-*` titik masuk.
- **Skrip:** skrip shell terpaket yang dijalankan dengan `/bin/sh`. Ini adalah perintah skrip Hyprland yang tercantum di bawah.

`ARGVUS_COMMANDS_DIR` mengubah direktori perintah, untuk pengujian dan pemeriksaan `DESTDIR`. Eksekusi pribadi yang tidak ditemukan di sana dicari di `PATH`.

## Satu jendela per aplikasi

Sebagian besar aplikasi ARGVUS hanya memiliki satu jendela. Menjalankannya lagi tidak membuka jendela kedua. Jika jendela sudah terbuka, Hyprland memfokuskannya (berpindah ke workspace-nya jika berada di workspace lain) dan perintah baru berakhir tanpa membuka apa pun. Ini berlaku untuk:

- pemilih terminal yang dimulai dengan `argvus launcher`, `clipboard`, `snippets`, `calculator`, `wallpapers`, `ai-agents`, dan `weather --tui`;
- overlay GTK `argvus clipboard --gui` dan `argvus weather --gui`. Keduanya adalah overlay layer-shell tanpa workspace sendiri, jadi panggilan kedua tidak melakukan apa-apa: tidak membuka salinan dan tidak menutup yang pertama. `argvus weather-location` memiliki kunci sendiri;
- `argvus control-center` dan `argvus game-snake`;
- paket mandiri `argvus-connect`, `argvus-todo`, `argvus-backup`, dan `argvus-wellness`, yang menerapkan aturan yang sama di repositori masing-masing.

Di luar Hyprland tidak ada jendela yang bisa ditemukan, sehingga berkas kunci `argvus-<name>.lock` di `$XDG_RUNTIME_DIR` (atau `/tmp` jika tidak diatur) yang menentukan.

Pengecualian: `argvus ferret` boleh membuka beberapa jendela. `argvus terminal`, `argvus spf`, dan `argvus yazi` tidak dibatasi pada satu jendela. `argvus viewer` tidak dibatasi pada satu jendela; setiap kali dijalankan, jendela baru terbuka. `argvus files` juga tidak dibatasi pada satu jendela; setiap kali dijalankan, jendela baru terbuka.

## Subperintah

| Perintah | Berjalan | Catatan |
| --- | --- | --- |
| `argvus config ...` | Dalam proses | Model dan alat konfigurasi. Juga dijangkau oleh `theme-switch` dan `effects-toggle`. |
| `argvus theme ...` | Dalam proses | `apply ID` adalah pengalih tema (sama dengan `theme-switch`). Pembuatan tema: `list` tema yang diinstal, `check DIRECTORY` tema terhadap template yang diinstal, `render ID [--variant sticky\|spaced] [--accent #RRGGBB] [--output DIRECTORY]`. Lihat [Penampilan dan tema](/docs/developer-guide/subsystems/appearance-and-themes/). |
| `argvus i18n ...` | Dalam proses | Terjemahan: `get DOMAIN KEY [name=value...]`, `locale`, `list`, `validate [LOCALE]`. |
| `argvus keys ...` | Dalam proses | Manajer kunci SSH. `gpg` adalah alias untuk subperintah GPG. |
| `argvus gpg ...` | Dalam proses | Kunci GPG: `list`, `status`, `generate`, `export-public`, `export-private`, `import`, `import-private`, `delete`, `edit`, `keyserver`. |
| `argvus projects ...` | Dalam proses | Pemilih proyek, dalam antarmuka yang dipilih untuk ARGVUS Projects (`--gui` atau `--tui` untuk satu kali jalan). |
| `argvus ssh ...` | Dalam proses | Pemilih host SSH, dalam antarmuka yang dipilih untuk ARGVUS SSH: `[--gui\|--tui]`, `open HOST`, `list`. Kecuali `list`, memerlukan layanan SSH (`sshd.service` atau `sshd.socket`) yang berjalan. |
| `argvus terminal ...` | Dalam proses | Profil terminal ARGVUS. |
| `argvus system-monitor ...` | Dalam proses | Monitor sistem btop; `--gpu` memilih kotak khusus GPU, dan `--panel [--cpu|--mem|--gpu]` menyematkannya di shell ARGVUS TUI. |
| `argvus du` | Pembantu (aplikasi terminal) | Membuka ARGVUS Disk Usage Analyzer di jendela Kitty khusus dan menjalankan ncdu. |
| `argvus network ...` | Dalam proses | Status dan kontrol NetworkManager (`networkctl` disimpan sebagai alias). |
| `argvus bluetooth ...` | Dalam proses | Status dan kontrol Bluetooth (`bluetoothctl` disimpan sebagai alias). |
| `argvus widget-telemetry block ...` | Dalam proses | Blok telemetri Taskbar. Ini adalah jalur panas bar. || `argvus widget-telemetry toggle ...` | Dalam proses | Mengaktifkan dan menonaktifkan blok telemetri, serta urutannya. |
| `argvus game-snake` | Eksekusi pribadi | Game terminal Snake, dari proyek independen `argvus-game-snake`, merupakan paket opsional. Di luar terminal, ia membukanya. |
| `argvus connect` | Eksekusi pribadi | ARGVUS Connect, Google Drive sebagai folder dengan akses baca dan tulis, dari paket independen `argvus-connect`, merupakan paket opsional. Jika belum terpasang, perintah berhenti dan menampilkan cara pemasangannya (`sudo pacman -S argvus-connect`). Bentuk: `argvus connect [--gui\|--tui\|status\|login\|logout\|mount\|unmount\|sync]`. |
| `argvus todo` | Eksekusi pribadi | ARGVUS TODO, pengelola tugas lokal (proyek, bagian, dan tugas) dengan jendela GTK dan TUI, dari paket independen `argvus-todo`, merupakan paket opsional. Jika belum terpasang, perintah berhenti dan menampilkan cara pemasangannya (`sudo pacman -S argvus-todo`). Bentuk: `argvus todo [--gui\|--tui\|quick-add\|backup\|backups\|verify\|restore\|export-json\|import-json]`. Semua argumen diteruskan tanpa perubahan. |
| `argvus backup` | Eksekusi pribadi | ARGVUS Backup, alat cadangan berbasis restic dengan jendela GTK dan TUI, dari paket independen `argvus-backup`, merupakan paket opsional. Jika belum terpasang, perintah berhenti dan menampilkan cara pemasangannya (`sudo pacman -S argvus-backup`). Bentuk: `argvus backup [--gui\|--tui\|quick\|presets\|run\|snapshots\|restore\|status]`. Semua argumen diteruskan tanpa perubahan. |
| `argvus wellness` | Eksekusi pribadi | ARGVUS Wellness, pengingat untuk istirahat mata, minum air, dan bergerak, dengan jendela GTK dan TUI, dari paket independen `argvus-wellness`, merupakan paket opsional. Jika belum terpasang, perintah berhenti dan menampilkan cara pemasangannya (`sudo pacman -S argvus-wellness`). Bentuk: `argvus wellness [--gui\|--tui\|status\|hydration\|break\|done\|snooze\|skip\|pause\|resume\|stats]`. Semua argumen diteruskan tanpa perubahan. |
| `argvus viewer` | Eksekusi pribadi | ARGVUS Viewer, penampil gambar dan PDF dengan jendela GTK, dari paket independen `argvus-viewer`, yang dipasang `argvus` sebagai dependensi. Jika belum terpasang, perintah berhenti dan menampilkan cara memasangnya (`sudo pacman -S argvus-viewer`). Bentuk: `argvus viewer [--fullscreen] [--slideshow] [--page NUMBER] [PATH...]`. Semua argumen diteruskan tanpa perubahan. |
| `argvus files` | Eksekusi pribadi | ARGVUS Files, pengelola file dengan jendela GTK 4, dari paket independen `argvus-files`, yang dipasang `argvus` sebagai dependensi. Jika belum terpasang, perintah berhenti dan menampilkan cara memasangnya (`sudo pacman -S argvus-files`). Bentuk: `argvus files [--select] [--split] [PATH...]`. Semua argumen diteruskan tanpa perubahan. |
| `argvus wallpapers [--gui\|--tui]` | Dispatcher → jendela GTK atau galeri terminal | ARGVUS Wallpapers, galeri wallpaper. Tanpa flag, perintah ini membuka antarmuka yang dipilih untuk ARGVUS Wallpapers di Antarmuka aplikasi (secara default galeri terminal); `--tui` membuka galeri terminal dan `--gui` jendela GTK, untuk satu kali jalan. |
| `argvus firewall` | Eksekusi pribadi | ARGVUS Firewall, firewall komputer ini, dengan jendela GTK dan TUI, dari paket `argvus-firewall`. Tanpa perintah, aplikasi membuka antarmuka yang dipilih untuk ARGVUS Firewall. Bentuk: `argvus firewall [--gui\|--tui]`, `on [--yes]`, `off`, `status [--json]`, `rules`, `apply FILE [--yes]`, `export`. |
| `argvus control-center [page]` | Pembantu (aplikasi terminal) | Membuka Pusat Kontrol, atau memfokuskan jendela yang sudah terbuka. |
| `argvus welcome [--if-needed]` | Operator → Pusat Kontrol | Membuka halaman Selamat Datang yang terintegrasi di Pusat Kontrol. `--if-needed` dibuka satu kali kecuali kemajuan per pengguna mencatat bahwa Selamat Datang telah ditampilkan, diselesaikan, atau ditutup. |
| `argvus taskbar-calendar [args]` | Aplikasi GTK 4 | Defaultnya adalah `toggle`. |
| `argvus removable-devices [args]` | Aplikasi GTK 4 | Defaultnya adalah `menu`. |
| `argvus focus [--toggle] [--start\|--pause] [--x X --y Y] [--bar-bottom PX --bar-right PX]` | Aplikasi GTK 4 | Munculan Fokus ARGVUS. Satu contoh per sesi. |
| `argvus focus status --taskbar [--follow]` | Dalam proses | Memancarkan indikator bilah tugas Fokus sebagai Taskbar JSON; `--follow` mengalirkan perubahan tanpa memuat GTK. |
| `argvus capture ...` | Executable privat | Tangkapan layar, perekaman layar, pembacaan teks, dan riwayat tangkapan. Lihat bagian ARGVUS Capture di bawah. |
| `argvus clock [--toggle] [--background] [--page PAGE] [--x X --y Y] [--bar-bottom PX --bar-right PX]` | Aplikasi GTK 4 | Munculan Jam ARGVUS. Satu contoh per sesi; `--background` menjaga alarm tetap aktif tanpa popup. |
| `argvus loading-theme ...` | Dikemas `splash` di `/usr/lib/argvus/loading-theme/splash` | Hamparan isi ulang sesi langsung; saklar tema tidak menggunakannya. |
| `argvus session`, `start`, `tty`, `sessionctl` | Eksekusi pribadi | Titik masuk sesi dan pengontrol sesi. |
| `argvus greeter`, `greeter-session`, `greeter-tui`, `greeter-setup` | Eksekusi pribadi | Titik masuk yang lebih ramah. |
| `argvus accounts` | Eksekusi pribadi | Alat akun. |
| `argvus launcher`, `snippets`, `git` | Eksekusi pribadi | Alat peluncur dan pemetik. |
| `argvus tui-terminal` | Dalam proses | Pembungkus terminal untuk aplikasi TUI. |
| `argvus sensors` | Dalam proses | Ikhtisar suhu langsung dari `sensors -j`. |
| `argvus virtualization [environment]` | Dalam proses | Menampilkan hypervisor mesin ini, atau `none` pada perangkat keras fisik. `environment` menampilkan variabel sesi untuk mesin virtual (`ARGVUS_VIRTUALIZATION`, `ARGVUS_VM_RENDERER`, `AQ_NO_MODIFIERS`, dan dengan rendering perangkat lunak, `LIBGL_ALWAYS_SOFTWARE` dan `ARGVUS_LOW_POWER`). Lihat [Mesin virtual](/docs/user-guide/virtual-machines/). |
| `app-profiles-yazi-keymap` | Eksekusi pribadi | Pembantu peta kunci. |
| `argvus notifications`, `displayctl`, `taskbar-actions` | Eksekusi pribadi | Pemberitahuan, tampilan, dan tindakan bilah tugas. |
| `argvus setup [options]` | Dalam proses | Menyalin paket default ke dalam konfigurasi pengguna. Lihat di bawah. |

Indikator notifikasi memantau mode Jangan Ganggu Dunst dengan `argvus notifications taskbar --follow`. Jika pemantauan berbasis peristiwa tidak tersedia, bilah tugas menjalankan perintah status yang ada setiap dua detik.

Indikator perekaman menerima status dari `argvus capture video status --taskbar --follow`, satu baris JSON untuk setiap perubahan. Jika pemantauan peristiwa tidak tersedia, bilah tugas menjalankan `argvus capture video status` setiap detik.

Argumen diteruskan tanpa perubahan, termasuk spasi dan nilai kosong. Input standar, output, kesalahan, sinyal, dan status keluar adalah milik perintah yang dijalankan. Nama yang tidak dikenal gagal dengan petunjuk untuk menjalankan `argvus --help`. Perintah yang berjalan dalam proses menolak argumen yang tidak valid UTF-8 (status keluar 2) alih-alih meneruskan nilai yang diubah; perintah yang menjalankan program terpisah menerima byte tidak berubah.

## Bendera dan alias

Nama-nama ini ada agar pengikatan tombol, entri desktop, dan skrip lama tetap berfungsi. Lebih suka formulir subperintah dalam kode baru.

| Bendera atau alias | Setara |
| --- | --- |
| `--control-center`, `--about`, `--default-apps` | `control-center` (dengan halaman `about` dan `apps`) |
| `--printers` / `argvus printers` | `control-center printers` |
| `--displays`, `--monitors` halaman | `control-center displays` |
| `--network-interfaces` | `control-center network interfaces` |
| `--system-monitor`, `--terminal`, `--game-snake` | `system-monitor`, `terminal`, `game-snake` |
| `--calendar`, `--removable-devices`, `--storage` | `taskbar-calendar`, `removable-devices` |
| `--focus`, `--clock` | `focus`, `clock` |
| `--spf`, `--superfile` | pengelola file (`spf`) |
| `--yazi`, `--yazy` | peramban file (`yazi`) |
| `--setup` | `setup` |
| `--start-desktop` | memulai `tty` (tidak ada argumen yang diteruskan) |
| `--version`, `-V`, `version` | mencetak `ARGVUS <version>` |
| `help`, `--help`, `-h` | mencetak penggunaan || `networkctl`, `bluetoothctl` | `network`, `bluetooth` |
| `widget-telemetry-toggle`, `widget-telemetry-block` | `widget-telemetry toggle`, `widget-telemetry block` |
| `theme-switch` | `config theme-apply` |
| `effects-toggle` | `config effects` |

Pusat Kontrol menerima tanda halaman lama sebagai argumen pertamanya dan memetakannya ke nama halaman. Contoh: `--apps` menjadi `apps`, `--keyboard-layout` menjadi `locale`, dan `--hostname` menjadi `system`.

## Perintah skrip Hyprland

Ini menjalankan skrip yang dikemas dan digunakan oleh konfigurasi Hyprland:

`scratchpad`, `spaces-switch`, `toggle-sidebar`, `brightness-switch`, `toggle-mode`, `keep-awake [status|status-json|on|off|toggle]`, `hypr-power-menu`.

`argvus hypr-screenshot` adalah nama sebelumnya dari `argvus capture`, dan opsinya diterjemahkan ke `argvus capture`. Salinan `hypr-screenshot.sh` di konfigurasi pengguna hanya menggantikan rute ini. Lihat bagian ARGVUS Capture di bawah.

Skrip dalam konfigurasi pengguna akan menggantikan skrip yang dipaketkan. Urutan pencarian: salinan konfigurasi pengguna, lalu salinan data ARGVUS, lalu salinan status, lalu salinan yang dihasilkan, dan baru kemudian file paket di bawah `/usr/share/argvus`.

## ARGVUS Emoji

`.desktop`: `/usr/share/applications/argvus-emoji.desktop` · `Exec=argvus emoji-picker` · `Icon=argvus-emoji`.

`argvus emoji-picker` (`Super + .`). ←↑↓→  Tab   / Cari berdasarkan nama atau kata kunci   Enter Sisipkan   Ctrl+C Salin   Ctrl+D Favorit   Esc.

Pemilih dibuka pada tab Semua. Tombol panah kiri dan kanan berpindah kategori. Di versi terminal (`--tui`), Tab memutar fokus di antara daftar, Sisipkan, Salin, dan Favorit; Shift+Tab berjalan mundur. Enter menjalankan tombol yang difokuskan; dari daftar, Enter menyisipkan emoji. Saat sebuah tombol difokuskan, tombol panah kiri dan kanan memilih nada kulit. Tombol panah atas dan bawah menavigasi daftar emoji.

## Contoh

```sh
argvus control-center displays
argvus taskbar-calendar toggle
argvus widget-telemetry block header system
argvus widget-telemetry toggle status
argvus i18n get widget-telemetry label.device
argvus config get /appearance/theme
argvus network status
argvus bluetooth status
argvus gpg list
```

## Pengaturan

`argvus setup` menyalin paket default dari `/usr/share/argvus/<app>` ke `~/.config/argvus/data/<app>`, sehingga Anda dapat menyesuaikannya. Itu tidak pernah mengedit file yang dikemas.

```sh
argvus setup --copy <app>          # copy one packaged app
argvus setup --copy-all            # copy every packaged app directory
argvus setup --copy <app> --force  # back up the existing destination first
argvus setup --copy <app> --dry-run
```

Tujuan yang sudah ada dilaporkan dan dibiarkan saja, kecuali `--force` diberikan. Dengan `--force`, direktori yang ada diubah namanya menjadi `<name>.bak-<timestamp>` sebelum penyalinan.

Aplikasi `argvus` istimewa: ia menyalin konten direktori paketnya ke root konfigurasi. Karena root konfigurasi sudah ada saat pengaturan dijalankan, `--copy argvus` memerlukan `--force` dalam kode saat ini.

Penyiapan memvalidasi setiap opsi sebelum mengubah apa pun. Nama aplikasi yang tidak valid (kosong, dimulai dengan `.`, atau berisi `/`) ditolak.

## Sesi dan muat ulang

`SUPER + SHIFT + R` menjalankan `argvus sessionctl reload`. Pengontrol sesi menerapkan konfigurasi yang dihasilkan dan hanya memulai ulang komponen yang dimilikinya. Itu tidak menyalin `/usr/share/argvus` ke direktori home, dan tidak menggantikan file JSON yang salah format.

## Cahaya Malam

Buka **Desktop & Input > Tampilan > Lampu Malam** atau jalankan `argvus control-center displays night-light`. Konfigurasikan suhu, aktivasi manual, dan jadwal lokal tetap melalui `argvus config display night-light`. Lihat [Night Light](/docs/user-guide/night-light/) untuk perintah, status, dan persyaratan waktu proses.

`argvus tui-terminal --frame TITLE FOOTER COMMAND [ARG...]` menjalankan perintah interaktif di dalam bingkai terminal ARGVUS bersama. Ctrl+E menutup bingkai; peneleponnya menyediakan footer yang dilokalkan. Gunakan ini di dalam terminal, atau sebagai perintah yang diteruskan ke `argvus tui-terminal --term kitty -- ...`. Bingkai selalu menangkap mouse dan menyimpan riwayat 10.000 baris. Ketika perintah meminta pelaporan mouse, bingkai meneruskan klik, seret, dan peristiwa roda ke perintah tersebut. Jika tidak, roda menggulir riwayat bingkai untuk perintah di layar utama (header menampilkan “↑ N”, jumlah baris yang digulir ke belakang), dan mengirim tombol panah ke perintah layar penuh. Seret dengan tombol kiri memilih teks di area konten dan menyalinnya ke clipboard saat tombol dilepas. Mengetik tombol atau menempel mengembalikan ke layar langsung.

`argvus tui-terminal --term kitty --profile ai-agents` menggunakan konfigurasi Kitty khusus dengan tab tersembunyi dan hanya pintasan clipboard. Penelepon memberikan perintah dan gelar; penempatan jendela ditangani oleh aturan Hyprland untuk kelas `argvus-ai`.

## Peluncur dan Pencarian

`argvus control-center launcher` · `argvus launcher`

`argvus config get /launcher --effective`

Atur pencarian: Favorit, Tampilkan berkas terbaru, Indeks nama berkas, Folder terindeks, Folder dikecualikan, Jeda pengindeksan, Sertakan berkas tersembunyi, Kurangi animasi.

`argvus launcher-engine serve`: JSON Lines. `argvus control-center --search-catalog`: JSON. `argvus control-center --search-id ID`. `argvus projects list --resolved`.

Buka dari peluncur aplikasi: **ARGVUS Theme Selector** · **ARGVUS Layout Mode**.

**ARGVUS Layout Mode** (`argvus layout-mode-menu`) (SUPER + Shift + M). Pilih mode tata letak, susunan jendela, dan posisi bilah tugas. **Tab**: Sticky / Spaced ⇄ Tile / Floating · Top / Bottom. **↑ / ↓ / ← / →**: Pilih. **Enter**: Terapkan. **Esc**: Tutup. Menerapkan tata letak mempertahankan wallpaper saat ini.

Pemilih tema dan mode menampilkan kemajuan di jendelanya tanpa splash sesi. Posisi akhir taskbar disiapkan sebelum pemuatan ulang; restart yang diperlukan digabung dalam satu transaksi systemd.

`argvus-lifecycle` · `SUPER + Esc`

`argvus lock` · Hyprlock

ARGVUS Lifecycle mengikuti radius sudut jendela yang berlaku dan pengaturan blur global Hyprland. Saat animasi aktif, transisi selalu memakai fade.

Saat Lifecycle terbuka, klik dan gulir desktop diblokir pada semua monitor, dan pintasan biasa Hyprland ditangguhkan.

## ARGVUS Keybindings

`argvus keybindings` · `SUPER + Shift + ?`

`↑ / ↓` Navigasi · `Tab` Ganti panel · `/` Cari · `Esc` Tutup

Sudut panel mengikuti pengaturan pembulatan di Pusat Kontrol atau pemilih mode.

**ARGVUS Papan klip** · `argvus clipboard` · `Super + H` · `↑` `↓` (Navigasi) · `/` (Cari) · `Enter` (Salin) · `Delete` (Hapus riwayat) · `Esc` (Tutup)

**ARGVUS Papan klip (TUI)** · `argvus clipboard --tui` · `↑` `↓` (Navigasi) · Ketik (Cari) · `Enter` (Salin) · `Ctrl+D` (Hapus riwayat) · `Esc` (Tutup)

**ARGVUS Waktu tunggu penguncian** · `argvus idle-timeout` · `Super + Shift + L` · `↑` `↓` (Navigasi) · `Enter` (Pilih) · `Esc` (Tutup)

**ARGVUS Cuaca** · `argvus weather` · `Super + Shift + W` · Sekarang · 24 jam berikutnya · 7 hari

- `argvus weather --gui` · Per jam / Harian · Tab Tab · ←/→ Navigasi · R Segarkan · L Lokasi · U Satuan suhu · Esc Tutup
- `argvus weather --tui` · Sekarang / 24 jam berikutnya / 7 hari · `Tab` / `← →` Tab · `↑ ↓` Gulir · `R` Muat ulang · `L` Lokasi · `Esc` Tutup

Lokasi · `argvus weather-location`

**Tindakan** → **Satuan suhu** · `Enter` · °C ↔ °F

## ARGVUS Pembuat Kata Sandi

**ARGVUS Pembuat Kata Sandi** · `argvus password-generator` · `Super + Shift + P` · Peluncur → **ARGVUS Password Generator**

Control Center → Penampilan → Gaya Aplikasi → Antarmuka aplikasi → ARGVUS Password Generator · TUI (Baku) / GTK

- **Acak** · 8–100 karakter · Angka · Simbol
- **Kata** · 3–20 bagian · Mulai dengan huruf kapital · Gunakan kata lengkap
- **PIN** · 3–12

`↑` `↓` / `Tab` Navigasi · `←` `→` Pilih jenis kata sandi / Karakter / Bagian · `Enter` / `Space` Jungkitkan

`C` **Salin kata sandi** · `R` **Buat kata sandi baru** · `Esc` Tutup

### ARGVUS Emoji / ARGVUS Clipboard

```sh
argvus emoji-picker --tui
argvus emoji-picker --gui
argvus clipboard --tui
argvus clipboard --gui
```

### ARGVUS Launcher (TUI)

```sh
argvus launcher --tui
argvus launcher --gui
```

### ARGVUS AI Agents / ARGVUS Removable Devices (TUI)

```sh
argvus ai-agents --tui
argvus-ai uninstall --tui
argvus removable-devices --tui
argvus removable-devices --tui devices
```

Enter membuka agen di jendela terpisah dan menutup pemilih.

### ARGVUS Calculator (TUI)

```sh
argvus calculator --tui
argvus calculator --gui
```

- `F2` · ⚙
- `F3` · Riwayat

### ARGVUS Snippets (TUI)

```sh
argvus snippets --tui
argvus snippets --gui
```

### ARGVUS Wallpapers (TUI)

```sh
argvus wallpapers --tui
argvus wallpapers --gui
```

Tombol panah menggerakkan pilihan; `/` atau mengetik memulai pencarian; `Enter` memilih; `Tab` berpindah antara pencarian dan kisi; `Esc` menghapus pencarian, kembali, lalu menutup.

### ARGVUS TUI

Aplikasi TUI ARGVUS terbuka di jendela mengambang yang terpusat tanpa tab. Latar belakang Launcher diburamkan saat transparansi dan efek buram aktif.

**ARGVUS Emoji (TUI)** · 110 × 28 sel

`Enter` Sisipkan · `Ctrl+C` Salin

Klik kategori, emoji, bintangnya, atau tombol; roda mouse menggulir daftar.

## ARGVUS Capture

```text
argvus capture
argvus capture image [region|window|monitor|all] [--delay SECONDS] [--cursor] [--copy|--save|--annotate]
argvus capture video [toggle|stop|status] [region|window|monitor]
argvus capture text [region|window|monitor] [--lang LANGUAGE] [--stdout]
argvus capture history [--gui|--tui]
argvus capture video status --taskbar --follow
```

`argvus capture` membuka overlay. `region` membuka overlay dalam mode yang sesuai. `window`, `monitor`, dan `all` langsung bertindak: `image` mengambil gambar, `video toggle` memulai atau menjeda rekaman, dan `text` membaca teks. `video stop` menyimpan rekaman. `video status` mencetak satu baris status, dan `video status --taskbar --follow` mengalirkan status untuk bilah tugas. `history` membuka riwayat dalam antarmuka yang dipilih di Penampilan, kecuali `--gui` atau `--tui` diberikan.

`--delay` menerima `0`, `3`, `5`, atau `10` detik. `argvus capture --help` mencetak cara penggunaan. Tombol, preferensi, dan berkas dijelaskan di [ARGVUS Capture](/docs/components/argvus-capture/).

## OCR · Tesseract

```text
argvus ocr
argvus ocr --active-window --stdout
argvus ocr --lang por
argvus ocr --region '0,0 800x600' --stdout
argvus ocr languages
argvus ocr languages --json
argvus ocr language por
```

Gunakan kode model dengan `--lang` untuk satu tangkapan. Preferensi tersimpan tetap berlaku.

`tesseract` · `tesseract-data-eng` · `tesseract-data-por` · `grim`

`argvus ocr` tanpa `--active-window` atau `--region` meminta area dari ARGVUS Capture. Area dipilih di ARGVUS Capture dalam mode Teks. `slurp` tidak digunakan.

## Orca · AT-SPI

```text
argvus accessibility reader
argvus accessibility reader start
argvus accessibility scale
argvus accessibility scale MONITOR VALUE
argvus accessibility contrast on
argvus accessibility contrast off
argvus accessibility motion on
argvus accessibility motion off
argvus accessibility motion
```

## Dikte · whisper.cpp


```text
argvus dictation language pt
argvus dictation toggle
argvus dictation stop
argvus dictation cancel
argvus dictation status
```

`auto` · `en` · `pt`

`argvus dictation model import FILE`

**Pengenalan ucapan** · GTK / TUI. Pilih penampil transkrip di Antarmuka Aplikasi. Indikator perekaman tetap menggunakan GTK.

- GTK · `Enter` Hentikan · `Esc` Batal
- GTK / TUI · `Enter` Salin · `Esc` Tutup
  > Anda belum menyalin transkrip. Yakin ingin menutup jendela?

Mikrofon dibisukan. Aktifkan kembali mikrofon untuk menggunakan dikte.

### Alat Bantu · `argvus-assistive-tools`

- Pembaca layar (Orca) · `Super+Ctrl+S` · `argvus screen-reader toggle`
- Pengenalan suara (Whisper) · `Super+Ctrl+D` · `argvus dictation toggle`

Jika sedang berjalan, Orca otomatis dimulai ulang saat bahasa antarmuka ARGVUS berubah.
