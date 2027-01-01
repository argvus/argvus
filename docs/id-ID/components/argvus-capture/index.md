---
title: ARGVUS Capture
description: Tangkapan layar, perekaman layar, pembacaan teks dan kode QR, gambar tersemat, dan riwayat tangkapan, semuanya dari keyboard atau mouse.
---

ARGVUS Capture mengambil gambar layar dan merekam layar. Aplikasi ini juga membaca teks dan kode QR dari sebuah gambar. Aplikasi ini menggantikan skrip `hyprshot` yang lama. Aplikasi ini bekerja untuk sebuah area, jendela, monitor, atau semua monitor.

Buka dengan **Print**, atau jalankan:

```sh
argvus capture                 # buka overlay dalam mode Gambar
argvus capture image window    # tangkap jendela yang sedang fokus sekarang
argvus capture video toggle    # mulai atau jeda rekaman monitor yang sedang fokus
argvus capture text region     # pilih area dan baca teksnya
argvus capture history --gui   # buka riwayat sebagai jendela
```

Overlay menutupi layar. Pilih mode dan cakupan, lalu tekan **Enter** atau klik dua kali pada area yang dipilih.

## Perintah

```text
argvus capture
argvus capture image [region|window|monitor|all] [--delay SECONDS] [--cursor] [--copy|--save|--annotate]
argvus capture video [toggle|stop|status] [region|window|monitor]
argvus capture text [region|window|monitor] [--lang LANGUAGE] [--stdout]
argvus capture history [--gui|--tui]
```

- `image` tanpa cakupan, atau dengan `region`, membuka overlay. Dengan `window`, `monitor`, atau `all`, aplikasi langsung menangkap.
- `--delay` menerima nilai `0`, `3`, `5`, atau `10` detik. Hitung mundur ditampilkan terlebih dahulu.
- `--cursor` menyertakan penunjuk dalam gambar.
- `--copy`, `--save`, dan `--annotate` memilih tindakan hanya untuk tangkapan ini. Tanpa opsi ini, tangkapan langsung (`window`, `monitor`, atau `all`) disimpan dan disalin. Area di overlay memakai tindakan yang diatur di Preferensi.
- `video toggle` tanpa cakupan merekam monitor yang sedang fokus. `video region` membuka overlay dalam mode Video. `video window` merekam jendela yang sedang fokus. `all` tidak tersedia untuk rekaman.
- `video stop` menghentikan rekaman dan menyimpan berkas.
- `video status` mencetak satu baris status. `video status --taskbar --follow` mencetak satu baris JSON setiap kali status berubah. Bilah tugas memakai bentuk ini.
- `text` membaca teks dari area yang dipilih. `--lang` menerima kode bahasa, misalnya `por`. `--stdout` mencetak teks alih-alih menampilkannya.
- `history` menampilkan daftar tangkapan. Antarmukanya mengikuti preferensi di Penampilan. Lihat bagian Riwayat di bawah.

`argvus capture --help` mencetak cara penggunaan.

## Pintasan keyboard

Pintasan bawaan tercantum di [Pintasan keyboard](/docs/argvus-hyprland/keyboard-shortcuts/).

| Pintasan | Tindakan |
| --- | --- |
| `Print` | Buka ARGVUS Capture |
| `SHIFT + Print` | Buka riwayat tangkapan (`argvus capture history`) |
| `SUPER + Print` | Tangkap jendela yang sedang fokus (tanpa perlu klik) |
| `SUPER + Shift + Print` | Tangkap monitor yang sedang fokus |
| `SUPER + Ctrl + Print` | Baca teks (`argvus ocr`, lihat bagian Teks dan kode QR) |
| `SUPER + G` | Mulai, jeda, atau lanjutkan perekaman layar |
| `SUPER + Shift + G` | Hentikan dan simpan perekaman |

## Tombol di overlay

Setiap tombol bekerja di mode yang ditampilkan. Tombol yang tidak tercantum untuk sebuah mode tidak melakukan apa pun di mode itu.

