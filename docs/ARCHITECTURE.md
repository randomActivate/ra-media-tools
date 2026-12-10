# Arsitektur yang Direncanakan

**Status:** Fase 01 dan Command Tree Fase 02.2 telah diimplementasikan serta diuji. Model dan default konfigurasi Fase 02.3.1 telah tersedia di `ra-core`; loader/merge Configuration Engine, command `config`, dan System Diagnostics belum tersedia. Bagian berikut tetap mencatat rancangan fase lanjutan.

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

Clap digunakan oleh CLI; Anyhow membungkus error pada entry point; Thiserror menyediakan error domain core; Tracing dan tracing-subscriber menyediakan diagnostik. Serde 1.0.230 dengan derive digunakan untuk model konfigurasi. TOML dan library direktori platform belum ditambahkan; Tokio/Reqwest dan Indicatif tetap menunggu fase yang memerlukannya. Versi dependency dikunci di `Cargo.lock` dan dikelola terpusat melalui root workspace.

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

Struktur command tersebut kini terdaftar pada parser Clap. `config` dan `doctor` masih placeholder dan belum menjalankan operasi. CLI menangani parsing, dispatch, serta penyajian; core akan menangani pemuatan, penggabungan, validasi konfigurasi, serta pemeriksaan sistem yang tidak bergantung pada terminal ketika fase-fase tersebut diimplementasikan.

