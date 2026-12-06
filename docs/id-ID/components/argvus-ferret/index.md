# ARGVUS Ferret

Jika tersedia dalam `argvus-ai`, ARGVUS Ferret muncul pertama di menu agen AI.

ARGVUS Ferret adalah aplikasi obrolan di terminal untuk model bahasa lokal. Aplikasi ini menjalankan model GGUF dengan llama.cpp dan model yang terpasang di Ollama. Inferensi tetap berada di komputer Anda: Ferret berkomunikasi dengan runtime hanya melalui antarmuka loopback dan menolak model cloud Ollama.

```bash
argvus ferret
argvus ferret --workspace /path/to/project
argvus ferret --help
argvus ferret -p "Tinjau perubahan yang belum di-commit" --agent reviewer --permission read-only
```

`--workspace` membuka Ferret dengan direktori proyek yang dapat dibaca dan diubah oleh Plan dan Build. Jika Ferret dijalankan di luar terminal, misalnya dari peluncur, Ferret terbuka di jendela terminal.

## Paket

| Paket | Wajib | Menyediakan |
|---|---|---|
| `argvus` | Ya | Perintah `argvus ferret`. Bergantung pada `llama-cpp`, `ollama` 0.40 atau lebih baru, dan `bubblewrap`. |
| `argvus-ai` | Ya | Mengaktifkan Ferret dan menambahkannya ke peluncur serta menu AI. Tanpa paket ini, `argvus ferret` berhenti dan menunjukkan cara memasangnya. |
| `llama-cpp` | Ya | `llama-server`, yang menjalankan model GGUF, dan `llama-cli`. |
| `ggml` | Ya | Pustaka tensor llama.cpp beserta backend CPU-nya. Terpasang bersama `llama-cpp`. |
| `ollama` | Ya | Runtime Ollama dan perintah `ollama`. |
| `bubblewrap` | Ya | Sandbox untuk perintah yang dijalankan Build. |

```bash
sudo pacman -S --needed argvus-ai llama-cpp ollama
```

Tanpa backend GPU, kedua runtime berjalan di CPU. Menghapus `argvus-ai` tetap menyimpan percakapan dan model Anda.

## Akselerasi GPU

### llama.cpp dengan Vulkan

Vulkan bekerja dengan GPU AMD, Intel, dan NVIDIA. Pasang backend Vulkan llama.cpp, pemuat Vulkan, dan driver GPU Anda.

| Paket | Fungsi |
|---|---|
| `ggml-vulkan` | Backend Vulkan llama.cpp. Bergantung pada `ggml` dan `vulkan-icd-loader`. |
| `vulkan-icd-loader` | Pemuat Vulkan. Menemukan driver Vulkan yang terpasang. |
| `vulkan-radeon` | Driver Vulkan untuk GPU AMD. |
| `vulkan-intel` | Driver Vulkan untuk GPU Intel. |
| `nvidia-utils` | Driver Vulkan untuk GPU NVIDIA dengan driver proprietary. |
| `vulkan-nouveau` | Driver Vulkan untuk GPU NVIDIA dengan driver terbuka Nouveau. |
| `vulkan-tools` | Opsional. Menyediakan `vulkaninfo` untuk memeriksa driver. |

```bash
sudo pacman -S --needed ggml-vulkan vulkan-icd-loader vulkan-radeon   # AMD
sudo pacman -S --needed ggml-vulkan vulkan-icd-loader vulkan-intel    # Intel
sudo pacman -S --needed ggml-vulkan vulkan-icd-loader nvidia-utils    # NVIDIA
```

Periksa apakah GPU terlihat:

```bash
vulkaninfo --summary
llama-server --list-devices
```

```text
Available devices:
  Vulkan0: NVIDIA GeForce GTX 750 Ti (2294 MiB, 1030 MiB free)
```

Di Ferret, `/devices` menampilkan daftar yang sama, versi llama.cpp dan Ollama, serta memori sistem. Pilih perangkat dan jumlah lapisan model yang ditempatkan di sana:

```text
/set --device=Vulkan0 -ngl=all
```

Jika model tidak muat di memori video, gunakan lebih sedikit lapisan, misalnya `-ngl=20`. Lapisan lainnya berjalan di CPU. `--device=none` hanya memakai CPU. Jika perangkat tidak ditetapkan, llama.cpp memilih sendiri; bila `llama-server` lalu gagal dimulai, Ferret menyarankan `--device=none` atau perangkat tertentu.

`ggml` juga mencantumkan backend opsional lain: `ggml-cuda` (NVIDIA CUDA), `ggml-hip` (AMD ROCm), `ggml-blas` (BLAS di CPU), dan `ggml-openvino` (OpenVINO).

### Ollama

`ollama-vulkan` menambahkan akselerasi Vulkan ke Ollama. Paket ini bergantung pada `ollama` dan `vulkan-icd-loader` serta memakai driver yang sama seperti di atas. Arch Linux juga menyediakan `ollama-cuda` untuk NVIDIA CUDA dan `ollama-rocm` untuk AMD ROCm.

```bash
sudo pacman -S --needed ollama-vulkan
```

Ferret memakai layanan Ollama di `127.0.0.1:11434`. Jika layanan tidak berjalan, Ferret menjalankan `ollama serve` dengan model cloud dinonaktifkan dan satu model dimuat dalam satu waktu, lalu menghentikannya saat Ferret ditutup. Agar Ollama tetap berjalan, aktifkan layanannya dengan `sudo systemctl enable --now ollama`. Ollama menentukan berapa lapisan yang masuk ke GPU; `/set -ngl=N` menetapkan `num_gpu` untuk model Ollama.

