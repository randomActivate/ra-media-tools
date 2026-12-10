//! Menyediakan model konfigurasi dan nilai bawaan aplikasi.

// Mengimpor PathBuf agar direktori keluaran memakai representasi path lintas platform.
use std::path::PathBuf;

// Mengimpor derive Serde agar model dapat dipakai format konfigurasi pada tahap berikutnya.
use serde::{Deserialize, Serialize};

// Mengimpor thiserror untuk menyampaikan kegagalan validasi model secara terstruktur.
use thiserror::Error;

/// Menyimpan semua bagian konfigurasi aplikasi.
///
/// Nama Rust menggunakan bahasa Indonesia, sedangkan nama section serialisasi mengikuti
/// kontrak TOML yang telah disepakati (`general` dan `storage`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Konfigurasi {
    /// Menyimpan pengaturan umum aplikasi.
    #[serde(rename = "general")]
    pub umum: Umum,
    /// Menyimpan pengaturan lokasi penyimpanan keluaran.
    #[serde(rename = "storage")]
    pub penyimpanan: Penyimpanan,
}

/// Menyediakan nilai bawaan untuk seluruh bagian konfigurasi.
impl Default for Konfigurasi {
    fn default() -> Self {
        // Mengisi setiap section secara eksplisit agar default model terlihat dan teruji.
        Self {
            // Menggunakan nilai default bagian umum.
            umum: Umum::default(),
            // Menggunakan nilai default lokasi penyimpanan.
            penyimpanan: Penyimpanan::default(),
        }
    }
}

/// Menyimpan pengaturan umum aplikasi.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Umum {
    /// Menetapkan tingkat log terkontrol, bukan teks bebas.
    #[serde(rename = "log_level")]
    pub tingkat_log: TingkatLog,
}

/// Menyediakan nilai bawaan pengaturan umum.
impl Default for Umum {
    fn default() -> Self {
        // Memakai tingkat peringatan sesuai keputusan produk.
        Self {
            tingkat_log: TingkatLog::default(),
        }
    }
}

/// Menyimpan pengaturan direktori keluaran aplikasi.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Penyimpanan {
    /// Menyimpan path mentah sebelum diproses oleh resolver path.
    #[serde(rename = "output_directory")]
    pub direktori_output: PathBuf,
}

/// Menyediakan direktori keluaran bawaan yang disepakati.
impl Default for Penyimpanan {
    fn default() -> Self {
        // Mempertahankan bentuk `~` agar ekspansi hanya dilakukan oleh resolver tahap berikutnya.
        Self {
            direktori_output: PathBuf::from("~/RA Media Tools"),
        }
    }
}

/// Mewakili tingkat log yang diterima aplikasi.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TingkatLog {
    /// Mencatat hanya kejadian kegagalan.
    Error,
    /// Mencatat peringatan dan kegagalan.
    #[default]
    Warn,
    /// Mencatat informasi umum, peringatan, dan kegagalan.
    Info,
    /// Mencatat detail untuk diagnosis.
    Debug,
    /// Mencatat detail paling lengkap.
    Trace,
}

/// Menjelaskan kegagalan validasi dasar model konfigurasi.
#[derive(Clone, Debug, Error, PartialEq, Eq)]
pub enum KesalahanValidasiKonfigurasi {
    /// Menandai bahwa direktori keluaran tidak boleh kosong.
    #[error("Direktori output tidak boleh kosong.")]
    DirektoriOutputKosong,
}

/// Memvalidasi batas dasar model sebelum resolusi path platform dilakukan.
impl Konfigurasi {
    /// Memastikan nilai yang sudah dimodelkan memenuhi syarat dasar.
    pub fn validasi(&self) -> Result<(), KesalahanValidasiKonfigurasi> {
        // Menolak path kosong sebelum nilai diteruskan ke resolver atau operasi filesystem.
        if self.penyimpanan.direktori_output.as_os_str().is_empty() {
            // Mengembalikan kesalahan domain yang dapat dipetakan ke exit code konfigurasi.
            return Err(KesalahanValidasiKonfigurasi::DirektoriOutputKosong);
        }

        // Melaporkan model valid ketika seluruh pemeriksaan dasar lulus.
        Ok(())
    }
}

