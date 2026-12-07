---
title: Lokalisasi
description: Gunakan ARGVUS dalam bahasa Inggris atau Portugis.
---

`argvus-i18n` menyediakan katalog bersama, yang `argvus i18n validate` perintah dan QML modul `org.argvus.i18n`. ARGVUS Kapal 18 bahasa interface: Arab, Bengali, Jerman, Inggris, Spanyol, Prancis, Hindi, Indonesia, Italia, Jepang, Korea, Portugis Brasil, Portugis Eropa, Rusia, Turki, Vietnam dan Cina Sederhana.

Asli ARGVUS aplikasi dan komponen shell mengkonsumsi katalog bersama. String yang diterjemahkan dapat digunakan oleh lebih dari satu repositori. Arab dan Urdu gunakan tata letak -to-left dengan didukung GTK, Quickshell dan antarmuka terminal.

Gunakan * * Control Center Averence Language & Daerah Bahasa * * untuk memilih ARGVUS Bahasa antarmuka. Ini menulis `ARGVUS_LANGUAGE` ke `$XDG_CONFIG_HOME/locale.conf` (biasanya `~/.config/locale.conf`). Misalnya, `ARGVUS_LANGUAGE=pt-PT` Memilih Portugis Eropa. Portugis Brasil (`pt-BR`) adalah pilihan yang terpisah. Katalog bahasa diinstal dengan ARGVUS, sehingga tidak tergantung pada `locale-gen`.

Panel Kendali, Taskbar, Widget Telemetry dan Dock langsung beralih ke bahasa antarmuka baru. Mulai sesi baru untuk menerapkannya ke komponen sesi. Pengaturan terpisah * * Regional Locale * * menulis `LANG` dan mengontrol format regional. Aplikasi gettext seperti Nautilus mengambil bahasanya dari bahasa ARGVUS, bukan dari `LANG`. Ini memerlukan lokal sistem yang dihasilkan; memungkinkan satu di `/etc/locale.gen` berjalan `locale-gen` dengan otorisasi administrator. Tata letak papan tik, varian dan peta kunci konsol adalah pengaturan terpisah.

# # Ketika variabel lingkungan menimpa perubahan

ARGVUS aplikasi dibaca `ARGVUS_LANGUAGE` dari pengguna `locale.conf`Jika tidak ada, mereka menyelesaikan regional `LANG` nilai ke katalog yang terpasang. Variabel lokal tidak override sebuah eksplisit `ARGVUS_LANGUAGE` preferensi. Aplikasi gettext membaca `LANGUAGE`, yang diatur sesi dari `ARGVUS_LANGUAGE` (tanda hubung menjadi garis bawah). Aplikasi pihak ketiga lainnya terus menggunakan sistem lokal regional.

Inspeksi nilai efektif dengan:

```sh
systemctl --user show-environment | rg '^(LANG|LC_|ARGVUS)='
locale
printf '%s\n' "$LANG"
localectl status
```

Periksa `~/.config/locale.conf` berisi sebuah valid `ARGVUS_LANGUAGE=<catalog>` nilai. Untuk mengubah format regional, gunakan * * Regional Locale * * dan pilih lokal yang dihasilkan. Setelah perubahan preferensi, Panel Kendali, Taskbar, Widget Telemetry dan Dock langsung memuat ulang bahasa di tempat. Saat salah satunya berubah, Control Center juga memperbarui lingkungan aktivasi dan menutup Nautilus yang berjalan, sehingga jendela berikutnya terbuka dalam bahasa baru (jendela Nautilus yang terbuka akan tertutup; buka kembali). Hyprland yang berjalan juga diperbarui, sehingga aplikasi yang dibuka dari peluncur atau pintasan keyboard memakai bahasa baru; aplikasi lain memerlukan login ulang. Kegagalan hanya dicatat. Aplikasi lain yang sedang berjalan dan komponen sesi tetap menampilkan bahasa lama hingga Anda log keluar dan masuk lagi. Lihat [Variabel Lingkungan] (/docs/reference/environment-variables/) untuk kontrak teknis dan mendahului.