### Contoh: GTX 750 Ti

Dengan GTX 750 Ti (2 GiB) dan Qwen2.5 3B Q4_K_M, gunakan `Vulkan0`, 3 lapisan GPU, 4 thread, konteks 2048, dan suhu 0,7:

```text
/set --device=Vulkan0 -ngl=3 -t=4 -c=2048 --temp=0.7
```

Nilai yang sama di llama.cpp adalah `llama-cli -m model.gguf --device Vulkan0 -ngl 3 -t 4 -c 2048 --temp 0.7`. Dengan nilai yang sama, kecepatan yang dilaporkan Ferret sama dengan `llama-cli`.

## Mendapatkan model

Unduh model GGUF dari Hugging Face dengan llama.cpp. Opsi `-hf` mengunduh repositori dan kuantisasi ke cache llama.cpp saat pertama dipakai:

```bash
llama-cli -hf bartowski/Qwen2.5-1.5B-Instruct-GGUF:Q4_K_M
```

Unduh model Ollama:

```bash
ollama pull qwen2.5-coder:1.5b
```

`/model` atau `Alt+M` membuka pemilih model. Isinya:

- berkas GGUF di direktori model, secara bawaan `$XDG_DATA_HOME/argvus/ferret/models/` (ubah dengan `/storage`);
- berkas GGUF di `~/.cache/huggingface/hub`, `~/.cache/llama.cpp`, dan `$HF_HUB_CACHE` atau `$HF_HOME/hub`;
- berkas GGUF yang ditambahkan dengan `/import`;
- model dari Ollama yang sedang berjalan.

Model GGUF terpisah muncul sekali, lewat bagian pertamanya, dan hanya jika semua bagian tersedia. Titik menandai model aktif. Kolom kedua menampilkan deskripsi GGUF atau detail Ollama. Ketik untuk memfilter; Enter memilih dan Esc menutup. Anda juga dapat mengetik jalur absolut GGUF atau nama model Ollama. Ferret hanya memakai model Ollama lokal: nama yang berakhiran `:cloud` atau `-cloud` ditolak.

## Mode

| Mode | Perilaku |
|---|---|
| Chat | Bawaan. Hanya mengirim pesan Anda dan nilai yang Anda tetapkan, seperti `llama-cli` dan `ollama run`: tanpa alat dan tanpa instruksi dari Ferret. |
| Plan | Mencantumkan, mencari, dan membaca berkas proyek lalu menjawab dengan rencana Markdown. Perintah `!` diblokir. |
| Build | Membuat dan mengubah berkas serta menjalankan perintah sesuai tingkat izin. |

Footer menampilkan mode saat ini. Shift+Tab berpindah antarmode, sedangkan `/chat`, `/plan`, dan `/build` langsung memilih satu mode. Setiap percakapan menyimpan modenya; percakapan lama dibuka dalam Chat. Setelah rencana muncul, F6 menjalankannya dalam Build dan F7 melanjutkan perencanaan. Dalam Plan dan Build, sebuah agen yang menjawab, seperti dijelaskan di Agen.

Pada giliran Plan atau Build pertama dengan sebuah model dalam sesi, Ferret memeriksa ukuran model: jumlah parameter dalam metadata GGUF (`general.parameter_count` atau `general.size_label`), ukuran parameter yang dilaporkan Ollama, atau ukuran dalam nama model seperti `3B`. Model dengan kurang dari 7 miliar parameter menampilkan peringatan, sekali per model per sesi, bahwa model itu mungkin gagal dengan alat berkas Plan dan Build dan bahwa mode Chat (Shift+Tab atau `/chat`) paling cocok untuknya. Plan dan Build tetap tersedia. Dalam mode headless, peringatan dikirim ke standar error seperti peringatan lainnya.

### Alat

Model bekerja pada proyek melalui alat-alat ini. Plan memiliki empat alat pertama dan `delegate`.

| Alat | Fungsinya |
|---|---|
| `read` | Membaca berkas teks sebagai baris bernomor, 400 baris sekali baca; model meminta baris berikutnya dengan `offset` dan `limit`. |
| `grep` | Mencari ekspresi reguler di proyek, sebuah direktori, atau sebuah berkas dan mengembalikan `jalur:baris: teks`, hingga 200 kecocokan. |
| `glob` | Menemukan berkas berdasarkan pola jalur, misalnya `src/**/*.rs`. |
| `list` | Menampilkan direktori sebagai pohon, hingga tiga tingkat. |
| `edit` | Mengganti teks persis dalam berkas. Model tidak perlu membaca berkas terlebih dahulu. Teks harus muncul satu kali, kecuali model meminta mengganti semua kemunculan. Berkas yang berubah sejak dibaca model ditolak. Berkas kosong diisi saat model memberikan `old_string` kosong. |
| `write` | Membuat berkas beserta direktori yang belum ada, atau mengganti seluruh berkas yang telah dibaca atau ditulis model. Berkas yang sudah ada tetapi kosong langsung ditulis. Berkas yang sudah ada namun belum dibaca model ditolak: jika ukurannya hingga 2 KiB, isinya dikembalikan ke model dan mengulangi pemanggilan akan menggantinya; berkas yang lebih panjang harus dibaca terlebih dahulu. |
| `delete` | Menghapus berkas. |
| `shell` | Menjalankan perintah, seperti dijelaskan di Izin. |
| `delegate` | Menyerahkan tugas kepada agen lain, seperti dijelaskan di Agen. |

Berkas yang dibuat atau diubah Ferret dengan `write` atau `edit` pada giliran sebelumnya dalam percakapan yang sama dianggap telah dibaca selama isinya di disk tidak berubah, sehingga model dapat mengubahnya tanpa membacanya lagi. `edit` pada berkas yang belum pernah dibaca model tidak membuat seluruh berkas dianggap telah dibaca.

