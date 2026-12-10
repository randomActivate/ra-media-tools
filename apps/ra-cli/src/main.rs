//! Menyediakan executable terminal `ra` dan meneruskan operasi aplikasi ke crate core.

// Mengimpor konteks error untuk menambah pesan aman pada kegagalan inisialisasi.
use anyhow::Context;
// Mengimpor trait dan derive Clap untuk membuat parser serta bantuan CLI.
use clap::{CommandFactory, Parser, Subcommand};
// Mengimpor EnvFilter agar tingkat log dapat dikonfigurasi lewat environment.
use tracing_subscriber::EnvFilter;

/// Menyimpan argumen yang diterima oleh executable RA Media Tools.
#[derive(Debug, Parser)]
#[command(
    name = "ra",
    version,
    about = "RA Media Tools — pemrosesan media lokal"
)]
struct ArgumenCli {
    /// Menyimpan subcommand yang didukung pada fondasi awal.
    #[command(subcommand)]
    perintah: Option<Perintah>,
}

/// Mendaftarkan perintah yang telah benar-benar diimplementasikan pada Fase 01.
#[derive(Debug, Subcommand)]
enum Perintah {
    /// Menampilkan nama executable dan versi yang sedang dijalankan.
    #[command(name = "version")]
    Versi,
}

/// Menjalankan CLI dan meneruskan error tak terduga ke pelaporan standar aplikasi.
fn main() -> anyhow::Result<()> {
    // Menyiapkan logging sebelum parsing tanpa merekam argumen atau credential.
    inisialisasi_logging().context("Gagal menyiapkan logging aplikasi")?;

    // Mengurai argumen pengguna menggunakan definisi Clap yang terdokumentasi.
    let argumen = ArgumenCli::parse();

    // Menangani hanya perintah yang tersedia dan tidak membuat command fitur kosong.
    match argumen.perintah {
        // Memformat versi melalui core lalu menampilkannya pada stdout.
        Some(Perintah::Versi) => {
            // Mengambil versi package CLI dari metadata compile-time Cargo.
            let versi = env!("CARGO_PKG_VERSION");
            // Meminta core memvalidasi serta memformat versi aplikasi.
            let keluaran = ra_core::format_versi(versi)?;
            // Menampilkan hasil perintah version kepada pengguna.
            println!("{keluaran}");
        }
        // Menampilkan bantuan jika executable dipanggil tanpa subcommand.
        None => {
            // Membuat command Clap dari definisi argumen yang sama.
            let mut perintah_bantuan = ArgumenCli::command();
            // Menulis bantuan ke stdout dan meneruskan error I/O secara terstruktur.
            perintah_bantuan.print_help()?;
            // Mengakhiri bantuan dengan newline agar prompt terminal tetap rapi.
            println!();
        }
    }

    // Menandakan bahwa alur perintah selesai tanpa error.
    Ok(())
}

/// Menginisialisasi subscriber logging dengan filter aman sebagai nilai bawaan.
fn inisialisasi_logging() -> anyhow::Result<()> {
    // Menghormati RUST_LOG yang valid dan memakai warning bila nilainya tidak valid.
    let penyaring_log =
        EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("warn"));

    // Mengirim log ke stderr tanpa menambahkan argumen CLI atau data credential.
    tracing_subscriber::fmt()
        .with_env_filter(penyaring_log)
        .with_writer(std::io::stderr)
        .try_init()
        // Menyederhanakan error init agar rincian internal subscriber tidak bocor.
        .map_err(|_| anyhow::anyhow!("Subscriber logging tidak dapat diinisialisasi"))
}
