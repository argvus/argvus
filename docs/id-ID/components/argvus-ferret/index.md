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

Teks otomatis beralih baris dan kolom masukan menampilkan hingga enam baris. Saat perencanaan aktif, Plan mode muncul di samping peringatan. Shift+Tab mengganti mode.

`?` → `Ctrl+T` · `F3` · `PgUp` / `PgDn` · `@path/to/file` · `Alt+M` (`/models`)

Pemilih model terbuka di bagian bawah. Titik menandai model aktif. Kolom kedua menampilkan metadata GGUF atau detail Ollama yang tersedia.

Keluaran perintah tampil ringkas. Ctrl+T membukanya. Saran skill menggunakan AGENTS.md dan direktori skill proyek.

Percakapan menampilkan Markdown terformat dengan penyorotan sintaks untuk blok kode yang dikenali. `Ctrl+O` menyalin Markdown asli beserta pembatas blok dan nama bahasa.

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

Sesi baru dimulai dalam Build. Plan membaca berkas dan menyajikan rencana Markdown.

- Sesi (SQLite) — `$XDG_DATA_HOME/argvus/ferret/history.sqlite3` (`~/.local/share/argvus/ferret/history.sqlite3`).
- Model terkelola — `$XDG_DATA_HOME/argvus/ferret/models/`.
- Konfigurasi bersama ARGVUS — `~/.config/argvus/config/extensions.json` → `ferret.default_model`, `ferret.model_directory`, `ferret.inference`.

`$XDG_DATA_HOME/argvus/prompt` → `$XDG_DATA_HOME/argvus/ferret`.