`grep` dan `glob` melewati berkas yang diabaikan oleh `.gitignore` dan `.ignore` serta berkas biner. Tidak ada alat yang mengikuti tautan simbolik atau masuk ke `.git`; `list`, `grep`, dan `glob` juga melewati `target` dan `node_modules`. Model menerima paling banyak 16 KiB dari setiap hasil.

### Alat ARGVUS dan MCP

Jika `/usr/bin/argvus` terpasang, model juga memiliki alat berikut:

| Alat | Fungsinya | Plan |
|---|---|---|
| `argvus__theme_list` | Mencantumkan tema desktop yang terpasang (`argvus theme list`). | Ya |
| `argvus__theme_check` | Memeriksa direktori tema di proyek (`argvus theme check`). | Ya |
| `argvus__diagnostics` | Memeriksa berkas paket, layanan yang gagal, sesi, dan galat konfigurasi Hyprland (`argvus update verify`). | Ya |
| `argvus__theme_apply` | Menerapkan tema yang terpasang (`argvus theme apply`). | Tidak |

Alat dari server MCP bernama `mcp__SERVER__ALAT`. Server hanya dikonfigurasi di pengaturan ARGVUS Anda, di bawah `ferret.mcp` dalam `~/.config/argvus/config/extensions.json`; proyek tidak dapat menambahkannya:

```json
{
  "ferret": {
    "mcp": {
      "files": { "command": "mcp-server-filesystem", "args": ["/home/me/notes"], "env": {}, "enabled": true }
    }
  }
}
```

Ferret memulai server yang aktif pada giliran Plan atau Build pertama dan berkomunikasi dengannya melalui masukan dan keluaran standar. Nama server boleh berisi huruf, angka, dan `-`. Saat konfigurasi berubah, server dimulai ulang; server yang gagal dimulai dilaporkan dalam peringatan dan tidak digunakan. Alat yang ditandai server sebagai hanya baca berjalan tanpa konfirmasi, juga di Plan. Alat MCP lainnya dan `argvus__theme_apply` bekerja di luar sandbox: hanya tersedia di Build dan meminta konfirmasi kecuali izinnya Akses penuh.

Di bidang `tools` milik agen proyek, nama yang diakhiri `__`, seperti `mcp__files__` atau `argvus__`, mengizinkan semua alat yang diawali dengannya.

### Hook proyek

Di proyek dengan `AGENTS.md`, `.agents/hooks.json` mencantumkan perintah yang berjalan di sekitar panggilan alat:

```json
{
  "post_edit": ["cargo fmt -- {path}"],
  "pre_shell": ["./scripts/check-command {command}"]
}
```

- Perintah `post_edit` berjalan setelah `edit`, `write`, atau `delete` mengubah berkas proyek; `{path}` adalah berkasnya. Model membaca apakah setiap hook lulus, serta keluaran hook yang gagal.
- Perintah `pre_shell` berjalan sebelum setiap panggilan `shell`; `{command}` adalah perintahnya. Hook yang gagal memblokir panggilan, dan model membaca keluarannya.

Nilai diberi tanda kutip untuk shell. Hook berjalan seperti panggilan `shell`: di sandbox, dengan izin dan persetujuan yang sama; persetujuannya menampilkan `hook`. Berkas yang tidak valid diabaikan dengan peringatan.

## Agen

Agen adalah sekumpulan instruksi dengan alat dan batasnya sendiri. Secara default, `planner` menjawab dalam Plan dan `coder` dalam Build, dan F6 selalu menjalankan rencana dengan `coder`. Chat tidak memakai agen.

| Agen | Mode | Alat | Tujuan |
|---|---|---|---|
| `planner` | Plan | semua | Menulis rencana implementasi bertahap, dengan berkas yang diubah setiap langkah. |
| `coder` | Build | semua | Menerapkan perubahan dan memeriksanya dengan pengujian proyek. |
| `explorer` | Plan | `read`, `grep`, `glob`, `list` | Menjawab di mana dan bagaimana sesuatu dilakukan dalam kode, dengan menyebut `jalur:baris`. |
| `reviewer` | Build, Hanya baca | `read`, `grep`, `glob`, `list`, `shell` | Meninjau perubahan Git yang belum di-commit untuk mencari bug, risiko keamanan, dan pelanggaran `AGENTS.md`. |
| `packager` | Build | semua | Memelihara pengemasan Arch Linux: `PKGBUILD`, `.SRCINFO`, `makepkg`, dan `namcap`. |
| `committer` | Build, Hanya baca | `read`, `grep`, `glob`, `list`, `shell` | Menulis pesan Conventional Commit untuk perubahan yang sudah di-stage, tanpa melakukan commit. |

Hanya `planner` yang menjawab dengan rencana untuk F6 dan F7. `reviewer` dan `committer` meminta konfirmasi sebelum setiap perintah Git yang tidak ada di `shell_allow`, misalnya `git diff` dan `git status`.

- `/agent NAMA` membuat agen menjawab giliran Plan dan Build berikutnya dan memilih modenya. Percakapan menyimpan agen itu dan footer menampilkannya di samping mode. `/agent` tanpa nama kembali ke `planner` dan `coder`.
- `/agents` menampilkan daftar agen beserta asal dan deskripsinya, menandai agen saat ini, dan menunjukkan berkas proyek yang tidak dapat dipakai.
- `#NAMA tugas` mengirim satu pesan ke agen. Model hanya menerima tugasnya, dan giliran memakai mode agen atau mode percakapan (Plan dalam Chat). `#` di awal prompt menyarankan agen. Jika NAMA bukan agen, pesan dikirim apa adanya.

