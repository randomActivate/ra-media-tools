//! Memverifikasi perilaku executable `ra` melalui proses terminal nyata.

// Mengimpor tipe hasil agar helper mengembalikan seluruh keluaran proses.
use std::process::{Command, Output};

/// Menjalankan binary Cargo dengan argumen yang diberikan dan menangkap kedua stream.
fn jalankan_ra(argumen: &[&str]) -> Output {
    // Memulai executable hasil build integrasi tanpa melalui shell.
    Command::new(env!("CARGO_BIN_EXE_ra"))
        // Meneruskan setiap argumen sebagai elemen terpisah untuk menghindari shell parsing.
        .args(argumen)
        // Menunggu proses dan menangkap stdout, stderr, serta exit code.
        .output()
        // Menghentikan test dengan pesan jelas bila executable tidak dapat dijalankan.
        .expect("binary CLI harus dapat dijalankan")
}

/// Memastikan command placeholder ditolak dengan pesan stderr yang menyebut namanya.
fn periksa_placeholder(argumen: &[&str], nama_perintah: &str) {
    // Menjalankan command sebenarnya untuk menguji parser dan dispatch bersama.
    let keluaran = jalankan_ra(argumen);

    // Memastikan fitur yang belum tersedia tidak dilaporkan sebagai sukses.
    assert_eq!(keluaran.status.code(), Some(1));
    // Memastikan placeholder tidak mengeluarkan hasil seolah operasi berhasil.
    assert!(keluaran.stdout.is_empty());

    // Mengubah stderr ke teks lossy agar assertion tetap aman untuk byte non-UTF-8.
    let keluaran_error = String::from_utf8_lossy(&keluaran.stderr);
    // Memastikan pesan secara jelas menyebut nama command yang belum tersedia.
    assert!(keluaran_error.contains(&format!("perintah '{nama_perintah}' belum tersedia")));
}

/// Memastikan bantuan flag menampilkan command tree yang terdaftar.
#[test]
fn bantuan_menampilkan_semua_kelompok_command() {
    // Meminta Clap menampilkan bantuan global.
    let keluaran = jalankan_ra(&["--help"]);

    // Memastikan bantuan keluar dengan status sukses.
    assert_eq!(keluaran.status.code(), Some(0));
    // Mengubah stdout untuk memeriksa daftar command tanpa mengikat format lengkap Clap.
    let keluaran_standar = String::from_utf8_lossy(&keluaran.stdout);
    // Memastikan deskripsi produk tetap ditampilkan.
    assert!(keluaran_standar.contains("RA Media Tools"));
    // Memastikan command version dan kelompok config serta doctor terdaftar.
    assert!(keluaran_standar.contains("version"));
    assert!(keluaran_standar.contains("config"));
    assert!(keluaran_standar.contains("doctor"));
}

/// Memastikan pemanggilan tanpa argumen mempertahankan perilaku bantuan sukses.
#[test]
fn tanpa_argumen_menampilkan_bantuan() {
    // Menjalankan CLI tanpa argumen.
    let keluaran = jalankan_ra(&[]);

    // Memastikan bantuan bukan error penggunaan.
    assert_eq!(keluaran.status.code(), Some(0));
    // Memastikan petunjuk pemakaian tampil pada stdout.
    assert!(String::from_utf8_lossy(&keluaran.stdout).contains("Usage:"));
}

/// Memastikan flag versi otomatis Clap menggunakan nama binary dan versi package.
#[test]
fn flag_versi_menampilkan_nama_dan_versi_package() {
    // Meminta Clap menampilkan versi binary.
    let keluaran = jalankan_ra(&["--version"]);

    // Memastikan permintaan versi berakhir dengan sukses.
    assert_eq!(keluaran.status.code(), Some(0));
    // Mengubah stdout untuk membandingkan kontrak versi.
    let keluaran_standar = String::from_utf8_lossy(&keluaran.stdout);
    // Memastikan nama binary dan versi berasal dari metadata Cargo.
    assert_eq!(
        keluaran_standar.trim(),
        format!("ra {}", env!("CARGO_PKG_VERSION"))
    );
}

/// Memastikan subcommand version menggunakan pemformatan dari crate core.
#[test]
fn subcommand_versi_menampilkan_nama_dan_versi_package() {
    // Menjalankan command version melalui binary yang diuji.
    let keluaran = jalankan_ra(&["version"]);

    // Memastikan handler versi menyelesaikan proses dengan sukses.
    assert_eq!(keluaran.status.code(), Some(0));
    // Mengubah stdout untuk membandingkan output resmi.
    let keluaran_standar = String::from_utf8_lossy(&keluaran.stdout);
    // Memastikan hasil memakai format yang diproduksi oleh core.
    assert_eq!(
        keluaran_standar.trim(),
        format!("ra {}", env!("CARGO_PKG_VERSION"))
    );
}

/// Memastikan setiap subcommand konfigurasi dikenali lalu memakai placeholder.
#[test]
fn command_konfigurasi_menghasilkan_placeholder() {
    // Menguji tiap jalur command dengan kontrak placeholder yang sama.
    periksa_placeholder(&["config", "show"], "config show");
    // Menguji jalur lokasi konfigurasi tanpa menghasilkan path palsu.
    periksa_placeholder(&["config", "path"], "config path");
    // Menguji jalur validasi tanpa mengklaim file sudah diperiksa.
    periksa_placeholder(&["config", "validate"], "config validate");
    // Menguji jalur inisialisasi tanpa membuat file konfigurasi.
    periksa_placeholder(&["config", "init"], "config init");
}

/// Memastikan doctor dikenali tetapi tidak mengarang hasil diagnostik.
#[test]
fn doctor_menghasilkan_placeholder() {
    // Menjalankan command doctor yang telah didaftarkan pada command tree.
    periksa_placeholder(&["doctor"], "doctor");
}

/// Memastikan opsi yang tidak dikenal tetap memakai exit code kesalahan Clap.
#[test]
fn opsi_tidak_dikenal_mengembalikan_exit_code_dua() {
    // Meminta CLI memproses opsi yang tidak terdaftar.
    let keluaran = jalankan_ra(&["--opsi-tidak-dikenal"]);

    // Mempertahankan kontrak Clap untuk kesalahan sintaks/penggunaan.
    assert_eq!(keluaran.status.code(), Some(2));
    // Memastikan pesan kesalahan penggunaan tersedia pada stderr.
    assert!(!keluaran.stderr.is_empty());
}

/// Memastikan subcommand yang tidak dikenal tetap memakai exit code Clap.
#[test]
fn subcommand_tidak_dikenal_mengembalikan_exit_code_dua() {
    // Meminta CLI memproses nama subcommand yang tidak terdaftar.
    let keluaran = jalankan_ra(&["subcommand-tidak-dikenal"]);

    // Mempertahankan kontrak Clap untuk subcommand yang tidak dikenali.
    assert_eq!(keluaran.status.code(), Some(2));
    // Memastikan pesan kesalahan penggunaan tersedia pada stderr.
    assert!(!keluaran.stderr.is_empty());
}
