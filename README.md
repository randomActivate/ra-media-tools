# RA Media Tools

RA Media Tools adalah fondasi CLI Rust lintas platform milik Random Activated. Repository resmi: [randomActivate/ra-media-tools](https://github.com/randomActivate/ra-media-tools) (Public, branch utama `main`). Aplikasi dirancang untuk pemrosesan media secara lokal.

> Status: Fase 01 menyediakan executable `ra`, bantuan, dan informasi versi. Command tree Fase 02.2 mendaftarkan `config` dan `doctor`, tetapi command tersebut masih placeholder; Configuration Engine dan System Diagnostics belum diimplementasikan. Fitur media juga belum diimplementasikan.

## Persyaratan pengembangan

- Rust Stable dan Cargo melalui [panduan instalasi resmi Rust](https://www.rust-lang.org/tools/install).
- Git untuk clone repository.

Clone project:

```sh
git clone https://github.com/randomActivate/ra-media-tools.git
cd ra-media-tools
```

Tujuan perintah ini adalah mengambil source repository Public dan masuk ke direktori kerja. Perlu Git dan koneksi ke GitHub; kemungkinan gagal bila koneksi terputus, URL tidak tersedia, atau folder tujuan sudah ada. Lihat [dokumentasi GitHub tentang clone repository](https://docs.github.com/en/repositories/creating-and-managing-repositories/cloning-a-repository) dan [`git clone`](https://git-scm.com/docs/git-clone).

## Build dan pemeriksaan

Jalankan dari root repository:

```sh
cargo build --workspace
cargo test --workspace
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo build --release
```

Perintah tersebut membangun workspace, menjalankan unit/integration test, memeriksa format tanpa mengubah file, menjalankan Clippy tanpa warning, dan membangun executable release. Prasyaratnya Rust Stable dan koneksi registry saat dependency belum tersedia di cache. Perintah dapat gagal bila toolchain/dependency tidak tersedia atau pemeriksaan menemukan error. Rujuk [Cargo build](https://doc.rust-lang.org/cargo/commands/cargo-build.html), [Cargo test](https://doc.rust-lang.org/cargo/commands/cargo-test.html), [Cargo fmt](https://github.com/rust-lang/rustfmt), dan [Clippy](https://doc.rust-lang.org/clippy/).

## Menjalankan CLI

```sh
cargo run -p ra-cli -- --help
cargo run -p ra-cli -- --version
cargo run -p ra-cli -- version
```

Perintah ini menjalankan bantuan, versi dari flag Clap, dan subcommand versi melalui crate core. Memerlukan workspace yang berhasil dibangun; kemungkinan gagal bila kompilasi atau dependency gagal. Lihat [Cargo run](https://doc.rust-lang.org/cargo/commands/cargo-run.html) dan repository [RA Media Tools](https://github.com/randomActivate/ra-media-tools).

Build release menghasilkan binary bernama `ra` di `target/release/ra` pada Linux. Dukungan packaging dan lokasi binary OS lain belum ditetapkan.

## Struktur awal

- `apps/ra-cli`: definisi command Clap di `src/cli.rs`, dispatch, dan antarmuka terminal.
- `crates/ra-core`: operasi dasar aplikasi dan error domain.
- `docs/`: spesifikasi, arsitektur, roadmap, dan panduan pengembangan.
- `.github/workflows/ci.yml`: format, lint, test, dan build Linux pada GitHub Actions.

Belum ada file LICENSE. Lisensi, model bisnis, signing key, dan detail distribusi tetap TBD. Informasi kontribusi dan GitHub tersedia di [docs/GITHUB_SETUP.md](docs/GITHUB_SETUP.md).