### Agen proyek

Dalam proyek yang memiliki `AGENTS.md`, berkas `.agents/agents/NAMA.md` menambahkan agen atau menggantikan agen bawaan dengan nama yang sama. Ferret hanya membacanya di dalam proyek, tanpa mengikuti tautan simbolik, hingga 32 KiB.

```markdown
---
name: docs
description: Updates the documentation of a change
tools: [read, grep, glob, list, edit, write]
mode: build
permission: ask
model: qwen2.5-coder:7b
max_steps: 24
temperature: 0.3
---
You update the Markdown pages under docs/.
```

| Kolom | Nilai |
|---|---|
| `name` | Wajib. Nama berkas tanpa `.md`: huruf Latin, angka, `-`, dan `_`, hingga 64 karakter. |
| `description` | Wajib. Satu baris; model membacanya untuk memilih agen yang diserahi tugas. |
| `tools` | Nama alat, termasuk `delegate`, sebagai `[a, b]`, baris yang diawali `- `, atau dipisahkan koma. Tanpa kolom ini, semua alat mode tersebut. |
| `mode` | `plan` atau `build`. |
| `permission` | `ask`, `auto`, `full`, atau `read_only`. |
| `model` | Nama model Ollama atau jalur absolut berkas GGUF. Tanpa kolom ini, model percakapan. |
| `max_steps` | 1 sampai 1024. |
| `temperature` | 0 sampai 5. |

Teks setelah frontmatter adalah instruksi agen dan tidak boleh kosong. Kolom lain diabaikan. Agen tidak pernah mendapat lebih dari yang diizinkan sesi: agen `plan` tidak pernah mengubah berkas, giliran Plan tetap hanya baca, dan `permission` hanya dapat membuat tingkat `/permissions` lebih ketat. Jika agen memakai model lain, Ferret menampilkan peringatan dan memuat model itu untuk gilirannya.

### Delegasi

Dengan `delegate`, agen menyerahkan tugas yang berdiri sendiri kepada agen lain. Agen yang diserahi tugas mulai tanpa percakapan: ia hanya menerima instruksinya sendiri dan tugas itu. Ia berjalan dalam batas giliran pemanggil dan berkasnya sendiri, dan tidak dapat mendelegasikan lagi. Langkah-langkahnya tampil di bawah panggilan, tiga terakhir kecuali Ctrl+T membukanya, dan permintaan persetujuannya diawali namanya. Pemanggil menerima jawaban akhirnya, hingga 2 KiB, dan berkas yang diubah dengan `edit`, `write`, dan `delete`; berkas yang diubah oleh perintah tidak dicantumkan.

## Keyboard

| Tombol | Tindakan |
|---|---|
| Enter | Kirim |
| Shift+Enter, Alt+Enter, Ctrl+J | Baris baru |
| ↑ / ↓ | Prompt yang Anda kirim, dari semua percakapan; ↓ setelah yang terbaru memulihkan draf |
| Home / Ctrl+A, End / Ctrl+E | Awal atau akhir baris |
| Shift+Tab | Chat / Plan / Build |
| Alt+M | Pemilih model |
| Alt+S | Pengaturan inferensi |
| ← | Pusat utas: filter status dengan Tab, kelompokkan per proyek dengan g. Membuka, membuat, atau menghapus menunggu jawaban yang sedang berjalan selesai |
| F2 | Peringatan: k simpan · Esc buang · Ctrl+O salin |
| F3 | Cari teks |
| Ctrl+T | Buka keluaran perintah, alat, dan penalaran |
| PgUp / PgDn | Gulir percakapan |
| Ctrl+O | Salin jawaban terakhir sebagai Markdown |
| y / n / a / s | Saat persetujuan alat: izinkan, tolak dengan alasan opsional, selalu izinkan alat ini, hentikan giliran |
| F6 / F7 | Izinkan atau tolak rencana atau operasi berkas |
| Esc | Hentikan jawaban atau perintah |
| Ctrl+C / Ctrl+C Ctrl+C | Kosongkan masukan / keluar |
| Ctrl+D × 2 | Hapus percakapan |
| ? | Pintasan keyboard |

Teks otomatis beralih baris dan kolom masukan bertambah hingga enam baris. Ketik `/` untuk memfilter perintah dan tekan Tab untuk melengkapi. Percakapan menampilkan Markdown terformat dengan penyorotan sintaks; pembatas blok dan tanda judul tetap terlihat. Ctrl+O menyalin Markdown asli beserta pembatas blok dan nama bahasa.

## Perintah

