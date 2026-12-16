---
title: Kemasan
description: Membangun dan memeriksa paket ARGVUS Arch.
---

Setiap komponen memiliki kemasan Arch di bawah repositorinya. Periksa `packaging/archlinux/`, fungsi paket dan daftar file yang diinstal sebelum mendokumentasikan payload. Default paket pada `/usr/share/argvus` dan konfigurasi administrator pada `/etc/argvus` tidak dapat dipertukarkan.

Untuk verifikasi runtime, bandingkan konten paket dengan `pacman -Ql <package>` dan periksa penggantian pengguna aktif secara terpisah.

Build lokal menyimpan objek Cargo di `build/cargo-target`, di luar pohon sumber paket, sehingga `make build` yang berulang hanya mengkompilasi ulang apa yang berubah. Sebelum membangun, `make build` membandingkan sidik jari masukan paket (isi berkas sumber, konfigurasi makepkg, toolchain Rust dan lingkungan `CARGO_*`/`RUST*`) dengan sidik jari yang dicatat di `build/artifacts/argvus-<version>.inputs` oleh build terakhir. Jika tidak ada yang berubah dan paket masih ada di `build/dist`, makepkg tidak dijalankan sama sekali: paket dipertahankan dan perintah langsung selesai. `make build FORCE=1`, `MAKEPKG_FLAGS` atau argumen makepkg tambahan selalu membangun ulang. `make clean` menghapus direktori `build/`, dan build berikutnya mulai dingin.

Jangan menyimpulkan payload runtime hanya dari nama repositori. Sebuah paket mungkin memiliki biner, layanan pengguna, default `/usr/share/argvus`, konfigurasi atau aset administrator `/etc/argvus`. Konfirmasikan payload sebenarnya dengan `PKGBUILD` dan `pacman -Ql` repositori setelah instalasi.
