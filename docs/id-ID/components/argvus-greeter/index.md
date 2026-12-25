---
title: Penyambut
description: Penyambut login yang memulai salam, dikirimkan dalam paket argvus.
---

`argvus-greeter` adalah penyambut login untuk salam. Ini adalah terminal yang mengutamakan keyboard
frontend yang menemukan sesi Wayland yang diinstal, menunjukkan akun dengan sesi mereka
avatar, dan menerapkan tema ARGVUS aktif untuk akun yang dipilih.

Ini adalah bagian dari paket `argvus`, paket tunggal desktop. Sumbernya hidup
di `crates/argvus-greeter` dari repositori `argvus`, sebagai anggota root Cargo
ruang kerja, dan dibangun bersama dengan `argvus` lainnya.

Penyambut tidak mengautentikasi pengguna itu sendiri. salam menangani otentikasi melalui
PAM. Peluncur membuka penyambut dengan `argvus tui-terminal`, sehingga penyambut tidak
memerlukan program terminal terpisah.

File konfigurasi penyambut diinstal di bawah `/etc/argvus`. Gunakan
`argvus greeter-setup --help` untuk melihat opsi pengaturan yang disediakan paket. `--enable` dan `--now` memasang ulang `/etc/greetd/config.toml`, tetapi mempertahankan bagian `[initial_session]` yang ada (login otomatis yang diatur di **System Administration > Users & Groups > Users**) dan mencetak `Kept automatic login from the previous greetd config`.
Untuk alur login, lihat [Sesi](/docs/user-guide/sessions/).

Sesi ditemukan di `/usr/share/wayland-sessions` dan `/usr/share/xsessions`. Sesi X11 hanya muncul jika `startx` (paket `xorg-xinit`) dan `Xorg` (paket `xorg-server`) keduanya terpasang; sesi tersebut dimulai melalui `startx`. Direktori dan entri sesi yang tidak dapat dibaca dilewati dan dicatat, sehingga satu berkas `.desktop` yang rusak tidak menyembunyikan yang lain. `XDG_CURRENT_DESKTOP` menerima semua `DesktopNames` sesi yang digabung dengan `:`, dan `XDG_SESSION_DESKTOP` menerima yang pertama.

Nilai `default` di bagian `[session]` pada `greeter.toml` memilih tepat satu sesi: pertama berdasarkan id (nama berkas `.desktop`), lalu nama, lalu `DesktopNames`. Misalnya, `default = "hyprland"` memilih Hyprland biasa, bukan ARGVUS. Jika `default` berupa `argvus` dan sesi ARGVUS tidak terpasang, sesi Hyprland lain dipilih.

`greeter.toml` yang tidak valid atau tidak dapat dibaca tidak menghalangi login: penyambut memakai nilai default dan menampilkan peringatan di baris status. Katalog terjemahan yang hilang kembali ke teks bahasa Inggris bawaan. Jika layar login tertutup tanpa diduga, layar itu dibuka kembali. Setelah lima kegagalan berturut-turut, kompositor penyambut dihentikan dan greetd memulai penyambut lagi; layar login yang berjalan minimal 60 detik memulai hitungan dari awal.

Soket handoff login mengotorisasi setiap klien dengan kredensial rekan kernel. Hanya root, pemilik helper dan akun yang diautentikasi dengan salam yang dapat mengirimkan perintah kontrol. Akun lokal lainnya ditolak meskipun soket mengizinkan koneksi antar pengguna. Kerangka DRM yang telah disiapkan dibagikan dengan deskriptor yang memperoleh master; pembantu menunggu deskriptor itu sebelum mengambil alih tampilan. Spinner ditampilkan di semua monitor aktif.

Ketika bidang otentikasi difokuskan, karakter yang dapat dicetak (termasuk `j` dan `k`) memasukkan respons. Tab dan Shift-Tab memindahkan fokus; Backspace menghapus karakter terakhir. Ini berlaku untuk perintah rahasia dan non-rahasia.

Tekan Esc untuk menghapus teks yang diketik. Jika tidak ada yang diketik, Esc membatalkan percobaan login yang sedang berjalan, termasuk saat PAM masih bekerja, dan memindahkan fokus ke daftar akun. Setelah sesi mulai, percobaan tidak bisa dibatalkan lagi. Memilih akun lain atau sesi lain saat percobaan masih terbuka akan membatalkan percobaan itu, sehingga kata sandi tidak pernah dikirim ke akun yang dipilih sebelumnya.

Ctrl+U menghapus bidang otentikasi; kombinasi Ctrl, Alt, dan Super lainnya tidak mengetikkan karakter apa pun. Pesan dari PAM, misalnya akun terkunci dan sisa menit untuk membuka kunci, tetap terlihat bersama hasil percobaan. Galat PAM umum (akun terkunci atau kedaluwarsa, kata sandi kedaluwarsa, terlalu banyak percobaan, dan login tidak diizinkan) diterjemahkan.

Saat mulai, layar login menerapkan keyboard sistem ke compositor-nya. Pengaturan keyboard diambil pertama dari nilai `XKB*` di `/etc/vconsole.conf`, lalu dari `/etc/X11/xorg.conf.d/00-keyboard.conf`, lalu dari `KEYMAP` di `/etc/vconsole.conf` yang dikonversi dengan `/usr/share/systemd/kbd-model-map`. Ini hanya terjadi selama `/etc/argvus/hyprland-argvus-greeter.lua` masih mengatur `kb_layout = "us"` tanpa varian. Tata letak lain, atau varian yang diatur di sana, tetap dipertahankan. Jika tidak ada yang dikonfigurasi di sistem, atau penerapan gagal, tata letak tetap seperti semula dan login berlanjut. Untuk mengubah keyboard login, jalankan misalnya `localectl set-x11-keymap br abnt2`; keyboard baru dipakai saat layar login berikutnya dimulai.

Kolom kata sandi menampilkan ikon papan ketik dan nama tata letak yang aktif di sudut kanan bawahnya, misalnya `Portuguese (Brazil)`. Saat Caps Lock aktif, peringatan "Caps Lock aktif" menggantikan nama tata letak di samping ikon. Petunjuk ini diperbarui dalam sekitar setengah detik. Jika compositor tidak melaporkan keyboard, tidak ada yang ditampilkan.

Daftar akun bergulir agar akun yang dipilih tetap terlihat saat Anda menavigasi atau mengubah ukuran terminal.