| Perintah | Tindakan |
|---|---|
| `/chat`, `/plan`, `/build` | Memilih mode. |
| `/agent [NAMA]`, `/agents` | Memilih atau menampilkan daftar agen, seperti dijelaskan di Agen. |
| `/new`, `/clear` | Memulai percakapan baru dalam Chat. |
| `/sessions`, `/resume` | Membuka pusat utas: Tab/Shift+Tab filter · g kelompok · ↑/↓ · Enter · Esc · n baru · Ctrl+D ×2 hapus. |
| `/rename JUDUL` | Mengganti nama percakapan. |
| `/delete confirm` | Menghapus percakapan. |
| `/export BERKAS` | Menyimpan percakapan sebagai Markdown di direktori kerja. Berkas tidak boleh sudah ada. |
| `/retry`, `/regen` | Membuat ulang jawaban terakhir. |
| `/edit TEKS` | Mengganti pesan terakhir Anda lalu membuat ulang jawaban. |
| `/system TEKS` | Menetapkan pesan sistem percakapan. |
| `/compact` | Meringkas giliran lama dengan model saat ini, seperti dijelaskan di Kecepatan dan konteks. |
| `/undo` | Memulihkan berkas yang diubah giliran Build terakhir dan menghapus giliran itu, seperti dijelaskan di Checkpoints. |
| `/bench` | Mengukur kecepatan model saat ini, seperti dijelaskan di Benchmark. |
| `/model`, `/gguf` | Membuka pemilih model dan panel tingkat penalaran; `/gguf` hanya menampilkan berkas GGUF. |
| `/default MODEL` | Menyimpan model bawaan. |
| `/import JALUR` | Menambahkan berkas GGUF ke pemilih melalui jalur absolut. |
| `/forget JALUR` | Menghapus GGUF yang diimpor dari pemilih. Berkasnya tetap ada. |
| `/inspect JALUR` | Menampilkan metadata berkas GGUF. |
| `/storage DIREKTORI` | Mengganti direktori model (jalur absolut). |
| `/devices` | Menampilkan versi runtime, perangkat llama.cpp, dan memori. |
| `/set`, `/settings` | Pengaturan inferensi, dijelaskan di bawah. |
| `/permissions` | Memilih tingkat izin Build. |
| `/cd [DIREKTORI]` | Menampilkan atau mengganti direktori kerja. |
| `/workspace DIREKTORI` | Membuka direktori proyek di percakapan baru. |
| `/read JALUR` | Menampilkan berkas proyek, hingga 32 KiB. |

Masukan lain:

- `!perintah` menjalankan perintah shell di direktori kerja, misalnya `!pwd`. Keluarannya, hingga 32 KiB, tampil ringkas di bawah perintah, disimpan dalam percakapan, dan dikirim bersama pesan berikutnya. Esc menghentikannya. Tidak tersedia dalam Plan.
- `@path/to/file` melampirkan berkas proyek ke pesan.
- `#explorer tugas` mengirim pesan ke agen.
- `$example` memakai skill `.agents/skills/example/SKILL.md`. Saran berasal dari `AGENTS.md` dan direktori skill proyek.

Setiap kali dijalankan, Ferret membuka percakapan baru. Saat melanjutkan percakapan dari direktori lain, Enter berpindah ke direktorinya dan Esc membatalkan.

### Checkpoints

Sebelum setiap giliran Build, Ferret merekam berkas proyek, lalu merekamnya lagi setelah giliran. `/undo` memulihkan berkas yang diubah oleh giliran terbaru yang masih memiliki checkpoint dan menghapus giliran itu serta pesan sesudahnya dari percakapan. Mengulang `/undo` mundur satu giliran lagi. Berkas yang berubah setelah giliran, misalnya di editor Anda, dipertahankan dan dicantumkan. Ferret menyimpan 20 checkpoint terakhir dari setiap percakapan.

Di repositori Git, checkpoint adalah commit di bawah `refs/ferret/` yang dibuat dengan indeks terpisah: indeks, branch, dan stash Anda tidak berubah. Di direktori lain, Ferret menyalin hingga 2000 berkas dan 64 MiB ke `$XDG_STATE_HOME/argvus/ferret/checkpoints/`, melewati `.git`, `target`, dan `node_modules`. Berkas yang diubah perintah di luar proyek tidak dipulihkan.

### Benchmark

`/bench` mengirim prompt yang sama ke model saat ini, menghasilkan 128 token dengan suhu 0 dan seed 1, lalu menampilkan kecepatan prompt dan generasi. Setiap jalankan disimpan bersama pengaturan peluncuran model, dan hasilnya menampilkan lima jalankan terakhir dari model yang sama beserta perubahan kecepatannya, sehingga Anda dapat membandingkan nilai `/set`.

## Mode headless

`-p TUGAS` menjalankan satu giliran tanpa antarmuka, untuk skrip dan Makefile:

```bash
argvus ferret -p "Tinjau perubahan yang belum di-commit" --agent reviewer --permission read-only
git diff | argvus ferret -p - --mode plan
```

| Opsi | Nilai |
|---|---|
| `-p`, `--prompt` | Tugasnya. `-` membacanya dari masukan standar. |
| `--agent` | Nama agen. |
| `--mode` | `chat`, `plan`, atau `build`. Bawaan: `build`. |
| `--permission` | `ask`, `auto`, `full`, atau `read-only`. Bawaan: `ask`. |
| `--model` | Model Ollama atau jalur GGUF absolut. Bawaan: model bawaan yang tersimpan. |
| `--workspace` | Direktori proyek. Bawaan: direktori saat ini. |

Jawaban dikirim ke keluaran standar; panggilan alat, langkah agen yang didelegasikan, dan peringatan dikirim ke galat standar. Tidak ada yang dapat menyetujui panggilan, jadi panggilan yang akan meminta konfirmasi ditolak dan model diberi tahu alasannya; pilih dengan `--permission` apa yang dibutuhkan tugas. Percakapan tidak disimpan. Kode keluar adalah 0 jika giliran selesai dengan jawaban, 1 jika berhenti atau gagal, dan 2 untuk opsi tidak valid atau model tidak ada.

## Pengaturan inferensi

Nilai yang tidak Anda tetapkan memakai bawaan model dan runtime, seperti pada `llama-cli` dan `ollama run`, dan tidak dikirim. Ferret hanya menetapkan konteks: 4096 token di Chat dan 8192 di Plan dan Build, kecuali Anda memilih nilai lain.

### Perintah /set

