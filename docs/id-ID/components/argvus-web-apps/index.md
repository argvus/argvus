# ARGVUS Web Apps

Buka Web Apps dari peluncur atau dengan perintah di bawah. Masukkan nama dan URL HTTP atau HTTPS, lalu simpan. Aplikasi tersimpan dapat dicari, dibuka, diubah, dan dihapus.

Pilih GTK atau TUI untuk Web Apps di Pusat Kontrol dengan perintah berikut.

```sh
argvus control-center appearance web-apps
argvus web-apps --gui
argvus web-apps --tui
argvus web-apps list
argvus web-apps create --name Example --url https://example.org
argvus web-apps edit <id> --profile isolated
argvus web-apps launch <id>
argvus web-apps remove <id> --yes
```

Di TUI, jendela berisi kolom pencarian, daftar Web Apps, dan panel detail. Panel detail menampilkan nama, URL, peramban, profil, dan sumber ikon, serta tombol Buka, Baru, Edit, dan Hapus. Tab dan Shift+Tab memindahkan fokus antara daftar dan tombol. Enter menjalankan tombol yang difokus; dari daftar, Enter membuka Web App yang dipilih, atau membuat yang baru jika belum ada Web App. Panah atas dan bawah memilih Web App, dan roda mouse menggulir daftar. Di formulir, Tab dan panah atas-bawah berpindah antara kolom serta tombol Simpan dan Batal. Enter mengedit kolom teks atau memilih opsi berikutnya pada kolom yang memiliki pilihan. Panah kiri dan kanan mengubah kolom yang memiliki opsi. Di daftar, Ctrl+N membuat, Ctrl+E mengedit, dan Ctrl+Delete menghapus. Di formulir, Ctrl+S menyimpan. Esc menutup aplikasi atau keluar dari formulir. Mouse dapat mengklik baris, kolom, dan tombol.

Pilihan otomatis mengutamakan peramban bawaan yang kompatibel, lalu mencari peramban terpasang lain. Ikon bisa berasal dari situs, berkas, URL gambar, atau tema. Profil bersama memakai sesi yang ada. Profil terisolasi memisahkan kuki dan pengaturan. Penghapusan datanya memerlukan konfirmasi tersendiri.

[English reference](../../../en/components/argvus-web-apps/index.md)