Opsi konfigurasi global yang direncanakan adalah `--log-level <LEVEL>` dan `--output-directory <PATH>`. Keduanya dapat digunakan sebelum atau sesudah command, berlaku hanya untuk proses saat ini, dan tidak menulis kembali TOML. Level yang diterima ialah `error`, `warn`, `info`, `debug`, dan `trace`; path output mengikuti aturan resolver di bawah. CLI tetap menjadi prioritas tertinggi dalam merge per field. Pewarisan opsi global mengikuti [dokumentasi Clap `Arg::global`](https://docs.rs/clap/latest/clap/struct.Arg.html#method.global).

Clap menangani kesalahan sintaks atau penggunaan CLI—seperti opsi tidak dikenal atau argumen wajib yang tidak diberikan—dengan exit code `2`. Nilai `--log-level` atau `--output-directory` yang berhasil diparse tetapi invalid secara semantik menghasilkan exit code `3` sebagai kesalahan konfigurasi. Validasi semantik berjalan setelah parsing CLI, sehingga tidak menimpa atau berbenturan dengan exit code `2` yang ditetapkan Clap.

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

Parsing TOML menerapkan Strict Configuration: field dan section yang tidak dikenal ditolak sebagai configuration error berkode `3`; loader tidak mengabaikannya dan tidak fallback diam-diam.

Lokasi konfigurasi mengikuti standar platform. Pada Linux/Termux, gunakan `XDG_CONFIG_HOME` hanya jika nilainya tidak kosong, berupa path absolut, dan valid menurut aturan path platform terkait. Jika salah satu syarat tidak terpenuhi, gunakan lokasi fallback di bawah:

| Platform | Lokasi |
|---|---|
| Linux | `$XDG_CONFIG_HOME/ra-media-tools/config.toml`, atau `~/.config/ra-media-tools/config.toml` jika XDG tidak valid/tersedia |
| Windows | `%APPDATA%\RA Media Tools\config.toml` |
| macOS | `~/Library/Application Support/RA Media Tools/config.toml` |
| Termux | `$XDG_CONFIG_HOME/ra-media-tools/config.toml`, atau `~/.config/ra-media-tools/config.toml` jika XDG tidak valid/tersedia |

Pemetaan error pembacaan konfigurasi: file tidak ditemukan berarti gunakan default aplikasi; TOML malformed atau nilai konfigurasi tidak valid berarti berhenti dengan exit code `3`; permission denied atau I/O error lain saat membaca berarti berhenti dengan exit code `1`. Jangan pernah fallback diam-diam ke default ketika file yang ada gagal dibaca. Command normal yang membutuhkan konfigurasi harus berhenti pada error, dan file konfigurasi tidak boleh diubah, dihapus, atau diperbaiki otomatis. `ra config validate` tetap mendiagnosis error: malformed/nilai invalid berkode `3`, sedangkan permission/I/O error berkode `1`. `ra doctor` tetap menjalankan pemeriksaan lain yang independen; konfigurasi invalid menghasilkan kode `3`, sementara permission/I/O error menghasilkan kode `1` kecuali ada error konfigurasi berkode `3` yang diprioritaskan.

Path output menerima path absolut yang valid, `~` yang hanya diekspansi di awal path, dan path relatif terhadap home directory. Komponen `..` diperbolehkan sesuai semantik OS dan dinormalisasi konsisten; symlink mengikuti semantik filesystem OS. Jangan memakai shell expansion. Validasi path gagal menghasilkan error konfigurasi. Membaca konfigurasi tidak membuat direktori dan tidak mengubah atau menghapus target symlink. Normalisasi leksikal saja tidak menjamin keamanan terhadap symlink atau race condition.

`ra config init` tidak boleh menimpa file, harus membuat file secara atomik, aman terhadap proses bersamaan, menghindari file parsial jika penulisan gagal, dan tidak menimpa target symlink secara tidak sengaja. Kondisi target harus diperiksa dengan aman terhadap race condition. Gunakan mekanisme native filesystem sesuai platform; jangan menganggap satu teknik berlaku sama di semua OS. Linux/macOS memakai permission file `0600`; Windows mengikuti ACL keamanan direktori pengguna.

`ra config show` menampilkan konfigurasi efektif dan sumber setiap nilai (`DEFAULT`, `TOML`, `ENVIRONMENT`, atau `CLI`), menyamarkan nilai sensitif, tidak menampilkan credential/token/cookie/secret, dan tidak mengubah file. Contoh:

```text
General
  log_level: warn
  source: TOML

Storage
  output_directory: ~/RA Media Tools
  source: DEFAULT
```

Serde 1.0.230 dipilih setelah evaluasi kebutuhan model, MSRV Rust 1.85, lisensi MIT/Apache-2.0, dan status pemeliharaan; fitur `derive` mendukung serialisasi/deserialisasi model. TOML dan library direktori platform belum diperlukan pada tahap model/default dan ditunda sampai tahap loader atau lokasi.

### Error, logging, dan diagnostics

Exit code membedakan kesalahan penggunaan dari nilai konfigurasi yang tidak valid: `0` berarti proses berhasil; `1` berarti kesalahan aplikasi atau sistem; `2` berarti kesalahan sintaks/penggunaan CLI, termasuk argumen wajib yang tidak diberikan atau opsi yang tidak dikenal; `3` berarti kesalahan konfigurasi, termasuk TOML rusak/tidak valid, nilai environment variable tidak valid, atau nilai konfigurasi dari argumen CLI tidak valid. Kesalahan sintaks/penggunaan tetap berkode `2`; nilai konfigurasi yang gagal validasi berkode `3`. Logging mendukung `error`, `warn`, `info`, `debug`, dan `trace`; default level `warn`; keluaran ke `stderr`; data sensitif tidak dicatat.

`doctor` wajib dan mengelompokkan pemeriksaan sebagai `Required`, `Optional`, atau `Feature-dependent`. Status hasilnya: `PASS` (berhasil), `WARN` (perlu perhatian tetapi tidak menggagalkan aplikasi), `FAIL` (pemeriksaan wajib gagal), dan `SKIP` (tidak relevan/fitur tidak aktif). Dependency optional yang tidak tersedia menghasilkan `WARN`; feature-dependent yang tidak aktif menghasilkan `SKIP`.

`doctor` keluar dengan `0` jika tidak ada pemeriksaan wajib yang gagal atau error pembacaan konfigurasi, `1` jika pemeriksaan sistem wajib gagal atau konfigurasi tidak dapat dibaca karena permission/I/O error, dan `3` jika konfigurasi malformed/invalid. Kode `3` diprioritaskan atas kode `1`. Kesalahan sintaks/penggunaan CLI tetap berkode `2`.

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