```text
/set --temp=0.7 -c=4096            tetapkan nilai dengan flag llama.cpp
/set temperature=0.7 context=4096  atau dengan nama pengaturan
/set reset --temp                  hapus satu nilai
/set reset all                     hapus semua nilai global
/set                               buka layar pengaturan
```

Setiap nilai memerlukan `=`, dan satu baris dapat menetapkan beberapa nilai. `/set` mengubah nilai global lalu menampilkan perintah yang setara. Pada model Ollama, `-c`, `-t`, `-ngl`, dan `-b` menetapkan `num_ctx`, `num_thread`, `num_gpu`, dan `num_batch`. `extra_args` mengambil sisa baris, misalnya `/set extra_args=--no-warmup --mlock`.

Bentuk posisional `/set Vulkan0 3 4 2048 0.7 512 0.95 40 1.1 -` masih berfungsi tetapi sudah usang.

### Layar pengaturan

`Alt+S`, `/settings`, atau `/set` tanpa argumen membuka layar pengaturan. Setiap baris menampilkan nilai, flag, dan asalnya: bawaan model, bawaan Ferret, global, atau model ini. Baris yang tidak dipakai runtime saat ini tampak redup. Bagian bawah layar menampilkan perintah yang setara.

| Tombol | Tindakan |
|---|---|
| ↑ / ↓, PgUp / PgDn, Home / End | Berpindah |
| Enter | Sunting nilai; Enter menerapkan, Esc membatalkan, dan nilai kosong menghapusnya |
| ← / → | Pilih di antara nilai yang diizinkan atau perangkat yang terdeteksi |
| Del, Backspace | Hapus nilai |
| Tab | Beralih antara nilai global dan nilai model saat ini |
| Ctrl+S | Simpan |
| Ctrl+O | Salin perintah `llama-server` yang setara atau opsi Ollama |
| Esc | Tutup; jika ada perubahan yang belum disimpan, Enter membuangnya dan tombol lain melanjutkan penyuntingan |

Nilai model menggantikan nilai global hanya untuk model tersebut. Model GGUF dikenali dari jalurnya dan model Ollama dari namanya.

### Pengaturan peluncuran (llama.cpp)

Ini adalah opsi `llama-server`. Perubahan memulai ulang `llama-server` pada pesan berikutnya.

| Pengaturan | Flag | Nilai | Arti |
|---|---|---|---|
| `device` | `--device`, `-dev` | `none` atau nama yang dipisahkan koma, misalnya `Vulkan0` | Perangkat untuk inferensi. `none` hanya memakai CPU. |
| `gpu_layers` | `-ngl`, `--gpu-layers`, `--n-gpu-layers` | angka, `auto`, `all` | Lapisan model yang ditempatkan di GPU. |
| `threads` | `-t`, `--threads` | 1 atau lebih | Thread CPU untuk menghasilkan jawaban. |
| `threads_batch` | `-tb`, `--threads-batch` | 1 atau lebih | Thread CPU untuk membaca prompt. |
| `context` | `-c`, `--ctx-size` | 256 hingga 4194304 | Ukuran konteks dalam token. Bawaan: 4096 di Chat, 8192 di Plan dan Build. |
| `batch` | `-b`, `--batch-size` | 1 atau lebih | Ukuran batch logis saat membaca prompt. |
| `ubatch` | `-ub`, `--ubatch-size` | 1 atau lebih | Ukuran batch fisik. |
| `flash_attn` | `-fa`, `--flash-attn` | `on`, `off`, `auto` | Flash attention. |
| `cache_type_k` | `-ctk`, `--cache-type-k` | `f32`, `f16`, `bf16`, `f8_e4m3`, `q8_0`, `q4_0`, `q4_1`, `iq4_nl`, `q5_0`, `q5_1` | Tipe data cache K. Tipe terkuantisasi memakai lebih sedikit memori. |
| `cache_type_v` | `-ctv`, `--cache-type-v` | sama seperti `cache_type_k` | Tipe data cache V. |
| `load_mode` | `-lm`, `--load-mode` | `auto`, `none`, `mmap`, `mlock`, `mmap+mlock`, `dio` | Cara berkas model dimuat ke memori. |
| `extra_args` | — | argumen `llama-server` | Opsi `llama-server` lainnya. |

### Pengaturan sampling (llama.cpp dan Ollama)

Nilai ini dikirim bersama setiap permintaan dan berlaku mulai pesan berikutnya tanpa memulai ulang.

| Pengaturan | Flag | Nilai | Arti |
|---|---|---|---|
| `temperature` | `--temp`, `--temperature` | 0 hingga 5 | Keacakan jawaban. Nilai rendah lebih mudah ditebak. |
| `top_k` | `--top-k` | 0 hingga 100000 | Hanya memilih di antara k token paling mungkin. 0 menonaktifkannya. |
| `top_p` | `--top-p` | 0 hingga 1 | Memilih di antara token paling mungkin hingga total probabilitas ini. |
| `min_p` | `--min-p` | 0 hingga 1 | Membuang token yang kurang mungkin dari pecahan ini terhadap token paling mungkin. |
| `typical_p` | `--typical`, `--typical-p` | 0 hingga 1 | Sampling tipikal lokal. 1 menonaktifkannya. |
| `repeat_penalty` | `--repeat-penalty` | 0 hingga 5 | Penalti untuk token yang berulang. 1 menonaktifkannya. |
| `repeat_last_n` | `--repeat-last-n` | -1 atau lebih | Token terakhir yang diperiksa untuk pengulangan. -1 memakai seluruh konteks. |
| `presence_penalty` | `--presence-penalty` | -2 hingga 2 | Penalti untuk token yang sudah muncul. |
| `frequency_penalty` | `--frequency-penalty` | -2 hingga 2 | Penalti yang bertambah sesuai seberapa sering token muncul. |
| `seed` | `-s`, `--seed` | 0 hingga 4294967295 | Seed acak. Seed dan nilai yang sama mengulang jawaban. |
| `max_tokens` | `-n`, `--n-predict`, `--predict` | 1 atau lebih, lebih kecil dari konteks | Panjang maksimum jawaban. Dikirim ke Ollama sebagai `num_predict`. |

