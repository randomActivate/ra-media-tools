//! Menyediakan executable terminal `ra` dan meneruskan operasi aplikasi ke crate core.

// Mengimpor konteks error untuk menjelaskan kegagalan inisialisasi logging.
use anyhow::Context;
// Mengimpor trait Clap untuk parsing dan pabrik bantuan dari definisi command yang sama.
use clap::{CommandFactory, Parser};
// Mengimpor parser command serta tipe subcommand yang didefinisikan terpisah.
use cli::{ArgumenCli, Perintah, PerintahConfig};
// Mengimpor ExitCode agar status proses aplikasi ditentukan secara eksplisit.
use std::process::ExitCode;
// Mengimpor EnvFilter agar tingkat log dapat dikonfigurasi lewat environment.
use tracing_subscriber::EnvFilter;

// Memisahkan definisi command dari entry point dan dispatch aplikasi.
mod cli;

/// Mengubah hasil aplikasi menjadi status proses tanpa mengubah exit code Clap.
fn main() -> ExitCode {
    // Menjalankan alur aplikasi; parser Clap sendiri menangani help dan error sintaks.
    match jalankan() {
        // Mengembalikan status sukses setelah command selesai.
        Ok(()) => ExitCode::SUCCESS,
        // Menampilkan error aplikasi ke stderr dan memakai kode kesalahan umum.
        Err(kesalahan) => {
            // Menampilkan konteks error tanpa mencetak argumen atau credential.
            eprintln!("Error: {kesalahan:#}");
            // Mempertahankan kode 1 untuk error aplikasi atau placeholder yang belum tersedia.
            ExitCode::from(1)
        }
    }
}

/// Menginisialisasi logging, mengurai command, lalu meneruskan dispatch.
fn jalankan() -> anyhow::Result<()> {
    // Menyiapkan logging sebelum operasi aplikasi tanpa merekam argumen CLI.
    inisialisasi_logging().context("Gagal menyiapkan logging aplikasi")?;

    // Mengurai argumen; Clap mengakhiri proses dengan kode 2 untuk kesalahan penggunaan.
    let argumen = ArgumenCli::parse();

    // Meneruskan command terurai ke dispatch yang menangani output terminal.
    jalankan_perintah(argumen)
}

/// Menjalankan command yang tersedia atau mengembalikan placeholder yang eksplisit.
fn jalankan_perintah(argumen: ArgumenCli) -> anyhow::Result<()> {
    // Memilih handler berdasarkan command yang telah divalidasi oleh Clap.
    match argumen.perintah {
        // Memformat versi melalui core lalu menampilkannya pada stdout.
        Some(Perintah::Versi) => {
            // Mengambil versi package CLI dari metadata compile-time Cargo.
            let versi = env!("CARGO_PKG_VERSION");
            // Meminta core memvalidasi serta memformat versi aplikasi.
            let keluaran = ra_core::format_versi(versi)?;
            // Menampilkan hasil command version kepada pengguna.
            println!("{keluaran}");
            // Menandakan bahwa handler versi selesai tanpa error.
            Ok(())
        }
        // Mengarahkan subcommand konfigurasi ke satu jalur placeholder bersama.
        Some(Perintah::Config { perintah }) => {
            // Mengubah varian enum menjadi nama command yang tampil pada pesan error.
            let nama_perintah = match perintah {
                // Menyediakan nama stabil untuk command `config show`.
                PerintahConfig::Show => "config show",
                // Menyediakan nama stabil untuk command `config path`.
                PerintahConfig::Path => "config path",
                // Menyediakan nama stabil untuk command `config validate`.
                PerintahConfig::Validate => "config validate",
                // Menyediakan nama stabil untuk command `config init`.
                PerintahConfig::Init => "config init",
            };

            // Mengembalikan error agar entry point menulis pesan ke stderr dan exit 1.
            Err(perintah_belum_tersedia(nama_perintah))
        }
        // Mendaftarkan doctor tanpa berpura-pura menjalankan system diagnostics.
        Some(Perintah::Doctor) => Err(perintah_belum_tersedia("doctor")),
        // Menampilkan bantuan bila executable dipanggil tanpa subcommand.
        None => {
            // Membuat command Clap dari definisi argumen yang sama dengan parser.
            let mut perintah_bantuan = ArgumenCli::command();
            // Menulis bantuan ke stdout dan meneruskan error I/O secara terstruktur.
            perintah_bantuan.print_help()?;
            // Mengakhiri bantuan dengan newline agar prompt terminal tetap rapi.
            println!();
            // Menandakan bahwa permintaan bantuan selesai dengan sukses.
            Ok(())
        }
    }
}

/// Membuat error placeholder yang menyebut command tanpa menghasilkan output sukses palsu.
fn perintah_belum_tersedia(nama_perintah: &str) -> anyhow::Error {
    // Menyusun pesan yang ditampilkan entry point dengan awalan `Error:` ke stderr.
    anyhow::anyhow!("perintah '{nama_perintah}' belum tersedia pada versi ini.")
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