| Tombol | Tindakan | Mode |
| --- | --- | --- |
| `1` | Mode Gambar | Semua |
| `2` | Mode Video | Semua |
| `3` | Mode Teks | Semua |
| `R` | Area | Semua |
| `W` | Jendela | Semua |
| `M` | Monitor | Semua |
| `A` | Semua monitor | Gambar |
| `D` | Jeda: bergantian 0, 3, 5, dan 10 detik | Semua |
| `K` | Sertakan penunjuk | Gambar |
| `O` | Suara sistem dalam rekaman | Video |
| `N` | Mikrofon dalam rekaman | Video |
| `L` | Bahasa untuk teks | Teks |
| `C` | Salin gambar | Gambar |
| `S` | Simpan dan salin gambar | Gambar |
| `E` | Beri anotasi | Gambar |
| `T` | Ekstrak teks | Gambar |
| `Q` | Baca kode QR | Gambar, Teks |
| `P` | Sematkan gambar ke layar | Gambar |
| `H` | Buka riwayat | Semua |
| `?` atau `F1` | Tampilkan bantuan | Semua |
| `Esc` | Kembali | Semua |
| `Enter` | Jalankan tindakan utama mode | Semua |
| Panah | Pindahkan bidikan, pilihan, atau target | Semua |
| `Ctrl` + Panah | Pindahkan satu piksel | Semua |
| `Shift` + Panah | Ubah ukuran pilihan | Semua |
| `Space` | Tetapkan sudut pertama, lalu sudut kedua | Semua |
| `Tab` | Jendela, monitor, atau kontrol berikutnya | Semua |

Huruf berfungsi dalam huruf besar atau kecil. Jika **Setelah memilih area** diatur ke **Tunggu tombol tindakan**, tekan salah satu tombol tindakan (`C`, `S`, `E`, `T`, `Q`, atau `P`) setelah Anda memilih area. Dalam mode Teks, `Enter` membaca teks. Dalam mode Video, `Enter` memulai rekaman.

## Mouse

Mouse melakukan pekerjaan yang sama dengan keyboard.

- Gerakkan penunjuk untuk menyorot jendela atau monitor.
- Seret untuk memilih area. Seret di dalam pilihan untuk memindahkannya, atau seret tepinya untuk mengubah ukurannya.
- Klik dua kali untuk mengonfirmasi area yang disorot.
- Klik kanan untuk kembali.

## Gambar

- **Salin** menempatkan gambar di clipboard.
- **Simpan dan salin** menyimpan berkas PNG dan menyalinnya. Jika berkas tidak dapat disimpan, gambar tetap berada di clipboard dan sebuah pesan memberitahukannya.
- **Beri anotasi** menyimpan gambar dan membukanya di editor anotasi (`satty`). Berkas asli tidak berubah. Salinan beranotasi disimpan di sebelahnya, dengan `- annotated` dalam namanya.
- **Ekstrak teks** dan **Baca kode QR** dijelaskan di bawah.
- **Sematkan** menyimpan gambar dan menampilkannya dalam jendela kecil di atas jendela lain. Lihat bagian Sematan.
- **Jeda** menunggu sebelum tangkapan, dengan hitung mundur. Memulai ARGVUS Capture lagi selama hitung mundur akan membatalkannya. Klik pada hitung mundur juga membatalkannya.

Setiap gambar yang disimpan diikuti oleh notifikasi. Notifikasi menawarkan **Buka**, **Buka folder**, dan **Beri anotasi**.

## Perekaman

- Menekan `2` membuka mode Video. Pilih area dan tekan **Enter**. Garis tipis menandai area yang direkam.
- **SUPER + G** merekam monitor yang sedang fokus. Tekan lagi untuk menjeda, dan sekali lagi untuk melanjutkan.
- **SUPER + Shift + G** menghentikan rekaman dan menyimpan berkas. Notifikasi muncul dengan **Buka** dan **Buka folder**.
- Rekaman ditulis dengan `gpu-screen-recorder`. Rekaman tetap berjalan ketika perintah yang memulainya selesai.
- Suara sistem dan mikrofon digabung menjadi satu trek audio. Nyalakan atau matikan dengan `O` dan `N` di overlay, atau di Preferensi.