### Pengaturan Ollama

| Pengaturan | Flag | Nilai | Arti |
|---|---|---|---|
| `num_ctx` | `-c` pada model Ollama | 256 hingga 4194304 | Ukuran konteks. Bawaan: 4096 di Chat, 8192 di Plan dan Build. |
| `num_gpu` | `-ngl` pada model Ollama | -1 atau lebih | Lapisan yang ditempatkan di GPU. |
| `num_thread` | `-t` pada model Ollama | 1 atau lebih | Thread CPU. |
| `num_batch` | `-b` pada model Ollama | 1 atau lebih | Ukuran batch saat membaca prompt. |
| `keep_alive` | — | durasi seperti `5m`, `1h`, `0`, atau `-1` | Berapa lama Ollama menjaga model tetap dimuat. `-1` menjaganya terus dimuat. |

### Pengaturan agen (Plan dan Build)

| Pengaturan | Flag | Nilai | Arti |
|---|---|---|---|
| `max_steps` | — | 1 sampai 1024 | Jumlah langkah model yang boleh diambil satu giliran Plan atau Build. Bawaan: 16. |

Giliran juga berhenti ketika model meminta panggilan alat yang sama, dengan argumen yang sama, untuk ketiga kalinya.

### Pengaturan shell (Build)

Nilai ini global: model tidak dapat menimpanya.

| Pengaturan | Flag | Nilai | Arti |
|---|---|---|---|
| `shell_allow` | — | perintah dipisahkan koma, misalnya `cargo check, cargo test, git status, git diff` | Perintah yang berjalan di sandbox tanpa konfirmasi: di Otomatis bahkan dengan jaringan, di Hanya baca meskipun perintah biasanya meminta konfirmasi. Perintah cocok jika kata-kata pertamanya sama dengan sebuah entri dan tidak mengandung `;`, `&`, `\|`, `>`, `<`, backtick, atau `$(`. Kosong secara bawaan. |
| `ro_binds` | — | direktori dipisahkan koma, misalnya `~/.cargo/bin, ~/.rustup` | Direktori yang dipasang hanya baca di sandbox pada jalur yang sama. `~/` adalah direktori home Anda. Direktori `bin` di antaranya didahulukan dalam `PATH`. |

Di `/set`, daftar mengambil kata-kata berikutnya sampai pengaturan berikutnya, misalnya `/set shell_allow=cargo check, cargo test`.

### Argumen yang dikelola Ferret

Ferret selalu menjalankan `llama-server` dengan model, `--host 127.0.0.1`, port kosong, kunci API acak, `--offline`, `--no-webui`, `--jinja`, `--parallel 1`, dan `--no-context-shift`. `extra_args` menolak opsi yang membuka server ke jaringan, mengaktifkan antarmuka web, alat, atau agennya, atau memuat model lain, misalnya `--host`, `--port`, `--api-key`, `-m`, dan `-hf`. Opsi yang punya pengaturan sendiri, seperti `-c`, ditolak dengan menyebut nama pengaturan tersebut.

### Penalaran

| Pengaturan | Flag | Nilai | Arti |
|---|---|---|---|
| `effort` | — | `off`, `on`, `low`, `medium`, `high` | Tingkat penalaran untuk Ollama dan llama.cpp. Atur di grup Penalaran pada pengaturan atau dengan `/set effort=high`; `reasoning` dan `think` diterima sebagai alias. |

Beberapa model, seperti `qwen3`, bernalar sebelum menjawab dan mengirim penalaran itu lebih dulu. Ferret menampilkannya secara langsung dalam blok redup "Berpikir…" dengan enam baris terakhir. Saat jawaban dimulai, blok itu melipat menjadi satu baris, "Penalaran · N baris · Ctrl+T", dan Ctrl+T membukanya. Ferret tidak menyimpan penalaran dan tidak mengirimnya kembali ke model. Plan dan Build menampilkannya untuk setiap langkah; penalaran agen yang didelegasikan tetap tersembunyi. Untuk jawaban lebih cepat dari model Ollama, matikan dengan `/set effort=off` atau di pengaturan (Alt+S). Dalam mode headless, Ferret menulis pemberitahuan "Berpikir…" ke galat standar saat model mulai bernalar; penalarannya sendiri tidak dicetak.

Memilih model yang menerima tingkat penalaran membuka panel «Pilih tingkat penalaran untuk <model>». Enter menyimpan tingkat itu sebagai bawaan model untuk semua percakapan dan menghapus pilihan yang hanya berlaku untuk percakapan saat ini. `s` hanya memakai tingkat itu di percakapan saat ini; tingkat disimpan bersama percakapan dan tetap dipakai saat dilanjutkan. Esc kembali ke daftar model. «(bawaan)» menandai bawaan model dan «(saat ini)» tingkat yang dipakai. Model tanpa kontrol penalaran langsung dipilih. Tingkat bergantung pada model: gpt-oss menerima Rendah, Sedang (bawaan), dan Tinggi; model penalaran seperti qwen3 menerima Mati dan Nyala (bawaan Nyala); model lain tidak menerima pengaturan apa pun. Tingkat yang tidak diterima disesuaikan: Nyala menjadi bawaan model, Mati pada gpt-oss menjadi Rendah (gpt-oss tidak bisa mematikan penalaran), dan tingkat apa pun pada model Mati/Nyala menjadi Nyala. Tingkat yang berlaku: pilihan percakapan, lalu pengaturan model, lalu pengaturan global.

