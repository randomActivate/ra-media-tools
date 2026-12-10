# Roadmap

Repository resmi: [https://github.com/randomActivate/ra-media-tools](https://github.com/randomActivate/ra-media-tools) (Public, branch utama `main`, remote `origin`). Fase 01 telah di-commit dan di-push. Belum ada release atau binary aplikasi.

Lisensi, model bisnis, signing key, dan detail kebijakan distribusi tetap TBD.

Roadmap ini hanya rencana. Setiap fase memerlukan persetujuan sebelum mulai; kriteria berikut adalah gerbang penerimaan, bukan klaim bahwa pekerjaan telah selesai. Pengujian dan dokumentasi tiap fase wajib mengikuti scope yang disepakati.

## Fase 01 — Project Foundation (selesai)

- **Tujuan:** menyiapkan workspace, aturan, dokumentasi, dan baseline kualitas.
- **Hasil:** workspace `ra-cli` + `ra-core`, Rust Stable, executable `ra`, Clap help/version, logging/error dasar, unit dan integration test, serta CI Linux.
- **Penerimaan:** `ra --help`, `ra --version`, dan `ra version` berfungsi; fitur media tidak diklaim; petunjuk developer tersedia.
- **Pengujian Linux x86_64:** `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `cargo build --workspace`, dan `cargo build --release` lulus.
- **Dokumentasi:** README, spec, architecture, development, dan roadmap diperbarui.
- **Batas:** belum ada fitur media, model AI, update manager, installer, atau release binary.

## Fase 02 — CLI Engine

- **Status:** Command Tree Fase 02.2 telah diimplementasikan dan diuji. Model/default konfigurasi Fase 02.3.1 tersedia di `ra-core`; `config show/path/validate/init` serta `doctor` masih placeholder dengan exit code `1`. Loader/merge Configuration Engine, logging lanjutan, error konfigurasi, dan diagnostics belum diimplementasikan.
- **Tujuan:** command tree, Configuration Engine, logging, error handling, dan system diagnostics.
- **Ruang lingkup:** command tree dan perilaku CLI; parsing/validasi TOML; prioritas konfigurasi; logging; error dan exit code; `ra doctor`; unit/integration test; dokumentasi dan integrasi CI.
- **Command tree target:** `ra --help`, `ra --version`, `ra version`, `ra config show`, `ra config path`, `ra config validate`, `ra config init`, dan `ra doctor`. Semuanya target fase, bukan klaim fitur tersedia.
- **Prioritas konfigurasi:** default aplikasi → file TOML → environment variables → argumen CLI. Merge dilakukan per field; sumber lebih tinggi mengganti field yang sama. Environment variables: `RA_GENERAL_LOG_LEVEL` dan `RA_STORAGE_OUTPUT_DIRECTORY`. Argumen CLI hanya berlaku untuk proses saat ini dan tidak mengubah file.
- **Opsi konfigurasi global:** `--log-level <LEVEL>` (nilai `error`, `warn`, `info`, `debug`, `trace`) dan `--output-directory <PATH>` dapat digunakan sebelum atau sesudah command pada command tree. Masing-masing menimpa field terkait hanya untuk proses saat ini, tidak menulis ke TOML, dan memiliki prioritas tertinggi. Path mengikuti aturan resolver; nilai invalid menghasilkan exit code `3`. Contoh: `ra --log-level debug doctor` dan `ra --output-directory "/media/data/RA Media Tools" config show`. Lihat [dokumentasi Clap `Arg::global`](https://docs.rs/clap/latest/clap/struct.Arg.html#method.global).
- **Validasi opsi CLI:** Clap menangani kesalahan sintaks/penggunaan, seperti opsi tidak dikenal atau argumen wajib yang tidak diberikan, dengan exit code `2`. Nilai `--log-level` dan `--output-directory` yang berhasil diparse tetapi invalid secara semantik menghasilkan exit code `3`. Validasi semantik dilakukan setelah parsing CLI agar tidak berbenturan dengan pemetaan exit code Clap.
- **Strict Configuration:** field atau section TOML yang tidak dikenal ditolak sebagai configuration error dengan exit code `3`; tidak ada silent fallback.
- **File konfigurasi:** file tidak ditemukan memakai default; TOML malformed atau nilai konfigurasi invalid menghentikan proses dengan kode `3`; permission denied atau I/O error lain saat membaca menghentikan proses dengan kode `1`. Tidak ada fallback diam-diam jika file ada tetapi gagal dibaca, dan file tidak diubah, dihapus, atau diperbaiki otomatis. Command normal yang membutuhkan config berhenti saat error. `config validate` tetap mendiagnosis malformed/nilai invalid (kode `3`) dan permission/I/O error (kode `1`). `doctor` tetap menjalankan pemeriksaan independen; config invalid berkode `3` dan diprioritaskan atas permission/I/O error berkode `1`.
- **Lokasi config:** ikuti standar OS. Pada Linux/Termux gunakan `XDG_CONFIG_HOME` hanya jika tidak kosong, berupa path absolut, dan valid menurut aturan path platform; jika tidak, gunakan fallback `~/.config/ra-media-tools/config.toml`. Windows `%APPDATA%\RA Media Tools\config.toml` dan macOS `~/Library/Application Support/RA Media Tools/config.toml` tetap seperti ditetapkan. Validasi lokasi dan perilakunya terhadap standar platform saat implementasi.
- **Resolusi path output:** path absolut harus valid; `~` diekspansi hanya di awal; path relatif diselesaikan terhadap home. Komponen `..` diperbolehkan sesuai semantik OS dan dinormalisasi konsisten; symlink mengikuti semantik OS. Path invalid menghasilkan kode `3`. Tanpa shell expansion, pembuatan folder saat read, atau perubahan/penghapusan target symlink. Normalisasi leksikal tidak menjamin keamanan symlink/race.
- **`config init`:** tidak menimpa file; membuat secara atomik; aman terhadap proses bersamaan; tidak meninggalkan file parsial; tidak menimpa target symlink secara tidak sengaja; dan memeriksa target dengan aman dari race. Linux/macOS memakai mode `0600`; Windows mengikuti ACL direktori pengguna. Gunakan mekanisme native sesuai OS, bukan asumsi teknik tunggal.
- **`config show`:** menampilkan konfigurasi efektif, sumber setiap nilai (`DEFAULT`, `TOML`, `ENVIRONMENT`, `CLI`), menyamarkan nilai sensitif, tidak membocorkan credential/token/cookie/secret, dan tidak mengubah file. Contoh:

  ```text
  General
    log_level: warn
    source: TOML

  Storage
    output_directory: ~/RA Media Tools
    source: DEFAULT
  ```
- **Logging dan exit code:** level `error`, `warn`, `info`, `debug`, `trace`; default `warn`; tulis ke `stderr` tanpa data sensitif. Kode: `0` proses berhasil; `1` kesalahan aplikasi/sistem; `2` kesalahan sintaks/penggunaan CLI (misalnya argumen wajib tidak diberikan atau opsi tidak dikenal); `3` kesalahan konfigurasi (termasuk TOML rusak/tidak valid, nilai environment variable tidak valid, atau nilai konfigurasi dari argumen CLI tidak valid). Kesalahan sintaks/penggunaan berkode `2`, sedangkan nilai konfigurasi yang gagal validasi berkode `3`.
- **Doctor:** wajib; kategori pemeriksaan `Required`, `Optional`, `Feature-dependent`; status `PASS` (berhasil), `WARN` (perhatian tanpa menggagalkan aplikasi), `FAIL` (pemeriksaan wajib gagal), `SKIP` (tidak relevan/fitur tidak aktif). Dependency optional yang tidak tersedia menghasilkan `WARN`; fitur tidak aktif menghasilkan `SKIP`. Kode `0` jika tidak ada pemeriksaan wajib gagal atau error pembacaan konfigurasi; `1` untuk pemeriksaan sistem wajib gagal atau permission/I/O error pembacaan config; `3` untuk konfigurasi malformed/invalid dan diprioritaskan atas kode `1`. Kesalahan sintaks/penggunaan CLI tetap `2`.
- **Dependency:** Serde 1.0.230 dengan derive telah dievaluasi dan digunakan untuk model (MSRV upstream kompatibel dengan Rust 1.85; lisensi MIT/Apache-2.0). TOML dan library direktori platform ditunda sampai loader/lokasi membutuhkannya. Tokio tidak otomatis diperlukan. Pertahankan modular monolith dan jangan pecah crate tanpa kebutuhan arsitektural jelas.
- **Tidak termasuk:** downloader, converter, compressor, AI Image Enhancer, batch processing, update manager, installer, dan GUI/TUI.
- **Target pertama:** Linux x86_64.
- **Kriteria penerimaan:** command tree konsisten; konfigurasi default tersedia; TOML terbaca/tervalidasi; merge per field dan prioritas benar; command normal mengikuti STOP/FAIL-SAFE; validate/doctor tetap mendiagnosis TOML rusak dengan kode `3`; `config init` atomik dan aman terhadap overwrite/race/symlink; `config show` efektif, memberi sumber, dan menyamarkan nilai sensitif; `config path` berfungsi; status/exit code doctor konsisten; dependency opsional tidak menyebabkan false failure; logging aman; tes/CI lulus; dokumentasi lengkap; final audit tanpa temuan penghalang.
- **Pengujian:** unit/integration test parsing, konfigurasi/prioritas, error/exit code, dan diagnostics; seluruh pemeriksaan workspace/CI harus lulus.
- **Risiko:** lokasi, validitas `XDG_CONFIG_HOME`, dan semantik path lintas OS harus divalidasi saat implementasi; dependency kandidat memerlukan evaluasi dan persetujuan sebelum ditambahkan.

## Fase 03 — Converter Engine

- **Tujuan:** pemrosesan konversi lokal melalui engine yang disetujui.
- **Ruang lingkup/tugas:** deteksi dependency, pemetaan format, subprocess aman, output collision-safe.
- **Penerimaan:** format yang dinyatakan didukung memiliki tes nyata, error jelas, sumber tetap utuh.
- **Pengujian:** fixture legal, validasi output, uji kegagalan dependency.
- **Dokumentasi:** matriks format/fitur serta kebutuhan engine.
- **Risiko/dependensi:** lisensi FFmpeg/codec dan variasi build.

## Fase 04 — Compression Engine

- **Tujuan:** kompresi dengan mode dan pelaporan hasil yang benar.
- **Ruang lingkup/tugas:** strategi per jenis file, mode lossless/lossy/smart, ukuran sebelum/sesudah.
- **Penerimaan:** tidak menghapus sumber; tidak mengklaim penghematan bila hasil tidak lebih kecil; validasi kualitas sesuai mode.
- **Pengujian:** file representatif, ukuran, integritas/quality checks.
- **Dokumentasi:** opsi mode, tradeoff, dan format teruji.
- **Risiko/dependensi:** metode yang efektif berbeda per codec/file.

## Fase 05 — Direct Downloader

- **Tujuan:** unduh HTTP/HTTPS langsung secara andal.
- **Ruang lingkup/tugas:** Range support detection, koneksi paralel adaptif/manual, resume, retry, queue/progress, merge segment, checksum/integrity.
- **Penerimaan:** fallback server tanpa Range benar; benturan aman; resume dan partial failure teruji.
- **Pengujian:** server lokal fixture dengan/tanpa Range, gangguan koneksi, file besar dan kecil.
- **Dokumentasi:** koneksi, batasan server, pemulihan, keamanan URL.
- **Risiko/dependensi:** server membatasi Range/koneksi; jangan janjikan kecepatan.

## Fase 06 — Platform Downloader

- **Tujuan:** adapter sumber media yang sah dengan engine teruji.
- **Ruang lingkup/tugas:** evaluasi yt-dlp, metadata/quality, playlist jika sah/didukung, pembatasan platform.
- **Penerimaan:** tidak melewati DRM/auth/paywall; sumber, versi, dan dukungan yang diuji dicatat.
- **Pengujian:** adapter dan sumber yang diizinkan, kegagalan/format berubah, dependency absent.
- **Dokumentasi:** batas penggunaan, sumber yang diuji, kebutuhan engine.
- **Risiko/dependensi:** perubahan upstream, syarat layanan, lisensi, ketersediaan jaringan.

## Fase 07 — AI Image Enhancement

- **Tujuan:** enhancement lokal dengan model dan lisensi yang jelas.
- **Ruang lingkup/tugas:** evaluasi ONNX Runtime/model, manajemen model/checksum, CPU fallback, GPU hanya setelah validasi.
- **Penerimaan:** model diperoleh dari sumber tepercaya, lisensi terdokumentasi, sumber gambar terlindungi, batas rekonstruksi dijelaskan.
- **Pengujian:** model/ukuran input representatif, CPU, memori, output dan kegagalan model.
- **Dokumentasi:** model, kebutuhan ruang/perangkat, keterbatasan AI.
- **Risiko/dependensi:** ukuran model, hardware, lisensi, hasil sintetis.

## Fase 08 — Batch Processing dan fitur lanjutan

- **Tujuan:** operasi multi-file, metadata, PDF, dan pengelolaan model/config yang lebih lengkap.
- **Ruang lingkup/tugas:** batch/resume, info, merge/split, pengelolaan output.
- **Penerimaan:** kegagalan per item dapat dipahami, data asli aman, status batch dapat dipulihkan.
- **Pengujian:** batch campuran, input invalid, benturan nama, recovery.
- **Dokumentasi:** perintah dan format teruji.
- **Risiko/dependensi:** engine eksternal, format dokumen, kebutuhan ruang.

## Fase 09 — Cross-platform Build dan Installer

- **Tujuan:** rilis build/install untuk target yang diprioritaskan.
- **Ruang lingkup/tugas:** Linux, Windows, macOS Intel/Apple Silicon; Termux dengan target Android/Bionic terpisah; packaging dan dependency strategy.
- **Penerimaan:** build dan smoke test per target, panduan install/uninstall/upgrade; tidak ada klaim target yang belum tervalidasi.
- **Pengujian:** CI per target; uji manual pada Termux dan perangkat yang sesuai.
- **Dokumentasi:** platform support dan installer.
- **Risiko/dependensi:** toolchain, native library, code signing, aturan distribusi.

## Fase 10 — Security Audit, Testing, dan Release 1.0

- **Tujuan:** kesiapan rilis yang dapat diaudit.
- **Ruang lingkup/tugas:** audit dependency/lisensi, threat review, update/rollback, release assets, checksum/signature.
- **Penerimaan:** seluruh kriteria release ditandatangani, isu kritis selesai, artefak dan instruksi verifikasi tersedia.
- **Pengujian:** test suite dan CI lengkap pada target yang diklaim, update/rollback end-to-end.
- **Dokumentasi:** changelog, security policy, release notes, platform matrix.
- **Sumber rilis yang direncanakan:** [GitHub Releases repository resmi](https://github.com/randomActivate/ra-media-tools/releases); belum ada release atau binary aplikasi yang dijanjikan.
- **Risiko/dependensi:** signing key, lisensi, detail kebijakan distribusi, dan kebijakan dukungan masih TBD.
