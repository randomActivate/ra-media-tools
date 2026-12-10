//! Menyediakan operasi dasar aplikasi yang tidak bergantung pada antarmuka terminal.

// Mengekspos model konfigurasi tanpa membawa ketergantungan CLI ke dalam core.
pub mod konfigurasi;

// Mengimpor derive error agar kesalahan core memiliki representasi yang konsisten.
use thiserror::Error;

/// Menjelaskan kesalahan validasi pada informasi dasar aplikasi.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum KesalahanAplikasi {
    /// Menandai bahwa versi kosong tidak dapat ditampilkan kepada pengguna.
    #[error("Versi aplikasi tidak boleh kosong.")]
    VersiKosong,
}

/// Memformat versi executable dan merapikan whitespace di awal atau akhir input.
///
/// Nilai versi tidak dicatat pada log agar API ini aman dipakai pada konteks lebih luas.
#[tracing::instrument(skip(versi))]
pub fn format_versi(versi: &str) -> Result<String, KesalahanAplikasi> {
    // Menghapus whitespace tepi agar keluaran versi selalu konsisten.
    let versi_normal = versi.trim();

    // Menolak input kosong agar perintah version selalu menghasilkan informasi berguna.
    if versi_normal.is_empty() {
        // Mengembalikan error domain yang dapat diuji dan ditangani oleh pemanggil.
        return Err(KesalahanAplikasi::VersiKosong);
    }

    // Mencatat operasi tanpa merekam nilai input yang dapat berasal dari luar core.
    tracing::debug!("format versi aplikasi disiapkan");

    // Menghasilkan representasi versi yang menjadi kontrak output CLI.
    Ok(format!("ra {versi_normal}"))
}

// Membatasi pengujian unit ke konfigurasi test agar tidak masuk ke binary library.
#[cfg(test)]
mod pengujian {
    // Mengimpor fungsi dan error yang menjadi API publik crate ini.
    use super::{KesalahanAplikasi, format_versi};

    /// Memastikan versi valid diformat dengan nama executable yang resmi.
    #[test]
    fn format_versi_menghasilkan_nama_executable_dan_versi_normal() {
        // Memanggil fungsi core dengan versi semantik yang mewakili metadata Cargo.
        let hasil = format_versi("0.1.0");

        // Memastikan hasil cocok dengan format yang akan ditampilkan CLI.
        assert_eq!(hasil, Ok(String::from("ra 0.1.0")));
    }

    /// Memastikan versi kosong ditolak sebagai error domain yang spesifik.
    #[test]
    fn format_versi_menolak_input_kosong() {
        // Memanggil fungsi core dengan input kosong untuk menguji validasi.
        let hasil = format_versi(" ");

        // Memastikan pemanggil mendapat error bertipe, bukan keluaran yang menyesatkan.
        assert_eq!(hasil, Err(KesalahanAplikasi::VersiKosong));
    }

    /// Memastikan whitespace di awal dan akhir versi dihapus sebelum diformat.
    #[test]
    fn format_versi_menormalkan_whitespace_tepi() {
        // Memanggil fungsi core dengan whitespace yang mengapit versi valid.
        let hasil = format_versi("  0.1.0  ");

        // Memastikan whitespace tidak mengubah format keluaran CLI.
        assert_eq!(hasil, Ok(String::from("ra 0.1.0")));
    }
}
