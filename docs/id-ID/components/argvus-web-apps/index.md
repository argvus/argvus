# ARGVUS Web Apps

Buka Web Apps dari peluncur atau dengan perintah di bawah. Masukkan nama dan URL HTTP atau HTTPS, lalu simpan. Aplikasi tersimpan dapat dicari, dibuka, diubah, dan dihapus.

Pilih GTK atau TUI untuk Web Apps di Pusat Kontrol dengan perintah berikut.

```sh
argvus control-center appearance web-apps
argvus web-apps --gtk
argvus web-apps --tui
argvus web-apps list
argvus web-apps create --name Example --url https://example.org
argvus web-apps edit <id> --profile isolated
argvus web-apps launch <id>
argvus web-apps remove <id> --yes
```

Pilihan otomatis mengutamakan peramban bawaan yang kompatibel, lalu mencari peramban terpasang lain. Ikon bisa berasal dari situs, berkas, URL gambar, atau tema. Profil bersama memakai sesi yang ada. Profil terisolasi memisahkan kuki dan pengaturan. Penghapusan datanya memerlukan konfirmasi tersendiri.

[English reference](../../../en/components/argvus-web-apps/index.md)