**Batasan yang diketahui:** rekaman jendela merekam tempat jendela berada. Rekaman tidak mengikuti jendela ketika jendela dipindahkan.

Indikator bilah tugas menampilkan status perekaman. Tooltip-nya juga memberitahukan kapan mikrofon sedang direkam.

## Teks dan kode QR

- **Teks** memerlukan paket opsional `argvus-assistive-tools` dan setidaknya satu bahasa Tesseract. Tanpanya, overlay menampilkan: "Pasang argvus-assistive-tools dan satu bahasa Tesseract untuk mengekstrak teks".
- Tanpa `--stdout`, teks ditampilkan oleh `argvus ocr`. Dengan `--stdout`, teks dicetak.
- Tekan `L` dalam mode Teks, atau gunakan `--lang`, untuk memilih bahasa lain yang terpasang untuk satu tangkapan. Bahasa yang tersimpan tidak berubah.
- **SUPER + Ctrl + Print** menjalankan `argvus ocr`. Pemilihan area membuka ARGVUS Capture dalam mode Teks. Pintasan ini hanya dibuat ketika alat bantu aksesibilitas terpasang.
- **Kode QR:** `Q` membaca kode dalam gambar. Kode ditampilkan sebagai teks dalam sebuah jendela. Kode tidak pernah dibuka, karena sebuah kode dapat berisi alamat apa pun. Jika tidak ada kode yang ditemukan, notifikasi memberitahukannya.

## Sematan

Gambar tersemat adalah jendela biasa dengan kelasnya sendiri. Hyprland membuatnya mengambang dan menyematkannya, sehingga pintasan jendela yang biasa juga berfungsi padanya.

Di jendela tersemat:

| Tombol | Tindakan |
| --- | --- |
| Panah | Pindahkan gambar |
| `+` atau `-` | Perbesar atau perkecil |
| `C` | Salin gambar |
| `E` | Beri anotasi pada gambar |
| `Esc` atau `Q` | Tutup jendela tersemat |

## Riwayat

`argvus capture history` menampilkan gambar dan rekaman dari dua folder, dari yang terbaru. Riwayat dapat dibuka langsung dengan **SHIFT + Print**. Antarmukanya diatur di Pusat Kontrol → Penampilan → Gaya Aplikasi → Antarmuka aplikasi → **ARGVUS Capture**.

- **Grafis** membuka sebuah jendela.
- **Terminal** (bawaan) membuka jendela terminal.

Riwayat hanya menampilkan gambar dan rekaman yang berada langsung di dalam dua folder tangkapan. Subfolder dan folder lain tidak ditampilkan. Jika folder diubah di Preferensi, berkas lama tetap ada di disk, tetapi tidak lagi ditampilkan.

Tombolnya sama di kedua antarmuka:

| Tombol | Tindakan | Berlaku untuk |
| --- | --- | --- |
| `1` | Tampilkan semua | Semua |
| `2` | Tampilkan hanya gambar | Semua |
| `3` | Tampilkan hanya rekaman | Semua |
| `/` | Cari berdasarkan nama atau tanggal (hanya hari, `YYYY-MM-DD`) | Semua |
| `N` | Tangkapan baru; riwayat ditutup lebih dulu | Semua |
| `Enter` | Buka berkas di aplikasi bawaan | Gambar dan rekaman |
| `F` | Buka foldernya | Gambar dan rekaman |
| `C` | Salin gambar | Hanya gambar |
| `E` | Beri anotasi pada gambar | Hanya gambar |
| `P` | Sematkan gambar ke layar | Hanya gambar |
| `Delete` | Pindahkan berkas ke tempat sampah, setelah konfirmasi | Gambar dan rekaman |
| `Esc` | Hapus pencarian dulu; tekan sekali lagi untuk menutup riwayat | Semua |

