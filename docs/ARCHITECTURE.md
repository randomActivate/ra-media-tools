# Arsitektur yang Direncanakan

**Status:** rancangan arsitektur berlanjut. Perubahan lokal Fase 01 menambahkan Cargo Workspace dengan crate CLI dan core; modul media lain tetap berupa rencana. Perubahan lokal ini belum di-commit atau di-push.

## Repository proyek

Repository resmi: [https://github.com/randomActivate/ra-media-tools](https://github.com/randomActivate/ra-media-tools), Public, branch utama `main`, remote lokal `origin`. Branch ini berisi dokumentasi awal; belum ada implementasi atau GitHub Release binary.

Lisensi, model bisnis, signing key, dan detail kebijakan distribusi tetap TBD.

## Prinsip

- Rust Stable, Cargo Workspace monorepo, modular monolith.
- Pemisahan antarmuka CLI, orkestrasi use case, domain media, adapter engine eksternal, konfigurasi, dan filesystem.
- Pemrosesan media lokal; tidak membutuhkan backend, VPS, atau cloud processing.
- Dependensi engine menggunakan strategi bundled + system fallback setelah asal, lisensi, versi, kemampuan, dan integritas diperiksa.
- Sumber asli tidak ditimpa/dihapus otomatis; output baru menggunakan nama unik.

## Batas modul yang direncanakan

Anggota Cargo Workspace yang sudah dibuat:

```text
apps/ra-cli/  parsing Clap, logging terminal, dan dispatch command
crates/ra-core/  pemformatan informasi aplikasi dan error domain dasar
```

Downloader, converter, compressor, enhancer, metadata, batch, konfigurasi, dependency, filesystem, dan media belum dibuat sebagai crate. Tambahkan pemisahan tersebut hanya saat fase terkait disetujui dan tanggung jawabnya jelas. Direktori packaging dan models juga belum dibuat.

## Alur lapisan

```text
Argumen CLI (Clap)
        ↓
Use case / orkestrasi (core)
        ↓
Domain dan kebijakan fitur
        ↓
Port adapter: HTTP, FFmpeg/yt-dlp, ONNX, filesystem, konfigurasi
        ↓
Sistem lokal / engine terdeteksi dan tervalidasi
```

Clap digunakan oleh CLI; Anyhow membungkus error pada entry point; Thiserror menyediakan error domain core; Tracing dan tracing-subscriber menyediakan diagnostik. Tokio/Reqwest, Indicatif, Serde/TOML tetap direncanakan untuk fase fitur yang memerlukannya. Versi dependency dikunci di `Cargo.lock` dan dikelola terpusat melalui root workspace.

## Downloader dan koneksi

Direct HTTP memeriksa dukungan byte range dan kemampuan server terlebih dahulu. Bila aman dan didukung, engine dapat membagi rentang, membatasi jumlah koneksi (Smart + Manual; preset 4/8/16, custom 1–32), menggabungkan segmen, resume, retry, dan memeriksa hasil. Jika server tidak mendukung atau respons tidak konsisten, gunakan jalur serial/fallback. Jangan mengasumsikan server mengizinkan koneksi paralel. Platform streaming tersegmentasi memakai adapter/engine platform seperti yt-dlp yang dievaluasi terpisah; jangan memaksakan desain Range file langsung.

## Dependency dan process boundary

Deteksi engine bawaan resmi lebih dahulu, lalu engine sistem yang kompatibel. Tampilkan versi/kapabilitas dan instruksi dependency yang jelas. Jalankan proses eksternal dengan executable dan argumen terpisah melalui API process, timeout, dan penanganan output; jangan membangun shell command dari input pengguna. Jangan mengambil binary/model tanpa validasi sumber, lisensi, dan checksum.

## Data, konfigurasi, dan recovery

Default storage mengikuti OS di spesifikasi; pengguna dapat mengganti root. Pisahkan Downloads, Converted, Compressed, Enhanced, Batch, Temp. Gunakan pembuatan output collision-safe, temporary terisolasi, dan cleanup hanya setelah hasil tervalidasi. Pertahankan bahan recovery saat operasi gagal jika masih berguna. Konfigurasi dan file pengguna harus tetap tersedia melewati update.

## Update dan trust

Update manager direncanakan mengambil informasi rilis hanya dari [GitHub Releases repository resmi](https://github.com/randomActivate/ra-media-tools/releases). Repository sudah dikonfirmasi; belum ada implementasi, release, atau binary yang tersedia/dijanjikan. Cocokkan versi dan target OS/arsitektur, tampilkan changelog dan minta konfirmasi, verifikasi checksum/tanda tangan bila tersedia, pasang secara aman, dan dukung rollback. Signing key dan detail kebijakan distribusi tetap TBD; format manifest dan strategi paket masih perlu dirancang.

## Keamanan dan batasan

Validasi URL/path dan respons server, lindungi file sumber, sembunyikan credential/cookie dari log, gunakan timeout/retry, verifikasi integritas, dan dokumentasikan batas platform/format. Jangan melewati DRM/auth/paywall/access controls. Untuk AI, inference lokal dengan CPU fallback; GPU tidak dijanjikan sebelum diuji dan output dapat merekonstruksi detail yang tidak pasti.
