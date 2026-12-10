# RA Media Tools — Spesifikasi Proyek

**Status:** fondasi CLI Fase 01 dan Command Tree Fase 02.2 telah diimplementasikan serta diuji. Fondasi model dan default konfigurasi Fase 02.3.1 tersedia di `ra-core`; loader/merge Configuration Engine, command `config`, System Diagnostics, dan fitur media belum diimplementasikan.

## Identitas

| Properti | Nilai |
|---|---|
| Nama | RA Media Tools |
| Executable | `ra` |
| Pemilik | Random Activated |
| Bahasa | Rust Stable |
| Bentuk | CLI lintas platform, pemrosesan lokal tanpa backend/VPS/cloud |
| Repository resmi | [https://github.com/randomActivate/ra-media-tools](https://github.com/randomActivate/ra-media-tools) |
| Visibility | Public |
| Branch utama / remote | `main` / `origin` |
| Status repository | `main` memuat dokumentasi dan fondasi Fase 01; belum ada release atau binary aplikasi |
| Lisensi, model bisnis, signing key, detail kebijakan distribusi | TBD |

## Platform

Target rancangan: Linux (termasuk Debian, Ubuntu, Parrot OS), Windows CMD/PowerShell, macOS (Apple Silicon dan Intel), dan Android Termux. Prioritas awal adalah Linux x86_64. Platform lain menyusul. Termux menggunakan Android/Bionic dan memerlukan target build serta validasi tersendiri.

## Arsitektur dan teknologi yang direncanakan

Monorepo Cargo Workspace dengan modular monolith. Teknologi yang sudah digunakan: Clap, Tracing, Anyhow, Thiserror, dan Serde 1.0.230 dengan derive untuk model konfigurasi. TOML serta library direktori platform tetap menunggu tahap yang memerlukannya dan evaluasi implementasi. Tokio bukan kebutuhan otomatis. Reqwest dan Indicatif tetap kandidat fase fitur yang memerlukannya. Docker opsional dan bukan runtime requirement.

## Kapabilitas yang direncanakan

### Downloader

Target sumber yang dapat diakses dan diunduh secara sah: YouTube, TikTok, Instagram Reels, X/Twitter, Facebook, Vimeo, URL HTTP/HTTPS langsung, serta adapter lain. Rencana fungsi: deteksi sumber/metadata, pemilihan kualitas, video/audio, playlist jika didukung dan diizinkan, batch, resume/pause, retry, queue, progress/speed, output folder, dan integritas.

Direct HTTP/HTTPS dapat memakai HTTP Range, segmentasi paralel, penggabungan, koneksi adaptif/manual, resume, pemulihan kegagalan, dan pemeriksaan hasil. Preset rancangan: Conservative 4, Balanced 8, Fast 16, Custom 1–32; mode default Smart + Manual. Jangan menjanjikan percepatan; hasil dipengaruhi bandwidth, server, dan batas koneksi. Platform streaming tersegmentasi perlu strategi berbeda. Evaluasi yt-dlp sebagai engine ekstraksi, bukan membuat seluruh extractor sendiri. Dilarang melewati DRM, autentikasi, paywall, atau kontrol akses.

### Converter

Format sasaran yang perlu dievaluasi dan diuji: video MP4/MKV/AVI/MOV/WebM/GIF; audio MP3/WAV/FLAC/M4A/OGG/OPUS/AAC; gambar PNG/JPG/JPEG/WebP/BMP/TIFF/AVIF; dokumen TXT/Markdown/HTML/DOCX/PDF. Fungsi tambahan yang direncanakan: ekstrak audio, resize video/gambar, merge/split PDF, PDF ke gambar, dan gambar ke PDF. FFmpeg untuk media yang sesuai; LibreOffice opsional untuk dokumen. Jangan menyatakan dukungan format sebelum implementasi dan pengujian.

### Compressor

Rencana cakupan: video, audio, gambar, PDF, archive. Mode lossless menjaga data/kualitas semaksimal mungkin tanpa re-encoding lossy; lossy dapat menurunkan kualitas; smart memilih metode setelah analisis. Tampilkan ukuran sebelum/sesudah. Jangan menjanjikan ukuran turun dan jangan menghapus sumber otomatis.

### AI image enhancer

Rencana: upscale 2x/4x, target HD/Full HD/2K/4K jika model mendukung, denoise, sharpen, deblur, restoration, face restoration, dan color enhancement. Evaluasi ONNX Runtime serta Real-ESRGAN, SwinIR, GFPGAN, CodeFormer berdasarkan lisensi, kompatibilitas, ukuran, dan perangkat keras. Inference lokal, model dikelola/diunduh terpisah, CPU fallback. GPU hanya didukung setelah diuji. AI dapat merekonstruksi detail yang tidak ada dan tidak menjamin detail tersebut benar.

### Pendukung

Batch processing, metadata, informasi file, dependency/configuration manager, system diagnostics (`ra doctor`), model manager, dan update manager.

## Strategi dependency dan distribusi

Strategi bundled + system fallback: prioritaskan engine bawaan dari distribusi resmi; bila tidak ada, deteksi engine sistem yang kompatibel, periksa versi/kapabilitas, dan jelaskan jika dependency hilang. Tidak ada bundling atau unduhan binary pihak ketiga sebelum sumber, checksum, dan lisensi diperiksa. Tinjau pilihan build FFmpeg terhadap LGPL/GPL serta codec. Evaluasi engine: FFmpeg, yt-dlp, ONNX Runtime, dan LibreOffice bila diperlukan.

## Penyimpanan pengguna

Default root: `~/RA Media Tools/` pada Linux/macOS, `%USERPROFILE%\RA Media Tools\` pada Windows, `$HOME/RA Media Tools/` pada Termux. Konfigurasi harus dapat mengganti lokasi. Susunan direktori rencana:

```text
RA Media Tools/
├── Downloads/{Videos,Audios,Images,Others}/
├── Converted/{Videos,Audios,Images,Documents}/
├── Compressed/{Videos,Audios,Images,Documents,Archives}/
├── Enhanced/Images/
├── Batch/
└── Temp/
```

Jangan hapus file asli atau menimpa hasil tanpa izin. Beri nama baru saat bentrok. Bersihkan temporary dengan aman dan pertahankan artefak recovery yang masih diperlukan setelah kegagalan.

## Rancangan CLI

Perintah yang berfungsi dan diuji: `ra --help`, `ra --version`, dan `ra version`. Command tree Fase 02.2 juga mendaftarkan perintah berikut; command `config` dan `doctor` menampilkan pesan belum tersedia dan keluar dengan kode `1` sampai handler fiturnya diimplementasikan:

```text
ra
├── --help
├── --version
├── version
├── config
│   ├── show
│   ├── path
│   ├── validate
│   └── init
└── doctor
```

Semua target tersebut belum tersedia. Perintah media yang juga masih direncanakan: `ra download`, `ra convert`, `ra compress`, `ra enhance`, `ra batch`, `ra info`, `ra merge`, `ra split`, `ra models`, `ra update`, dan `ra changelog`.

Opsi konfigurasi global yang direncanakan untuk seluruh command:

| Opsi | Fungsi | Cakupan |
|---|---|---|
| `--log-level <LEVEL>` | Menimpa tingkat logging hanya untuk proses saat ini; nilai yang diterima `error`, `warn`, `info`, `debug`, atau `trace`. | Global, dapat digunakan sebelum atau sesudah command. |
| `--output-directory <PATH>` | Menimpa direktori output hanya untuk proses saat ini; mengikuti aturan resolver path konfigurasi. | Global, dapat digunakan sebelum atau sesudah command. |

Contoh pemakaian yang direncanakan:

```sh
ra --log-level debug doctor
ra --output-directory "/media/data/RA Media Tools" config show
```

Kedua opsi tidak menulis perubahan ke TOML. Prioritas nilai tetap default → TOML → environment variables → CLI, dengan penggabungan per field. Rancangan global mengikuti [dokumentasi Clap `Arg::global`](https://docs.rs/clap/latest/clap/struct.Arg.html#method.global).

Clap menangani kesalahan sintaks atau penggunaan CLI—misalnya opsi tidak dikenal atau argumen wajib tidak diberikan—dengan exit code `2`. Jika nilai `--log-level` atau `--output-directory` berhasil diparse sebagai argumen tetapi tidak valid secara semantik, aplikasi mengembalikan exit code `3` sebagai kesalahan konfigurasi. Validasi semantik dilakukan setelah parsing CLI agar pemetaan exit code Clap tidak bertentangan dengan pemetaan kesalahan konfigurasi.

## Persiapan Fase 02 — CLI Engine

Tujuan fase adalah membangun command tree, Configuration Engine, logging, error handling, dan system diagnostics. Ruang lingkup meliputi parsing/validasi TOML, penggabungan prioritas konfigurasi, exit code, `ra doctor`, unit/integration test, dokumentasi, dan integrasi CI. Linux x86_64 menjadi target implementasi dan pengujian pertama.

Prioritas konfigurasi dari terendah ke tertinggi: default aplikasi, file TOML, environment variables, lalu argumen CLI. Penggabungan dilakukan per field; sumber berprioritas lebih tinggi mengganti field yang sama dan mempertahankan field lain. Environment variables yang ditetapkan adalah `RA_GENERAL_LOG_LEVEL` dan `RA_STORAGE_OUTPUT_DIRECTORY`. Argumen CLI hanya berlaku pada proses saat ini dan tidak otomatis menulis file. Contoh konfigurasi:

```toml
[general]
log_level = "warn"

[storage]
output_directory = "~/RA Media Tools"
```

TOML menggunakan Strict Configuration: field atau section yang tidak dikenal ditolak sebagai error konfigurasi dengan exit code `3`. Tidak ada silent fallback ketika konfigurasi berisi nama yang tidak didukung.

Lokasi konfigurasi mengikuti standar platform. Pada Linux/Termux, gunakan `XDG_CONFIG_HOME` hanya jika nilainya tidak kosong, berupa path absolut, dan valid menurut aturan path platform terkait. Jika salah satu syarat tidak terpenuhi, gunakan lokasi fallback berikut; lokasi tetap divalidasi terhadap standar platform saat implementasi:

| Platform | Lokasi |
|---|---|
| Linux | `$XDG_CONFIG_HOME/ra-media-tools/config.toml`, atau `~/.config/ra-media-tools/config.toml` jika XDG tidak valid/tersedia |
| Windows | `%APPDATA%\RA Media Tools\config.toml` |
| macOS | `~/Library/Application Support/RA Media Tools/config.toml` |
| Termux | `$XDG_CONFIG_HOME/ra-media-tools/config.toml`, atau `~/.config/ra-media-tools/config.toml` jika XDG tidak valid/tersedia |

Pemetaan error baca konfigurasi: file tidak ditemukan berarti gunakan default aplikasi; TOML malformed atau nilai konfigurasi tidak valid berarti hentikan proses dengan exit code `3`; permission denied atau I/O error lain saat membaca berarti hentikan proses dengan exit code `1`. Jangan fallback diam-diam ke default jika file konfigurasi ada tetapi gagal dibaca. Command normal yang membutuhkan konfigurasi harus berhenti saat terjadi error; jangan mengubah, menghapus, atau memperbaiki file konfigurasi secara otomatis. `ra config validate` tetap mendiagnosis error: TOML malformed/nilai invalid berkode `3`, permission/I/O error berkode `1`. `ra doctor` tetap menjalankan pemeriksaan independen; konfigurasi invalid berkode `3` dan diprioritaskan, sedangkan permission/I/O error berkode `1` kecuali ditemukan error konfigurasi berkode `3`.

Path output menerima path absolut yang valid, `~` yang hanya diekspansi di awal path, atau path relatif terhadap home directory. Komponen `..` diperbolehkan menurut semantik OS dan dinormalisasi konsisten; symlink mengikuti semantik filesystem OS. Path tidak valid adalah error konfigurasi berkode `3`. Jangan memakai shell expansion, jangan membuat direktori output saat membaca konfigurasi, dan jangan mengubah/menghapus target symlink. Normalisasi leksikal tidak dengan sendirinya menjamin keamanan terhadap symlink atau race condition.

`config init` tidak boleh menimpa file yang sudah ada, harus membuat file secara atomik, aman terhadap proses bersamaan, mencegah file parsial, tidak menimpa target symlink secara tidak sengaja, dan memeriksa target dengan aman terhadap race condition. Gunakan mekanisme native filesystem sesuai platform. Linux/macOS menggunakan permission `0600`; Windows mengikuti ACL keamanan direktori pengguna. Jangan menganggap teknik filesystem tunggal berlaku identik di semua OS.

`ra config show` menampilkan konfigurasi efektif setelah merge dan sumber tiap nilai (`DEFAULT`, `TOML`, `ENVIRONMENT`, `CLI`); nilai sensitif disamarkan dan credential/token/cookie/secret tidak ditampilkan langsung. Command ini tidak mengubah file. Contoh output:

```text
General
  log_level: warn
  source: TOML

Storage
  output_directory: ~/RA Media Tools
  source: DEFAULT
```

`doctor` wajib dengan kategori pemeriksaan `Required`, `Optional`, dan `Feature-dependent`. Status hasil: `PASS` berhasil, `WARN` perlu perhatian tanpa menggagalkan aplikasi, `FAIL` pemeriksaan wajib gagal, dan `SKIP` tidak relevan/fitur tidak aktif. Dependency optional yang tidak tersedia menghasilkan `WARN`; fitur yang tidak aktif menghasilkan `SKIP`. Exit code doctor `0` jika tidak ada pemeriksaan wajib gagal atau error pembacaan konfigurasi, `1` jika pemeriksaan sistem wajib gagal atau permission/I/O error saat membaca konfigurasi, dan `3` jika konfigurasi malformed/invalid; kode `3` diprioritaskan atas kode `1`.

Logging mendukung `error`, `warn`, `info`, `debug`, dan `trace`, dengan default `warn`, diarahkan ke `stderr`, serta tidak merekam informasi sensitif. Exit code membedakan kesalahan sintaks/penggunaan dari nilai konfigurasi yang tidak valid: `0` proses berhasil; `1` kesalahan aplikasi atau sistem; `2` kesalahan sintaks/penggunaan CLI, termasuk argumen wajib yang tidak diberikan atau opsi tidak dikenal; `3` kesalahan konfigurasi, termasuk TOML rusak/tidak valid, nilai environment variable tidak valid, atau nilai konfigurasi dari argumen CLI tidak valid. Kesalahan sintaks/penggunaan CLI berkode `2`; nilai konfigurasi yang gagal validasi berkode `3`.

Kriteria penerimaan: command tree konsisten; konfigurasi default tersedia; TOML dapat dibaca dan divalidasi; penggabungan per field dan prioritas benar; command normal mengikuti STOP/FAIL-SAFE; `config validate`/`doctor` tetap mendiagnosis konfigurasi rusak dengan kode `3`; `config init` atomik, tidak menimpa, dan aman terhadap race/symlink; `config show` menampilkan sumber serta menyamarkan nilai sensitif; `config path` bekerja; status doctor dan exit code konsisten; logging aman; seluruh tes dan CI lulus; dokumentasi lengkap; final audit tidak memiliki temuan penghalang.

Serde 1.0.230 telah dievaluasi dan dipilih untuk derive model; versi tersebut mendukung MSRV Rust 1.85 dan berlisensi MIT atau Apache-2.0. TOML dan library direktori platform belum ditambahkan karena belum diperlukan untuk model/default. Tokio tidak otomatis diperlukan. Tidak termasuk fase ini: downloader, converter, compressor, AI Image Enhancer, batch processing, update manager, installer, dan GUI/TUI. Rincian desain dan batas fase ada di [ARCHITECTURE.md](ARCHITECTURE.md) dan [ROADMAP.md](ROADMAP.md).

## Update GitHub

Fitur wajib yang direncanakan: periksa versi lokal dan informasi rilis dari [GitHub Releases repository resmi](https://github.com/randomActivate/ra-media-tools/releases), bandingkan versi dan changelog; minta konfirmasi sebelum mengunduh/memasang; pilih paket berdasarkan OS/arsitektur; verifikasi checksum dan tanda tangan bila tersedia; pemasangan aman, rollback, serta perlindungan konfigurasi/data. URL repository resmi sudah dikonfirmasi, tetapi belum ada implementasi, release, atau binary aplikasi yang tersedia/dijanjikan. Signing key dan detail kebijakan distribusi tetap TBD.

## Keamanan dan batas kualitas

Validasi URL/path; gunakan proses dengan argumen terpisah; hindari command injection; rahasiakan token dan cookie dari source/log; timeout/retry aman; verifikasi checksum; lindungi file sumber dan temporary; periksa lisensi. Uji tiap fitur sebelum menyatakan berfungsi. Tidak ada klaim seluruh format/platform didukung pada tahap spesifikasi.
