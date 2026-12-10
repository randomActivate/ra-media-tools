//! Memverifikasi perilaku executable `ra` melalui proses terminal nyata.

// Mengimpor Command untuk menjalankan binary yang dibangun oleh Cargo.
use std::process::Command;

/// Memastikan bantuan menampilkan nama produk dan command version yang tersedia.
#[test]
fn bantuan_menampilkan_produk_dan_subcommand_versi() {
    // Menjalankan binary asli dengan flag bantuan.
    let keluaran = Command::new(env!("CARGO_BIN_EXE_ra"))
        // Meminta Clap menampilkan bantuan terminal.
        .arg("--help")
        // Menunggu proses dan menangkap stdout/stderr untuk assertion.
        .output()
        // Menghentikan test dengan pesan aman jika proses tidak dapat dijalankan.
        .expect("binary CLI harus dapat dijalankan");

    // Memastikan permintaan bantuan berakhir dengan status sukses.
    assert!(keluaran.status.success());

    // Mengubah stdout menjadi teks lossy agar assertion tidak panic pada UTF-8 invalid.
    let keluaran_standar = String::from_utf8_lossy(&keluaran.stdout);

    // Memastikan deskripsi aplikasi terlihat pada bantuan.
    assert!(keluaran_standar.contains("RA Media Tools"));
    // Memastikan subcommand yang tersedia ditampilkan oleh Clap.
    assert!(keluaran_standar.contains("version"));
}

/// Memastikan flag versi otomatis Clap menggunakan nama executable `ra`.
#[test]
fn flag_versi_menampilkan_nama_dan_versi_package() {
    // Menjalankan binary asli dengan flag versi yang disediakan Clap.
    let keluaran = Command::new(env!("CARGO_BIN_EXE_ra"))
        // Meminta Clap mengeluarkan versi package.
        .arg("--version")
        // Menangkap hasil proses agar perilaku terminal dapat diverifikasi.
        .output()
        // Memberi error test yang jelas jika binary tidak dapat dijalankan.
        .expect("binary CLI harus dapat dijalankan");

    // Memastikan perintah berakhir dengan sukses.
    assert!(keluaran.status.success());

    // Mengubah stdout ke teks untuk dibandingkan dengan output versi yang diharapkan.
    let keluaran_standar = String::from_utf8_lossy(&keluaran.stdout);

    // Memastikan nama binary dan versi sama dengan metadata package.
    assert_eq!(
        keluaran_standar.trim(),
        format!("ra {}", env!("CARGO_PKG_VERSION"))
    );
}

/// Memastikan subcommand `version` berjalan melalui crate core.
#[test]
fn subcommand_versi_menampilkan_nama_dan_versi_package() {
    // Menjalankan binary asli dengan subcommand yang didokumentasikan.
    let keluaran = Command::new(env!("CARGO_BIN_EXE_ra"))
        // Memilih subcommand version yang telah diimplementasikan.
        .arg("version")
        // Menangkap hasil proses untuk memeriksa kontrak output.
        .output()
        // Menyatakan kegagalan yang jelas bila proses tidak dapat dimulai.
        .expect("binary CLI harus dapat dijalankan");

    // Memastikan subcommand mengembalikan exit code sukses.
    assert!(keluaran.status.success());

    // Mengubah stdout menjadi teks untuk assertion.
    let keluaran_standar = String::from_utf8_lossy(&keluaran.stdout);

    // Memastikan core menghasilkan format versi resmi.
    assert_eq!(
        keluaran_standar.trim(),
        format!("ra {}", env!("CARGO_PKG_VERSION"))
    );
}

/// Memastikan pemanggilan tanpa subcommand menampilkan bantuan dasar.
#[test]
fn tanpa_subcommand_menampilkan_bantuan() {
    // Menjalankan binary tanpa argumen untuk memeriksa perilaku awal CLI.
    let keluaran = Command::new(env!("CARGO_BIN_EXE_ra"))
        // Menangkap bantuan yang ditulis oleh aplikasi.
        .output()
        // Menyatakan kegagalan yang jelas bila binary tidak dapat dijalankan.
        .expect("binary CLI harus dapat dijalankan");

    // Memastikan pemanggilan dasar dianggap sukses.
    assert!(keluaran.status.success());

    // Mengubah stdout menjadi teks sebelum memeriksa isi bantuan.
    let keluaran_standar = String::from_utf8_lossy(&keluaran.stdout);

    // Memastikan pemanggil mendapat petunjuk yang dapat digunakan.
    assert!(keluaran_standar.contains("Usage:"));
}

/// Memastikan argumen yang tidak dikenal menggunakan exit code error Clap.
#[test]
fn argumen_tidak_dikenal_mengembalikan_exit_code_dua() {
    // Menjalankan CLI dengan opsi yang tidak terdaftar.
    let keluaran = Command::new(env!("CARGO_BIN_EXE_ra"))
        // Memberikan argumen invalid untuk memeriksa kontrak exit code.
        .arg("--argumen-tidak-dikenal")
        // Menangkap status proses dan pesan error tanpa menulis file.
        .output()
        // Menyatakan kegagalan test dengan pesan yang aman bila proses tak berjalan.
        .expect("binary CLI harus dapat dijalankan");

    // Memastikan Clap memakai exit code 2 untuk argumen invalid.
    assert_eq!(keluaran.status.code(), Some(2));
}

/// Memastikan subcommand yang tidak dikenal menggunakan exit code error Clap.
#[test]
fn subcommand_tidak_dikenal_mengembalikan_exit_code_dua() {
    // Menjalankan CLI dengan nama subcommand yang tidak didaftarkan.
    let keluaran = Command::new(env!("CARGO_BIN_EXE_ra"))
        // Memberikan subcommand invalid untuk memeriksa kontrak exit code.
        .arg("subcommand-tidak-dikenal")
        // Menangkap status proses dan pesan error tanpa menulis file.
        .output()
        // Menyatakan kegagalan test dengan pesan yang aman bila proses tak berjalan.
        .expect("binary CLI harus dapat dijalankan");

    // Memastikan Clap memakai exit code 2 untuk subcommand invalid.
    assert_eq!(keluaran.status.code(), Some(2));
}
