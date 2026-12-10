# Panduan Pengembangan

Repository resmi [randomActivate/ra-media-tools](https://github.com/randomActivate/ra-media-tools) berstatus Public dengan branch utama `main` dan remote `origin`. Fase 01 dan Command Tree Fase 02.2 telah diimplementasikan; model/default konfigurasi Fase 02.3.1 tersedia di `ra-core`. Loader/merge Configuration Engine, `config`, `doctor`, System Diagnostics, fitur media, dan binary yang diterbitkan melalui GitHub Release belum tersedia.

Lisensi, model bisnis, signing key, dan detail kebijakan distribusi tetap TBD.

## Prasyarat yang direncanakan

- Rust Stable dan Cargo (instalasi melalui dokumentasi resmi: https://www.rust-lang.org/tools/install).
- Git untuk version control. GitHub CLI opsional untuk workflow GitHub; lihat [GITHUB_SETUP.md](GITHUB_SETUP.md).
- Linux x86_64 adalah target kerja/pengujian awal. Engine media/model hanya diperlukan pada fase yang menggunakannya dan harus diperiksa versi, lisensi, serta sumbernya.

## Alur kontribusi

1. Baca `AGENTS.md` dan dokumen fase yang relevan.
2. Periksa status repository dan perubahan lokal sebelum mengedit.
3. Pastikan scope fase telah disetujui. Jangan melanjutkan fase berikutnya tanpa persetujuan.
4. Buat perubahan sekecil yang memenuhi kriteria; pertahankan sumber dan output pengguna.
5. Tambahkan/update pengujian dan dokumentasi sesuai scope yang disetujui.
6. Jalankan pemeriksaan relevan dan laporkan perintah serta hasil aktual.
7. Tinjau diff dan laporkan file, hasil, risiko, dan TODO.

## Perintah Rust

Perintah pemeriksaan berikut tersedia pada workspace saat ini.

| Tujuan | Perintah | Fungsi dan parameter | Persyaratan / kemungkinan error |
|---|---|---|---|
| Format kode | `cargo fmt --all -- --check` | Memeriksa format semua crate; `--check` tidak menulis perubahan. | Memerlukan toolchain Rust/Cargo; gagal bila format perlu diperbaiki. |
| Lint | `cargo clippy --workspace --all-targets -- -D warnings` | Menjalankan Clippy pada target workspace dan menjadikan warning sebagai error. | Memerlukan workspace/dependency terunduh; gagal pada warning atau dependency/build error. |
| Test | `cargo test --workspace` | Menjalankan tes seluruh workspace. | Memerlukan workspace; gagal bila compile atau tes gagal. |
| Build | `cargo build --workspace` | Membangun workspace untuk target host. | Memerlukan toolchain/dependency; gagal bila dependency tidak tersedia atau kompilasi error. |
| CLI help | `cargo run -p ra-cli -- --help` | Membangun lalu menampilkan bantuan executable `ra`. | Memerlukan dependency Cargo; gagal bila kompilasi gagal. |
| CLI version flag | `cargo run -p ra-cli -- --version` | Menampilkan versi package melalui Clap. | Memerlukan dependency Cargo; gagal bila kompilasi gagal. |
| CLI version subcommand | `cargo run -p ra-cli -- version` | Menampilkan versi melalui alur crate core. | Memerlukan dependency Cargo; gagal bila kompilasi gagal. |

Dokumentasi resmi: [Cargo](https://doc.rust-lang.org/cargo/), [Cargo run](https://doc.rust-lang.org/cargo/commands/cargo-run.html), [rustfmt](https://github.com/rust-lang/rustfmt), [Clippy](https://doc.rust-lang.org/clippy/), dan repository [RA Media Tools](https://github.com/randomActivate/ra-media-tools).

## Memperbarui GitHub Actions dengan aman

Workflow CI mem-pin action ke full commit SHA. Pin saat ini: [actions/checkout v7.0.1](https://github.com/actions/checkout/releases/tag/v7.0.1), SHA `3d3c42e5aac5ba805825da76410c181273ba90b1`; dan ref tag major `v1` milik dtolnay/rust-toolchain yang saat diperiksa menunjuk commit [d915a31d3cb64096b97269d1c7dd6373c82e7d31](https://github.com/dtolnay/rust-toolchain/tree/d915a31d3cb64096b97269d1c7dd6373c82e7d31), dengan input toolchain `stable`.

Untuk memperbarui action, pilih versi rilis dari repository resmi pemilik action, periksa catatan rilis dan source pada commit yang dituju, lalu pastikan tag resmi menunjuk ke commit tersebut. Salin full SHA 40 karakter dari repository yang sama; jangan mengambil SHA dari fork atau menebaknya. Ubah referensi `uses` ke SHA penuh dan pertahankan komentar versi. Tinjau diff/source, pertahankan izin minimum `contents: read`, lalu jalankan workflow CI dan tinjau hasilnya sebelum merge.

Rujukan: [GitHub Docs — secure use of third-party actions](https://docs.github.com/en/actions/reference/security/secure-use#using-third-party-actions), [actions/checkout tag v7.0.1](https://github.com/actions/checkout/tree/3d3c42e5aac5ba805825da76410c181273ba90b1), dan [commit sumber dtolnay/rust-toolchain yang terverifikasi](https://github.com/dtolnay/rust-toolchain/tree/d915a31d3cb64096b97269d1c7dd6373c82e7d31).

## Pengembangan Fase 02

Command Tree Fase 02.2 serta model/default konfigurasi Fase 02.3.1 telah diimplementasikan. Sebelum melanjutkan tahap berikutnya, pastikan persetujuan pengguna dan baca keputusan serta kriteria penerimaan di [PROJECT_SPEC.md](PROJECT_SPEC.md), [ARCHITECTURE.md](ARCHITECTURE.md), dan [ROADMAP.md](ROADMAP.md). Loader/merge Configuration Engine dan System Diagnostics belum diimplementasikan. Targetnya Linux x86_64 dengan Rust Stable dan Cargo Workspace yang ada; pertahankan modular monolith.

Configuration Engine yang direncanakan menggabungkan nilai per field dengan prioritas default aplikasi → TOML → environment variables → CLI. Environment variables yang ditetapkan: `RA_GENERAL_LOG_LEVEL` dan `RA_STORAGE_OUTPUT_DIRECTORY`. CLI hanya berlaku pada proses berjalan dan tidak menulis balik file.

Opsi CLI global yang direncanakan adalah `--log-level <LEVEL>` (`error`, `warn`, `info`, `debug`, `trace`) dan `--output-directory <PATH>`. Keduanya dapat digunakan sebelum atau sesudah command, mengubah nilai hanya untuk proses saat ini, dan tidak menulis kembali TOML. Path mengikuti aturan resolver konfigurasi. Contoh: `ra --log-level debug doctor` dan `ra --output-directory "/media/data/RA Media Tools" config show`. Rancangan global merujuk pada [dokumentasi Clap `Arg::global`](https://docs.rs/clap/latest/clap/struct.Arg.html#method.global).

Clap menangani kesalahan sintaks/penggunaan—termasuk opsi tidak dikenal atau argumen wajib yang tidak diberikan—dengan exit code `2`. Nilai `--log-level` atau `--output-directory` yang secara sintaks berhasil diparse tetapi invalid secara semantik menghasilkan exit code `3` sebagai kesalahan konfigurasi. Jalankan validasi semantik setelah parsing CLI agar exit code Clap dan pemetaan kesalahan konfigurasi tidak berkonflik.

Parsing TOML mengikuti Strict Configuration: field atau section yang tidak dikenal ditolak sebagai configuration error berkode `3`, tanpa diabaikan atau fallback diam-diam. Prioritas tetap default → TOML → environment variables → CLI, dengan merge per field.

Pemetaan error baca config: file tidak ditemukan memakai default; TOML malformed atau nilai konfigurasi invalid menghentikan command dengan kode `3`; permission denied atau I/O error lain menghentikan command dengan kode `1`. Jangan fallback diam-diam jika file ada tetapi gagal dibaca, dan jangan mengubah, menghapus, atau memperbaiki file otomatis. Command normal yang membutuhkan konfigurasi berhenti saat terjadi error. `ra config validate` tetap mendiagnosis: malformed/nilai invalid menghasilkan `3`, permission/I/O menghasilkan `1`. `ra doctor` tetap menjalankan pemeriksaan independen; konfigurasi invalid menghasilkan `3` yang diprioritaskan, sedangkan permission/I/O menghasilkan `1`. Lokasi config mengikuti standar platform. Pada Linux/Termux, gunakan `XDG_CONFIG_HOME` hanya jika nilainya tidak kosong, absolut, dan valid menurut aturan platform; jika tidak, gunakan `~/.config/ra-media-tools/config.toml`.

Path output menerima absolut yang valid, `~` yang diekspansi hanya di awal, dan relatif terhadap home directory. Komponen `..` diperbolehkan sesuai semantik OS dan dinormalisasi konsisten; symlink mengikuti semantik filesystem OS. Path invalid menghasilkan error konfigurasi `3`. Jangan gunakan shell expansion atau membuat direktori saat membaca config; membaca juga tidak mengubah/menghapus target symlink. Normalisasi leksikal tidak menjamin keamanan terhadap symlink/race.

`config init` tidak menimpa file, membuat file secara atomik, aman terhadap proses bersamaan, mencegah file parsial, tidak menimpa target symlink secara tidak sengaja, dan memverifikasi target dengan aman dari race. Linux/macOS memakai permission `0600`; Windows mengikuti ACL keamanan direktori pengguna. Implementasi harus memakai mekanisme native yang sesuai OS, bukan mengasumsikan teknik yang identik.

`ra config show` menampilkan konfigurasi efektif dan sumber tiap nilai (`DEFAULT`, `TOML`, `ENVIRONMENT`, `CLI`), menyamarkan nilai sensitif, tidak menampilkan credential/token/cookie/secret secara langsung, serta tidak mengubah file. Contoh:

```text
General
  log_level: warn
  source: TOML

Storage
  output_directory: ~/RA Media Tools
  source: DEFAULT
```

Logging mendukung `error`, `warn`, `info`, `debug`, dan `trace`; default `warn`; output ke `stderr`; informasi sensitif tidak dicatat. Exit code umum: `0` berhasil; `1` kesalahan aplikasi/sistem; `2` sintaks/penggunaan CLI (argumen wajib hilang atau opsi tidak dikenal); `3` konfigurasi invalid, termasuk TOML, environment variable, dan nilai konfigurasi CLI. Nilai konfigurasi CLI yang invalid berkode `3`, bukan error sintaks `2`.

`doctor` wajib dengan kategori `Required`, `Optional`, `Feature-dependent` dan status `PASS`, `WARN`, `FAIL`, `SKIP`. `WARN` tidak menggagalkan aplikasi; optional dependency tak tersedia menghasilkan `WARN`; fitur tidak aktif menghasilkan `SKIP`. `FAIL` untuk pemeriksaan sistem wajib menghasilkan kode `1`; konfigurasi malformed/invalid menghasilkan kode `3` yang diprioritaskan; permission/I/O error saat membaca konfigurasi menghasilkan kode `1`; kode `0` hanya jika tidak ada pemeriksaan wajib gagal atau error pembacaan konfigurasi. Kesalahan sintaks/penggunaan CLI tetap `2`.

`config validate` saat TOML rusak menampilkan error lalu keluar `3`; command normal yang membutuhkan konfigurasi berhenti tanpa fallback. `doctor` tetap melaporkan pemeriksaan lain yang independen dari konfigurasi.

Serde 1.0.230 dengan derive telah dipilih dan digunakan untuk model konfigurasi; MSRV upstream kompatibel dengan Rust 1.85 dan lisensinya MIT atau Apache-2.0. TOML dan library direktori platform tetap ditunda sampai loader/lokasi memerlukannya; Tokio tidak otomatis diperlukan.

Sebelum Fase 02 dinyatakan selesai, verifikasi command tree dan exit code, prioritas serta validasi konfigurasi, perilaku aman file init, `config show`/`path`, diagnostics untuk dependency opsional, dan redaksi logging. Tambahkan unit/integration test untuk jalur sukses dan error, jalankan pemeriksaan CI, lalu sinkronkan dokumentasi. Command lanjutan tidak boleh disebut berfungsi sampai handler dan pengujiannya selesai.

## Keamanan implementasi

- Gunakan argumen process terpisah, jangan shell interpolation untuk input pengguna.
- Validasi URL/path, batasi timeout/retry, dan jangan log token/cookie.
- Jangan menimpa file; tangani benturan nama dengan aman.
- Verifikasi checksum sumber/model/binary sebelum pemakaian sesuai rancangan.
- Tinjau lisensi dependency, codec dan model sebelum bundling/distribusi.
- Laporkan dukungan format/platform hanya berdasarkan pengujian yang benar-benar selesai.

## Dokumentasi perintah terminal

Setiap panduan perintah harus mencakup tujuan, fungsi, parameter, contoh, persyaratan, kemungkinan error, dan tautan dokumentasi GitHub/dependency yang relevan. Repository resmi: [https://github.com/randomActivate/ra-media-tools](https://github.com/randomActivate/ra-media-tools). Untuk panduan kolaborasi GitHub, gunakan juga tautan GitHub Docs di [GITHUB_SETUP.md](GITHUB_SETUP.md). Perintah Cargo di atas dapat dijalankan pada workspace saat ini; rujukan Cargo/rustfmt/Clippy disertakan karena dokumentasi resmi perintah tersebut disediakan oleh proyek Rust.