### Kecepatan dan konteks

Setelah setiap jawaban, baris status menampilkan `[ Prompt: … t/s | Generation: … t/s ]`, seperti `llama-cli`, dan konteks yang terpakai. Jika percakapan tidak lagi muat dalam konteks, Ferret mengeluarkan giliran tertua dari permintaan dan menampilkan peringatan. Giliran itu tetap ada di percakapan yang tersimpan. Ferret menyisihkan `max_tokens`, atau seperempat konteks, untuk jawaban.

Di Plan dan Build, Ferret lebih dulu mengganti hasil alat yang paling lama dengan catatan singkat yang memberi tahu model cara membacanya lagi, dan mempertahankan hasil terbaru secara utuh; baru setelah itu Ferret mengeluarkan giliran. Jika Anda tidak menetapkan konteks, Plan dan Build memakai 8192 token. Nilai di bawah 8192 yang Anda tetapkan menampilkan peringatan di Plan dan Build: Alt+S membuka pengaturan untuk menaikkannya.

`/compact` meminta model saat ini meringkas semua giliran kecuali dua giliran terakhir. Permintaan berikutnya mengirim ringkasan sebagai pengganti giliran tersebut, dan `/compact` berikutnya memperluasnya. Percakapan yang tersimpan tetap berisi semua pesan; mengedit atau membuat ulang pesan yang sudah diringkas menghapus ringkasan.

## Izin

`/permissions` memilih apa yang boleh dilakukan Build:

- **Tanyakan**: konfirmasi akses jaringan dan akses di luar proyek. Perintah berjalan di sandbox Bubblewrap tanpa jaringan.
- **Otomatis**: seperti Tanyakan, dan juga menjalankan perintah `shell_allow` dengan jaringan tanpa konfirmasi.
- **Akses penuh**: menjalankan alat Build tanpa konfirmasi, langsung dengan akun Anda, kecuali untuk berkas di luar direktori kerja.
- **Hanya baca**: konfirmasi perubahan berkas dan perintah. Perintah melihat proyek sebagai hanya baca; perintah `shell_allow` berjalan tanpa konfirmasi.

Menghapus berkas, menimpa berkas yang berubah, dan setiap berkas di luar direktori kerja selalu meminta konfirmasi. Saat persetujuan, y atau F6 mengizinkan; n menolak dan memungkinkan Anda mengetik alasan yang dibaca model (Enter mengirimnya, F7 menolak tanpa alasan); a mengizinkan alat yang sama dengan alasan yang sama sampai Anda memulai atau membuka percakapan lain atau mengganti direktori kerja; s menghentikan giliran. Di sandbox, direktori home kosong kecuali direktori `ro_binds`, Cargo memakai `CARGO_HOME` sementara, serta `/etc/ssl` dan `/etc/ld.so.cache` tersedia. Persetujuan suntingan atau penggantian berkas menampilkan perubahan sebagai diff, hingga 40 baris. Di percakapan, perubahan berkas hanya menampilkan tindakan dan jalur berkas; Ctrl+T menampilkan hasil alat. Mengganti direktori kerja mengembalikan izin ke Tanyakan.

## Berkas dan konfigurasi

- Percakapan, riwayat prompt (1000 terbaru), dan hasil `/bench` (SQLite): `$XDG_DATA_HOME/argvus/ferret/history.sqlite3` (`~/.local/share/argvus/ferret/history.sqlite3`).
- Checkpoint di luar Git: `$XDG_STATE_HOME/argvus/ferret/checkpoints/` (`~/.local/state/argvus/ferret/checkpoints/`).
- Hook proyek: `.agents/hooks.json` di proyek dengan `AGENTS.md`.
- Model terkelola: `$XDG_DATA_HOME/argvus/ferret/models/`.
- Konfigurasi ARGVUS: `~/.config/argvus/config/extensions.json`, di bawah `ferret`:
  - `default_model`: model yang dipilih saat mulai;
  - `model_directory`: direktori model;
  - `inference`: pengaturan inferensi global;
  - `models`: nilai untuk tiap model;
  - `shell`: `allow` dan `ro_binds`, pengaturan shell;
  - `mcp`: server MCP, masing-masing dengan `command`, `args`, `env`, dan `enabled`.

Pengaturan yang disimpan versi lama dikonversi saat peluncuran berikutnya. Nilai yang sama dengan bawaan lama dihapus sehingga bawaan model berlaku. Data di `$XDG_DATA_HOME/argvus/prompt` dipindahkan ke `$XDG_DATA_HOME/argvus/ferret`.

## Pemecahan masalah

- **Ferret menyatakan `argvus-ai` diperlukan**: pasang dengan `sudo pacman -S argvus-ai`.
- **Tidak ada GPU di `llama-server --list-devices`**: pasang `ggml-vulkan` dan driver Vulkan untuk GPU Anda, lalu periksa `vulkaninfo --summary`.
- **`llama-server` gagal dimulai atau kehabisan memori**: kurangi `-ngl` atau konteks (`-c`), atau gunakan `-ctk=q8_0 -ctv=q8_0`. `--device=none` berjalan di CPU.
- **Model Ollama tidak muncul di pemilih**: unduh dengan `ollama pull` dan pastikan Ollama versi 0.40 atau lebih baru dengan `ollama --version`.
- **Ferret menyatakan pesan terakhir melebihi konteks**: perbesar konteks dengan `-c` atau persingkat pesan.
