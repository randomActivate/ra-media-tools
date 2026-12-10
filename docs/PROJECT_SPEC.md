# RA Media Tools — Spesifikasi Proyek

**Status:** fondasi CLI Fase 01 telah diimplementasikan dan diverifikasi. Kapabilitas media di bawah ini belum diimplementasikan atau diuji.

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
| Status repository | Remote `main` memuat dokumentasi awal; fondasi CLI Fase 01 tersedia lokal dan menunggu review, belum ada release aplikasi |
| Lisensi, model bisnis, signing key, detail kebijakan distribusi | TBD |

## Platform

Target rancangan: Linux (termasuk Debian, Ubuntu, Parrot OS), Windows CMD/PowerShell, macOS (Apple Silicon dan Intel), dan Android Termux. Prioritas awal adalah Linux x86_64. Platform lain menyusul. Termux menggunakan Android/Bionic dan memerlukan target build serta validasi tersendiri.

## Arsitektur dan teknologi yang direncanakan

Monorepo Cargo Workspace dengan modular monolith. Rencana teknologi: Clap (CLI), Tokio (async runtime), Reqwest (HTTP), Indicatif (progress), Serde dan TOML (serialisasi/konfigurasi), Tracing (logging), Anyhow dan Thiserror (error), Cargo Test (pengujian), GitHub Actions (CI/CD). Docker opsional dan bukan runtime requirement. Pilihan ini adalah rancangan, bukan dependency yang telah dipasang.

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

Perintah yang telah tersedia dan diuji pada Fase 01: `ra --help`, `ra --version`, dan `ra version`. Perintah yang masih direncanakan dan belum tersedia: `ra download`, `ra convert`, `ra compress`, `ra enhance`, `ra batch`, `ra info`, `ra merge`, `ra split`, `ra config`, `ra doctor`, `ra models`, `ra update`, dan `ra changelog`. Contoh rancangan: `ra download "URL" --connections 8`, `ra convert video.mp4 --to mp3`, `ra compress foto.png --mode lossless`, `ra enhance foto.jpg --scale 2`, `ra doctor`, `ra update --check`, `ra models list`. Contoh rancangan bukan klaim fungsi; lihat repository resmi [RA Media Tools](https://github.com/randomActivate/ra-media-tools).

## Update GitHub

Fitur wajib yang direncanakan: periksa versi lokal dan informasi rilis dari [GitHub Releases repository resmi](https://github.com/randomActivate/ra-media-tools/releases), bandingkan versi dan changelog; minta konfirmasi sebelum mengunduh/memasang; pilih paket berdasarkan OS/arsitektur; verifikasi checksum dan tanda tangan bila tersedia; pemasangan aman, rollback, serta perlindungan konfigurasi/data. URL repository resmi sudah dikonfirmasi, tetapi belum ada implementasi, release, atau binary aplikasi yang tersedia/dijanjikan. Signing key dan detail kebijakan distribusi tetap TBD.

## Keamanan dan batas kualitas

Validasi URL/path; gunakan proses dengan argumen terpisah; hindari command injection; rahasiakan token dan cookie dari source/log; timeout/retry aman; verifikasi checksum; lindungi file sumber dan temporary; periksa lisensi. Uji tiap fitur sebelum menyatakan berfungsi. Tidak ada klaim seluruh format/platform didukung pada tahap spesifikasi.
