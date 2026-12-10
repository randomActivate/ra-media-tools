# Panduan Pengembangan

Panduan ini mencatat alur yang direncanakan. Pada tahap dokumentasi awal belum ada `Cargo.toml`, crate, source code, dependency, atau build yang dibuat.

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

## Perintah Rust (untuk workspace setelah dibuat)

Perintah berikut adalah contoh prosedur masa depan, bukan perintah yang dijalankan pada tahap ini.

| Tujuan | Perintah | Fungsi dan parameter | Persyaratan / kemungkinan error |
|---|---|---|---|
| Format kode | `cargo fmt --all -- --check` | Memeriksa format semua crate; `--check` tidak menulis perubahan. | Memerlukan toolchain Rust/Cargo; gagal bila format perlu diperbaiki. |
| Lint | `cargo clippy --workspace --all-targets -- -D warnings` | Menjalankan Clippy pada target workspace dan menjadikan warning sebagai error. | Memerlukan workspace/dependency terunduh; gagal pada warning atau dependency/build error. |
| Test | `cargo test --workspace` | Menjalankan tes seluruh workspace. | Memerlukan workspace; gagal bila compile atau tes gagal. |
| Build | `cargo build --workspace` | Membangun workspace untuk target host. | Hanya setelah fase implementasi disetujui; gagal bila toolchain/dependency tidak tersedia. |

Dokumentasi resmi: [Cargo](https://doc.rust-lang.org/cargo/), [rustfmt](https://github.com/rust-lang/rustfmt), [Clippy](https://doc.rust-lang.org/clippy/).

## Keamanan implementasi

- Gunakan argumen process terpisah, jangan shell interpolation untuk input pengguna.
- Validasi URL/path, batasi timeout/retry, dan jangan log token/cookie.
- Jangan menimpa file; tangani benturan nama dengan aman.
- Verifikasi checksum sumber/model/binary sebelum pemakaian sesuai rancangan.
- Tinjau lisensi dependency, codec dan model sebelum bundling/distribusi.
- Laporkan dukungan format/platform hanya berdasarkan pengujian yang benar-benar selesai.

## Dokumentasi perintah terminal

Setiap panduan perintah harus mencakup tujuan, fungsi, parameter, contoh, persyaratan, kemungkinan error, dan tautan dokumentasi GitHub/dependency yang relevan. URL repository menggunakan `<URL_REPOSITORY_GITHUB_RESMI_TBD>` sampai dikonfirmasi.