- Pencarian mensyaratkan setiap kata cocok. Tombol panah membawa Anda kembali ke daftar, dan pencarian tetap dipertahankan.
- `Enter` membuka gambar di aplikasi bawaan untuk gambar, dan rekaman di aplikasi bawaan untuk video. Aplikasi ini diatur di Pusat Kontrol → Aplikasi Bawaan.
- Di terminal, riwayat tetap terbuka setelah `Enter` atau `F`. Aplikasi terbuka sebagai jendela mengambang di depannya. Antarmuka grafis berada di atas semua jendela, sehingga tertutup saat berkas dibuka.
- Filter, pencarian, dan petunjuk tombol dapat diklik dengan mouse. Di terminal, satu klik memilih baris, klik pada baris yang dipilih membukanya, dan roda mouse memindahkan pilihan. Di antarmuka grafis, klik dua kali membuka berkas.

`C`, `E`, dan `P` tidak melakukan apa pun untuk rekaman, dan riwayat menampilkan pesan. **Delete** meminta konfirmasi di kedua antarmuka. Di jendela, **Esc** membatalkan konfirmasi terlebih dahulu. Di terminal, tombol panah, `Page Up`, `Page Down`, `Home`, dan `End` menggerakkan daftar.

## Preferensi

Preferensi berada di **Pusat Kontrol → Perkakas & Diagnostik → Capture**, atau jalankan `argvus control-center capture`. Halaman ini memiliki dua grup: **Gambar** dan **Rekaman**. Setiap perubahan langsung disimpan. Preferensi disimpan dalam konfigurasi di `/extensions/capture`.

| Label di halaman | Kunci tersimpan | Bawaan | Pilihan (nilai tersimpan) |
| --- | --- | --- | --- |
| Setelah memilih area | `region_action` | Beri anotasi | Beri anotasi (`annotate`), Simpan dan salin (`save`), Salin (`copy`), Tunggu tombol tindakan (`ask`) |
| Sertakan penunjuk dalam gambar | `show_cursor` | Mati | Nyala (`true`), Mati (`false`) |
| Jeda | `delay` | Tanpa jeda | Tanpa jeda (`0`), 3, 5, atau 10 detik (`3`, `5`, `10`) |
| Folder gambar | `image_directory` | Folder Pictures → `Screenshots` | Jalur absolut atau `~/...` |
| Laju bingkai | `video_fps` | 60 | `30`, `60` |
| Format berkas | `video_format` | MKV | `mkv`, `mp4` |
| Rekam suara sistem | `system_audio` | Nyala | `true`, `false` |
| Rekam mikrofon | `microphone` | Saat tidak dibisukan | Saat tidak dibisukan (`auto`), Selalu (`on`), Tidak pernah (`off`) |
| Folder rekaman | `video_directory` | Folder Videos → `Screen recordings` | Jalur absolut atau `~/...` |

- **Saat tidak dibisukan** merekam mikrofon ketika ada input bawaan dan mikrofon tidak dibisukan. **Selalu** merekamnya ketika ada input bawaan. **Tidak pernah** tidak merekam mikrofon.
- Preferensi folder yang kosong atau relatif diabaikan, dan folder bawaan dipakai.
- Nilai yang tidak valid kembali ke bawaannya. Preferensi lain tetap berlaku.
- Preferensi folder hanya mengubah lokasi berkas baru. Berkas yang sudah ada tidak dipindahkan.

## Berkas dan folder

Jika tidak ada folder yang dipilih, berkas disimpan di folder pengguna XDG:

| Jenis | Folder (nama Inggris) | Nama berkas |
| --- | --- | --- |
| Gambar | `Pictures/Screenshots` | `Screenshot 2026-12-26_13-00-00.png` |
| Gambar beranotasi | Folder yang sama | `Screenshot 2026-12-26_13-00-00 - annotated.png` |
| Rekaman | `Videos/Screen recordings` | `Screen recording 2026-12-26_13-00-00.mkv` (atau `.mp4`) |

- Nama folder berasal dari terjemahan dan ditampilkan di sini dalam bahasa Inggris. Ketika sebuah folder belum ada, folder itu dibuat.
- Sebuah berkas tidak pernah diganti. Nama yang sudah dipakai diberi nomor, misalnya `Screenshot 2026-12-26_13-00-00 (2).png`.
- Berkas hanya muncul ketika sudah lengkap.
- Status perekaman disimpan dalam cache di `$XDG_CACHE_HOME/argvus/hypr` (atau `~/.cache/argvus/hypr`). Bilah tugas membacanya. Jangan ubah berkas-berkas ini.

