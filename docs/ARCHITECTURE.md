# Arsitektur yang Direncanakan

**Status:** Fase 01 — Project Foundation telah di-commit dan di-push ke repository resmi. Dokumen ini mencatat rancangan Fase 02 — CLI Engine; implementasinya belum dimulai.

## Repository proyek

Repository resmi: [https://github.com/randomActivate/ra-media-tools](https://github.com/randomActivate/ra-media-tools), Public, branch utama `main`, remote lokal `origin`. Fondasi Fase 01 telah tersedia di `main`. Belum ada GitHub Release atau binary aplikasi yang dipublikasikan.

Lisensi, model bisnis, signing key, dan detail kebijakan distribusi tetap TBD.

## Prinsip

- Rust Stable, Cargo Workspace monorepo, modular monolith.
- Pemisahan antarmuka CLI, orkestrasi use case, domain media, adapter engine eksternal, konfigurasi, dan filesystem.
- Pemrosesan media lokal; tidak membutuhkan backend, VPS, atau cloud processing.
- Dependensi engine menggunakan strategi bundled + system fallback setelah asal, lisensi, versi, kemampuan, dan integritas diperiksa.
- Sumber asli tidak ditimpa/dihapus otomatis; output baru menggunakan nama unik.

## Batas modul yang direncanakan

Anggota Cargo Workspace yang sudah dibuat pada Fase 01:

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

## Rancangan Fase 02 — CLI Engine

Fase ini tetap memakai Cargo Workspace dan modular monolith. CLI dan core dapat dipisahkan ke modul internal bila tanggung jawabnya jelas; crate baru tidak dibuat tanpa kebutuhan arsitektural. Command tree yang dituju:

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

Daftar tersebut adalah target, bukan klaim command sudah tersedia. CLI menangani parsing dan penyajian; core menangani pemuatan, penggabungan, validasi konfigurasi, serta pemeriksaan sistem yang tidak bergantung pada terminal.

### Konfigurasi

Format file adalah TOML. Nilai digabung menurut urutan prioritas berikut; sumber lebih tinggi mengganti nilai sumber sebelumnya:

1. Default aplikasi.
2. File TOML.
3. Environment variables.
4. Argumen CLI.

Penggabungan dilakukan per field: nilai dari sumber lebih tinggi menggantikan field yang sama, sementara field lain tetap dipertahankan. Environment variables yang ditetapkan adalah `RA_GENERAL_LOG_LEVEL` dan `RA_STORAGE_OUTPUT_DIRECTORY`. Argumen CLI hanya berlaku untuk proses saat ini dan tidak menulis balik file konfigurasi. Contoh bentuk TOML:

```toml
[general]
log_level = "warn"

[storage]
output_directory = "~/RA Media Tools"
```

Lokasi konfigurasi mengikuti standar platform. Pada Linux/Termux, gunakan `XDG_CONFIG_HOME` hanya jika nilainya tidak kosong, berupa path absolut, dan valid menurut aturan path platform terkait. Jika salah satu syarat tidak terpenuhi, gunakan lokasi fallback di bawah:

| Platform | Lokasi |
|---|---|
| Linux | `$XDG_CONFIG_HOME/ra-media-tools/config.toml`, atau `~/.config/ra-media-tools/config.toml` jika XDG tidak valid/tersedia |
| Windows | `%APPDATA%\RA Media Tools\config.toml` |
| macOS | `~/Library/Application Support/RA Media Tools/config.toml` |
| Termux | `$XDG_CONFIG_HOME/ra-media-tools/config.toml`, atau `~/.config/ra-media-tools/config.toml` jika XDG tidak valid/tersedia |

File konfigurasi yang tidak tersedia berarti gunakan default aplikasi. Jika file tersedia tetapi TOML rusak/tidak valid, gunakan STOP/FAIL-SAFE: hentikan aplikasi dengan pesan error konfigurasi yang jelas, pertahankan file asli, jangan fallback ke default, dan jangan memperbaiki atau menimpa otomatis.

Path output mendukung path absolut, `~` pada awal path, dan path relatif yang diselesaikan terhadap home directory. Resolusi dilakukan aplikasi tanpa shell expansion. Membaca konfigurasi tidak boleh membuat direktori secara diam-diam. `config init` tidak boleh menimpa file, harus aman terhadap proses pembuatan bersamaan, dan harus mencegah file parsial bila penulisan gagal.

Serde, TOML, dan library direktori platform masih harus dievaluasi. Jangan menambah dependency sebelum persetujuan implementasi. Tokio tidak menjadi kebutuhan otomatis untuk fase ini.

### Error, logging, dan diagnostics

Exit code membedakan kesalahan penggunaan dari nilai konfigurasi yang tidak valid: `0` berarti proses berhasil; `1` berarti kesalahan aplikasi atau sistem; `2` berarti kesalahan sintaks/penggunaan CLI, termasuk argumen wajib yang tidak diberikan atau opsi yang tidak dikenal; `3` berarti kesalahan konfigurasi, termasuk TOML rusak/tidak valid, nilai environment variable tidak valid, atau nilai konfigurasi dari argumen CLI tidak valid. Kesalahan sintaks/penggunaan tetap berkode `2`; nilai konfigurasi yang gagal validasi berkode `3`. Logging mendukung `error`, `warn`, `info`, `debug`, dan `trace`; default level `warn`; keluaran ke `stderr`; data sensitif tidak dicatat.

`doctor` wajib dan mengelompokkan pemeriksaan sebagai `Required`, `Optional`, atau `Feature-dependent`. Pemeriksaan optional atau yang hanya relevan untuk fitur tertentu tidak boleh menyebabkan false failure ketika dependency/fitur tersebut tidak dibutuhkan.

Fase 02 menargetkan Linux x86_64 terlebih dahulu. Perilaku Windows, macOS, dan Termux tetap harus divalidasi sebelum mengklaim dukungan.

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
