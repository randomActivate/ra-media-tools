# Panduan Pengembangan

Repository resmi [randomActivate/ra-media-tools](https://github.com/randomActivate/ra-media-tools) berstatus Public dengan branch utama `main` dan remote `origin`. Fase 01 — Project Foundation telah di-commit dan di-push. Fase 02 masih dalam tahap persiapan dokumentasi; implementasinya belum dimulai. Fitur media dan binary yang diterbitkan melalui GitHub Release belum tersedia.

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

## Persiapan pengembangan Fase 02

Fase 02 belum diimplementasikan. Sebelum mulai, pastikan persetujuan pengguna dan baca keputusan serta kriteria penerimaan di [PROJECT_SPEC.md](PROJECT_SPEC.md), [ARCHITECTURE.md](ARCHITECTURE.md), dan [ROADMAP.md](ROADMAP.md). Targetnya Linux x86_64 dengan Rust Stable dan Cargo Workspace yang ada; pertahankan modular monolith.

Configuration Engine yang direncanakan menggabungkan nilai per field dengan prioritas default aplikasi → TOML → environment variables → CLI. Environment variables yang ditetapkan: `RA_GENERAL_LOG_LEVEL` dan `RA_STORAGE_OUTPUT_DIRECTORY`. CLI hanya berlaku pada proses berjalan dan tidak menulis balik file.

File konfigurasi yang tidak tersedia memakai default. File yang tersedia tetapi TOML-nya rusak menghentikan aplikasi (STOP/FAIL-SAFE), menampilkan error konfigurasi yang jelas, mempertahankan file asli, dan tidak fallback atau memperbaikinya otomatis. Lokasi config mengikuti standar platform. Pada Linux/Termux, gunakan `XDG_CONFIG_HOME` hanya jika nilainya tidak kosong, berupa path absolut, dan valid menurut aturan path platform; jika tidak, gunakan `~/.config/ra-media-tools/config.toml`. Validitas serta perilaku path tetap harus diuji pada implementasi.

Path output yang direncanakan mendukung absolut, `~` di awal, dan relatif terhadap home directory. Resolusi tidak memakai shell expansion dan membaca konfigurasi tidak membuat direktori. `config init` harus tidak menimpa file, aman terhadap pembuatan bersamaan, serta tidak meninggalkan file parsial jika penulisan gagal.

Logging mendukung `error`, `warn`, `info`, `debug`, dan `trace`; default `warn`; output ke `stderr`; informasi sensitif tidak dicatat. Exit code membedakan sintaks/penggunaan CLI dari nilai konfigurasi invalid: `0` proses berhasil; `1` kesalahan aplikasi/sistem; `2` kesalahan sintaks/penggunaan CLI, misalnya argumen wajib tidak diberikan atau opsi tidak dikenal; `3` kesalahan konfigurasi, termasuk TOML rusak/tidak valid, nilai environment variable invalid, atau nilai konfigurasi dari argumen CLI invalid. Kesalahan sintaks/penggunaan berkode `2`; nilai konfigurasi yang gagal validasi berkode `3`. `doctor` wajib dan mengelompokkan pemeriksaan `Required`, `Optional`, serta `Feature-dependent`, tanpa false failure dari dependency opsional yang tidak diperlukan.

Serde, TOML, dan library direktori platform masih kandidat evaluasi. Jangan menambahkan dependency sebelum persetujuan implementasi; Tokio tidak otomatis diperlukan.

Sebelum fase dinyatakan selesai, verifikasi command tree dan exit code, prioritas serta validasi konfigurasi, perilaku aman file init, `config show`/`path`, diagnostics untuk dependency opsional, dan redaksi logging. Tambahkan unit/integration test untuk jalur sukses dan error, jalankan pemeriksaan CI, lalu sinkronkan dokumentasi. Command Fase 02 tetap target rencana sampai implementasi dan pengujiannya selesai.

## Keamanan implementasi

- Gunakan argumen process terpisah, jangan shell interpolation untuk input pengguna.
- Validasi URL/path, batasi timeout/retry, dan jangan log token/cookie.
- Jangan menimpa file; tangani benturan nama dengan aman.
- Verifikasi checksum sumber/model/binary sebelum pemakaian sesuai rancangan.
- Tinjau lisensi dependency, codec dan model sebelum bundling/distribusi.
- Laporkan dukungan format/platform hanya berdasarkan pengujian yang benar-benar selesai.

## Dokumentasi perintah terminal

Setiap panduan perintah harus mencakup tujuan, fungsi, parameter, contoh, persyaratan, kemungkinan error, dan tautan dokumentasi GitHub/dependency yang relevan. Repository resmi: [https://github.com/randomActivate/ra-media-tools](https://github.com/randomActivate/ra-media-tools). Untuk panduan kolaborasi GitHub, gunakan juga tautan GitHub Docs di [GITHUB_SETUP.md](GITHUB_SETUP.md). Perintah Cargo di atas dapat dijalankan pada workspace saat ini; rujukan Cargo/rustfmt/Clippy disertakan karena dokumentasi resmi perintah tersebut disediakan oleh proyek Rust.