// Membatasi pengujian ke build test agar tidak menambah API produksi.
#[cfg(test)]
mod pengujian {
    // Mengimpor tipe model yang menjadi fokus pengujian unit.
    use super::{KesalahanValidasiKonfigurasi, Konfigurasi, Penyimpanan, TingkatLog, Umum};
    // Mengimpor deserializer Serde untuk menguji enum tanpa menambahkan format file.
    use serde::Deserialize;
    // Mengimpor PathBuf untuk membandingkan default path lintas platform.
    use std::path::PathBuf;

    /// Memastikan konfigurasi bawaan memuat seluruh default produk.
    #[test]
    fn konfigurasi_default_memuat_nilai_yang_disepakati() {
        // Membuat konfigurasi melalui implementasi Default publik.
        let konfigurasi = Konfigurasi::default();

        // Memastikan tingkat log bawaan adalah warn.
        assert_eq!(konfigurasi.umum.tingkat_log, TingkatLog::Warn);
        // Memastikan direktori default mempertahankan path yang ditetapkan.
        assert_eq!(
            konfigurasi.penyimpanan.direktori_output,
            PathBuf::from("~/RA Media Tools")
        );
        // Memastikan kombinasi nilai bawaan lolos validasi dasar.
        assert_eq!(konfigurasi.validasi(), Ok(()));
    }

    /// Memastikan bagian umum mempunyai default tingkat log yang konsisten.
    #[test]
    fn umum_default_memakai_tingkat_warn() {
        // Membuat bagian umum tanpa nilai eksplisit.
        let umum = Umum::default();

        // Membandingkan nilai dengan varian default enum yang terkontrol.
        assert_eq!(umum.tingkat_log, TingkatLog::Warn);
    }

    /// Memastikan bagian penyimpanan mempunyai direktori keluaran bawaan.
    #[test]
    fn penyimpanan_default_memakai_direktori_aplikasi() {
        // Membuat bagian penyimpanan tanpa nilai eksplisit.
        let penyimpanan = Penyimpanan::default();

        // Memastikan nilai cocok dengan contoh konfigurasi resmi.
        assert_eq!(
            penyimpanan.direktori_output,
            PathBuf::from("~/RA Media Tools")
        );
    }

    /// Memastikan setiap nama tingkat log menggunakan bentuk TOML lowercase.
    #[test]
    fn tingkat_log_dapat_dideserialisasi_dari_nama_resmi() {
        // Menyiapkan pasangan nama konfigurasi dan varian enum yang diharapkan.
        let pasangan = [
            ("error", TingkatLog::Error),
            ("warn", TingkatLog::Warn),
            ("info", TingkatLog::Info),
            ("debug", TingkatLog::Debug),
            ("trace", TingkatLog::Trace),
        ];

        // Memastikan semua nama tingkat log dikenal oleh representasi Serde.
        for (nama, tingkat) in pasangan {
            // Membuat deserializer string agar pengujian tidak membutuhkan TOML crate.
            let deserializer = serde::de::value::StringDeserializer::<serde::de::value::Error>::new(
                String::from(nama),
            );
            // Memastikan nama resmi menghasilkan varian enum yang sesuai.
            assert_eq!(TingkatLog::deserialize(deserializer), Ok(tingkat));
        }
    }

    /// Memastikan tingkat log di luar daftar resmi ditolak.
    #[test]
    fn tingkat_log_menolak_nilai_yang_tidak_dikenal() {
        // Membuat deserializer dengan nilai yang tidak terdaftar.
        let deserializer = serde::de::value::StringDeserializer::<serde::de::value::Error>::new(
            String::from("invalid"),
        );

        // Memastikan Serde menolak nilai sebelum menjadi bagian model.
        assert!(TingkatLog::deserialize(deserializer).is_err());
    }

    /// Memastikan path keluaran kosong tidak lolos validasi model.
    #[test]
    fn konfigurasi_menolak_direktori_output_kosong() {
        // Membuat model valid lalu mengganti path dengan nilai kosong.
        let konfigurasi = Konfigurasi {
            // Mempertahankan default bagian umum.
            umum: Umum::default(),
            // Menyimpan path kosong untuk menguji validasi.
            penyimpanan: Penyimpanan {
                direktori_output: PathBuf::new(),
            },
        };

        // Memastikan model menghasilkan error yang spesifik.
        assert_eq!(
            konfigurasi.validasi(),
            Err(KesalahanValidasiKonfigurasi::DirektoriOutputKosong)
        );
    }
}
