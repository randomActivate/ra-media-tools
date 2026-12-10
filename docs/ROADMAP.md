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

- **Status:** persiapan dokumentasi; implementasi belum dimulai dan memerlukan persetujuan pengguna.
- **Tujuan:** command tree, Configuration Engine, logging, error handling, dan system diagnostics.
- **Ruang lingkup:** command tree dan perilaku CLI; parsing/validasi TOML; prioritas konfigurasi; logging; error dan exit code; `ra doctor`; unit/integration test; dokumentasi dan integrasi CI.
- **Command tree target:** `ra --help`, `ra --version`, `ra version`, `ra config show`, `ra config path`, `ra config validate`, `ra config init`, dan `ra doctor`. Semuanya target fase, bukan klaim fitur tersedia.
- **Prioritas konfigurasi:** default aplikasi → file TOML → environment variables → argumen CLI. Merge dilakukan per field; sumber lebih tinggi mengganti field yang sama. Environment variables: `RA_GENERAL_LOG_LEVEL` dan `RA_STORAGE_OUTPUT_DIRECTORY`. Argumen CLI hanya berlaku untuk proses saat ini dan tidak mengubah file.
- **File konfigurasi:** bila tidak tersedia, gunakan default. Bila tersedia tetapi TOML rusak/tidak valid, STOP/FAIL-SAFE: hentikan proses dengan pesan jelas, pertahankan file asli, tanpa fallback default atau perbaikan/penimpaan otomatis.
- **Lokasi config:** ikuti standar OS. Pada Linux/Termux gunakan `XDG_CONFIG_HOME` hanya jika tidak kosong, berupa path absolut, dan valid menurut aturan path platform; jika tidak, gunakan fallback `~/.config/ra-media-tools/config.toml`. Windows `%APPDATA%\RA Media Tools\config.toml` dan macOS `~/Library/Application Support/RA Media Tools/config.toml` tetap seperti ditetapkan. Validasi lokasi dan perilakunya terhadap standar platform saat implementasi.
- **Resolusi path output:** dukung path absolut, `~` di awal path, dan path relatif terhadap home directory. Jangan memakai shell expansion dan jangan membuat folder diam-diam saat membaca konfigurasi.
- **`config init`:** tidak boleh menimpa file, aman terhadap proses pembuatan bersamaan, dan tidak meninggalkan file parsial jika penulisan gagal.
- **Logging dan exit code:** level `error`, `warn`, `info`, `debug`, `trace`; default `warn`; tulis ke `stderr` tanpa data sensitif. Kode: `0` proses berhasil; `1` kesalahan aplikasi/sistem; `2` kesalahan sintaks/penggunaan CLI (misalnya argumen wajib tidak diberikan atau opsi tidak dikenal); `3` kesalahan konfigurasi (termasuk TOML rusak/tidak valid, nilai environment variable tidak valid, atau nilai konfigurasi dari argumen CLI tidak valid). Kesalahan sintaks/penggunaan berkode `2`, sedangkan nilai konfigurasi yang gagal validasi berkode `3`.
- **Doctor:** wajib; klasifikasi pemeriksaan `Required`, `Optional`, `Feature-dependent`. Dependency optional yang tidak dibutuhkan tidak boleh menyebabkan false failure.
- **Dependency kandidat:** Serde, TOML, dan library direktori platform masih harus dievaluasi; jangan menambah dependency sebelum persetujuan implementasi. Tokio tidak otomatis diperlukan. Pertahankan modular monolith dan jangan pecah crate tanpa kebutuhan arsitektural jelas.
- **Tidak termasuk:** downloader, converter, compressor, AI Image Enhancer, batch processing, update manager, installer, dan GUI/TUI.
- **Target pertama:** Linux x86_64.
- **Kriteria penerimaan:** command tree konsisten; konfigurasi default tersedia; TOML terbaca dan tervalidasi; merge per field dan prioritas benar; file rusak mengikuti STOP/FAIL-SAFE; `config init` aman; `config show`/`path` berfungsi; `doctor` memeriksa kondisi sistem; dependency opsional tidak menyebabkan false failure; logging tidak membocorkan data sensitif; exit code sesuai pemetaan; tes dan CI lulus; dokumentasi lengkap; final audit tanpa temuan penghalang.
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