## Kompatibilitas dengan hypr-screenshot

`argvus hypr-screenshot` masih berfungsi. Perintah ini memanggil `argvus capture`:

| Opsi lama | Sekarang |
| --- | --- |
| `--image-region` | `argvus capture image region` |
| `--image-window` | `argvus capture image window` |
| `--image-full` | `argvus capture image monitor` |
| `--video-full` | `argvus capture video toggle` |
| `--video-full-stop` | `argvus capture video stop` |
| `--video-full-status` | `argvus capture video status` |
| `status --taskbar --follow` | `argvus capture video status --taskbar --follow` |

Salinan `hypr-screenshot.sh` di konfigurasi pengguna Anda hanya menggantikan rute ini. Pintasan bawaan dan bilah tugas tidak memakai salinan itu. Keduanya memanggil `argvus capture` secara langsung.

## Paket

ARGVUS Capture memakai program-program ini:

- `grim` mengambil gambar.
- `satty` mengedit anotasi.
- `gpu-screen-recorder` merekam layar.
- `wl-clipboard` (`wl-copy`) mengisi clipboard.
- `xdg-user-dirs` menyediakan folder untuk gambar dan rekaman.
- `libnotify` (`notify-send`) menampilkan notifikasi.
- `libpulse` (`pactl`) memeriksa mikrofon.

Paket `argvus` bergantung pada `grim`, `satty`, `gpu-screen-recorder`, `xdg-user-dirs`, `libnotify`, dan `libpulse`. Paket `argvus-desktop` bergantung pada `wl-clipboard`. `argvus-assistive-tools` bersifat opsional dan hanya diperlukan untuk pembacaan teks.

## Pemecahan masalah

- **Overlay tidak terbuka, atau menampilkan galat tentang layer shell.** ARGVUS Capture memerlukan compositor dengan dukungan layer-shell. Hyprland menyediakannya.
- **Gambar tidak diambil.** Periksa bahwa `grim` terpasang dan Hyprland berjalan.
- **Beri anotasi tidak melakukan apa pun.** Periksa bahwa `satty` terpasang.
- **Pembacaan teks meminta untuk memasang argvus-assistive-tools.** Pasang paket opsional dan satu bahasa Tesseract. Lalu jalankan `argvus ocr languages` untuk menampilkan bahasa yang terpasang.
- **Rekaman tidak dimulai.** Perekam harus membuka berkasnya dalam 10 detik. Jika layar digambar oleh prosesor (rendering perangkat lunak, seperti `llvmpipe`), ARGVUS menampilkan bahwa rekaman memerlukan GPU. Ini umum terjadi pada mesin virtual tanpa akselerasi 3D: aktifkan akselerasi 3D di pengaturan mesin virtual tersebut. Periksa bahwa `gpu-screen-recorder` terpasang dan jalankan `argvus capture video status` untuk melihat statusnya.
- **Rekaman menyatakan bahwa rekaman tidak tersimpan.** Periksa ruang kosong folder. Menghentikan rekaman yang panjang dapat memakan waktu hingga dua menit.
- **Mikrofon tidak direkam.** Periksa **Rekam mikrofon** di Preferensi. Dengan **Saat tidak dibisukan**, input bawaan harus ada dan tidak dibisukan. Periksa tooltip bilah tugas.
- **Gambar tersemat tidak tertutup.** Klik jendela tersemat lalu tekan **Esc** atau **Q**.
- **Preferensi tidak berlaku.** Nilainya mungkin tidak valid. Nilai yang tidak valid kembali ke bawaannya. Atur ulang preferensi di Pusat Kontrol.

## Terkait

- [Pintasan keyboard](/docs/argvus-hyprland/keyboard-shortcuts/)
- [Bilah tugas](/docs/argvus-shell/taskbar/)
- [Baris perintah](/docs/reference/command-line/)
- [Pusat Kontrol](/docs/components/argvus-control-center/)
