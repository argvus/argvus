---
title: Proyek
description: Pemilih proyek dan konfigurasi proyek, melalui proyek argvus.
---

`argvus projects` mencantumkan dan membuka proyek Anda. Ini adalah perintah dalam proses dari `argvus`
paket, dan `SUPER + O` membuka pemilih.

## Perintah

```text
argvus projects [--gui|--tui]      memilih proyek (SUPER + O), dalam antarmuka yang dipilih
argvus projects open SELECTOR      open a project by position, full path or unique name
argvus projects add [--root] DIR   add a project, or a root holding projects
argvus projects remove DIR         remove a project or root
argvus projects list               print configured roots and paths
argvus projects pick [PROMPT]      print the path picked from the list, for other tools
```

## Antarmuka

`argvus projects` membuka daftar dalam antarmuka yang dipilih di Control Center → Penampilan → Gaya Aplikasi → Antarmuka aplikasi → **ARGVUS Projects** (TUI secara default). `--gui` dan `--tui` memilih satu antarmuka untuk satu kali jalan. `argvus projects pick` mengikuti preferensi yang sama.

TUI terbuka dalam jendela mengambang 1060×700. Mengetik untuk memfilter; ↑ dan ↓ memilih; Tab dan Shift+Tab berpindah antara daftar dan tombol; ← dan → berpindah antartombol; Enter menjalankan tombol yang difokus; Esc menutup. Klik dan roda mouse juga berfungsi. Panel detail menampilkan jalur, cabang Git, dan pintasan. Tombolnya **Buka** dan **Salin jalur**.

## Apa itu proyek

Proyek adalah direktori yang terdaftar dalam konfigurasi (`/projects/paths`), atau subdirektori dari
root terdaftar di `/projects/roots`. Paling banyak sembilan proyek yang terdaftar: jumlah proyek
Pintasan `SUPER + CTRL + N`. Pembukaan proyek memfokuskan ruang kerja Hyprland-nya. Pertama kali a
proyek terbuka, ARGVUS memulai terminal dan editor mengatur `/projects/editor` di dalamnya.

Konfigurasi dibaca dan ditulis melalui `argvus config`, sehingga Pusat Kontrol dan
dia akan melihat daftar yang sama.

## Proyek ruang kerja dan bilah tugas

Open project workspaces appear in the workspace row. The active project shows its friendly label, path and shortcut in the tooltip. Inactive project workspaces stay hidden; the suitcase icon continues to list open projects across monitors.

Arahkan penunjuk ke folder Proyek di sebelah Agen AI dalam Utilitas untuk melihat proyek yang terbuka di semua monitor. Klik proyek untuk beralih ke ruang kerjanya.

Jalur direktori kanonik menentukan identitas ruang kerja yang stabil; mengubah urutan daftar akan mengubah pintasan, bukan ruang kerja. Proyek dengan nama direktori yang sama tetap terpisah, dan tautan simbolis ke direktori yang sama akan dihapus duplikatnya. Peluncuran terminal dan editor secara eksplisit menargetkan ruang kerja proyek. Editor yang menggunakan kembali proses/jendela yang ada dapat mempertahankan perilaku ruang kerja aplikasi itu sendiri.

Ruang kerja yang dibuka sebelum pembaruan tetap mempertahankan jendela dan nama aslinya. Membuka proyek setelah pembaruan menggunakan identitas turunan jalur barunya; tutup jendela proyek lama jika memungkinkan. Tidak ada asosiasi atau perpindahan otomatis yang dilakukan karena nama lama tidak dapat mengidentifikasi direktori dengan andal. Dengan nama direktori duplikat, gunakan picker, nomor, atau jalur kanonik lengkap, bukan nama yang ambigu.

Membuka proyek akan membuat ulang `$XDG_RUNTIME_DIR/argvus/project-workspaces.json` secara atom dari daftar proyek yang dikonfigurasi dan terjemahannya. Ini adalah metadata sesi untuk label ruang kerja dan keterangan alat, bukan konfigurasi; jangan mengeditnya. Buka kembali proyek setelah mengubah daftar atau bahasa untuk menyegarkan labelnya. Perbarui `argvus` dan `argvus-shell`, ditambah konfigurasi `argvus-shell`, untuk integrasi ini.

## Proyek

`argvus projects list --resolved` → `argvus launcher`

Peluncur utama memakai Quickshell/QML dan mesin Rust lokal untuk aplikasi, jendela, pengaturan, tindakan, proyek, host SSH, berkas, dan pintasan. Pengindeksan awalnya nonaktif; pilih folder secara eksplisit. Hanya nama dan jalur yang diindeks, bukan isi dokumen. Berkas terbaru bergantung pada catatan XDG. Berkas tersembunyi dikecualikan secara bawaan dan symlink direktori tidak diikuti.

`Super + O` membuka pemilih di antarmuka yang dipilih (TUI secara default). **Cari berdasarkan nama atau jalur**. `↑` / `↓` · `Enter` · `Esc`
