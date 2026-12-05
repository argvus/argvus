# ARGVUS Ferret

ARGVUS Ferret menyediakan obrolan lokal dengan model GGUF dan Ollama. Pasang paket opsional `argvus-ai` untuk menampilkannya di peluncur dan menu AI.

```bash
argvus ferret
argvus ferret --workspace /path/to/project
```

```text
/models
```

`Enter` kirim · `Shift+Enter` baris baru · `F2` Peringatan · `?` pintasan · `← / /resume` percakapan.

Setiap kali dibuka, Ferret memulai percakapan baru. Gunakan `/sessions` untuk melanjutkan percakapan. Enter mengonfirmasi perubahan direktori dan Esc membatalkannya.

- Direktori kerja — `/cd ../` · `!pwd`
- Hapus percakapan — `/sessions` → `Ctrl+D` → `Ctrl+D`
- Riwayat masukan — `↑` / `↓`
- Bersihkan / Keluar — `Ctrl+C` / `Ctrl+C Ctrl+C`
- `.agents/skills/example/SKILL.md` → `$example`

Ketik `/` untuk memfilter perintah dan tekan Tab untuk melengkapi. Perintah seperti `!pwd` berjalan di shell lokal. Keluarannya (hingga 32 KiB) disimpan dalam percakapan dan dikirim sebagai konteks bersama pesan berikutnya. Tekan Esc untuk menghentikannya.

Teks otomatis beralih baris dan kolom masukan menampilkan hingga enam baris. Mode saat ini (Chat, Plan, atau Build) muncul di samping peringatan. Shift+Tab berpindah antarmode, sedangkan `/chat`, `/plan`, dan `/build` langsung memilih satu mode.

`?` → `Ctrl+T` · `F3` · `PgUp` / `PgDn` · `@path/to/file` · `Alt+M` (`/models`)

Pemilih model terbuka di bagian bawah. Titik menandai model aktif. Kolom kedua menampilkan metadata GGUF atau detail Ollama yang tersedia.

Keluaran perintah tampil ringkas. Ctrl+T membukanya. Saran skill menggunakan AGENTS.md dan direktori skill proyek.

Percakapan menampilkan Markdown terformat dengan penyorotan sintaks untuk blok kode yang dikenali. Pembatas blok dan tanda judul tetap terlihat. `Ctrl+O` menyalin Markdown asli beserta pembatas blok dan nama bahasa.

Plan dapat membaca berkas proyek. F6 menjalankan rencana dalam Build untuk membuat dan menyunting berkas. Ctrl+T menampilkan hasil.

Hapus berkas / Timpa berkas yang berubah → `F6` Izinkan · `F7` Tolak.

`/sessions` · Detail sesi · ↑/↓ · Enter · Esc · n · Ctrl+D ×2.

`F2` — Peringatan. k Simpan · Esc Buang · Ctrl+O Salin.

`/permissions` — Izin

- **Tanyakan** — Konfirmasi akses jaringan dan akses eksternal.
- **Otomatis** — Izinkan permintaan jaringan yang telah ditentukan.
- **Akses penuh** — Jalankan alat Build tanpa konfirmasi.
- **Hanya baca** — Konfirmasi perubahan berkas.

Untuk penyuntingan berkas, hanya tindakan dan jalur berkas yang ditampilkan.

## Sesi dan pengaturan

Percakapan baru dimulai dalam Chat, yang hanya mengirim pesan Anda dan nilai yang Anda tetapkan, seperti `llama-cli` dan `ollama run`: tanpa alat dan tanpa instruksi dari Ferret. Plan membaca berkas dan menyajikan rencana Markdown, sedangkan Build dapat mengubah berkas. Setiap percakapan menyimpan modenya; percakapan lama dibuka dalam Chat. `/regen` mengulang jawaban terakhir dan `/clear` memulai percakapan baru.

- Sesi (SQLite) — `$XDG_DATA_HOME/argvus/ferret/history.sqlite3` (`~/.local/share/argvus/ferret/history.sqlite3`).
- Model terkelola — `$XDG_DATA_HOME/argvus/ferret/models/`.
- Konfigurasi bersama ARGVUS — `~/.config/argvus/config/extensions.json` → `ferret.default_model`, `ferret.model_directory`, `ferret.inference`, `ferret.models`.

`$XDG_DATA_HOME/argvus/prompt` → `$XDG_DATA_HOME/argvus/ferret`.

## Pengaturan inferensi

`Alt+S`, `/settings`, atau `/set` tanpa argumen membuka layar pengaturan. Nilai yang tidak Anda tetapkan memakai bawaan model dan runtime, seperti pada `llama-cli` dan `ollama run`. Ferret hanya menetapkan konteks, dengan bawaan 4096 token.

- `/set -c=2048 -t=4 -ngl=4 --temp=0.7` menetapkan nilai dengan flag llama.cpp atau nama panjang seperti `context=2048`. `/set reset --temp` dan `/set reset all` menghapusnya. Pada model Ollama, `-c`, `-t`, dan `-ngl` menetapkan `num_ctx`, `num_thread`, dan `num_gpu`.
- Layar menampilkan setiap nilai, flag, dan asalnya. `Tab` berpindah antara nilai global dan nilai model saat ini. `Ctrl+S` menyimpan dan `Ctrl+O` menyalin perintah `llama-server` yang setara atau opsi Ollama.
- Mengubah nilai peluncuran memulai ulang `llama-server` pada pesan berikutnya. `extra_args` meneruskan flag `llama-server` lain, kecuali flag yang membuka jaringan atau mengganti model.
- Setelah setiap jawaban, baris status menampilkan `[ Prompt: … t/s | Generation: … t/s ]` dan konteks yang terpakai.
- Bentuk posisional `/set Vulkan0 3 4 2048 0.7 512 0.95 40 1.1 -` masih berfungsi tetapi sudah usang. Pengaturan tersimpan dikonversi saat peluncuran berikutnya, dan nilai bawaan tidak lagi dikirim.
