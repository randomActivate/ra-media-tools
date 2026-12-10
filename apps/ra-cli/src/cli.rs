//! Mendefinisikan parser dan pohon command terminal `ra` menggunakan Clap.

// Mengimpor derive Clap untuk membangun parser dan subcommand dari tipe Rust.
use clap::{Parser, Subcommand};

/// Menampung argumen tingkat atas yang diterima oleh executable `ra`.
#[derive(Debug, Parser)]
#[command(
    name = "ra",
    version,
    about = "RA Media Tools — pemrosesan media lokal"
)]
pub(crate) struct ArgumenCli {
    /// Menyimpan command pilihan; nilai kosong dipakai untuk menampilkan bantuan.
    #[command(subcommand)]
    pub(crate) perintah: Option<Perintah>,
}

/// Mendaftarkan semua command yang menjadi target Command Tree Fase 02.2.
#[derive(Debug, Subcommand)]
pub(crate) enum Perintah {
    /// Menampilkan nama executable dan versi aplikasi.
    #[command(name = "version")]
    Versi,
    /// Mengelompokkan command yang kelak membaca atau mengelola konfigurasi.
    Config {
        /// Memilih operasi konfigurasi yang diminta pengguna.
        #[command(subcommand)]
        perintah: PerintahConfig,
    },
    /// Memeriksa kondisi sistem setelah diagnostics diimplementasikan.
    Doctor,
}

/// Mendaftarkan operasi konfigurasi tanpa menjalankan Configuration Engine.
#[derive(Debug, Subcommand)]
pub(crate) enum PerintahConfig {
    /// Menampilkan konfigurasi efektif setelah engine tersedia.
    Show,
    /// Menampilkan lokasi konfigurasi setelah resolver tersedia.
    Path,
    /// Memvalidasi file konfigurasi setelah validator tersedia.
    Validate,
    /// Membuat file konfigurasi setelah penulisan aman tersedia.
    Init,
}
