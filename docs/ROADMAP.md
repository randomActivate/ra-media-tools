# Roadmap

Repository resmi: [https://github.com/randomActivate/ra-media-tools](https://github.com/randomActivate/ra-media-tools) (Public, branch utama `main`, remote `origin`). Remote `main` memuat dokumentasi awal. Implementasi Fase 01 di workspace lokal telah diverifikasi dan menunggu review; belum ada release binary.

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

- **Tujuan:** fondasi command tree, konfigurasi, logging, error, dan `doctor`.
- **Ruang lingkup/tugas:** Clap/Tokio bila sesuai, config TOML, tracing, diagnostik sistem dan pesan dependency.
- **Penerimaan:** perintah dasar memberi bantuan/error konsisten; config tervalidasi dan tidak membocorkan rahasia.
- **Pengujian:** unit/integrasi untuk parsing, config, error, dan doctor pada Linux x86_64.
- **Dokumentasi:** referensi perintah dan konfigurasi.
- **Risiko/dependensi:** perilaku path dan dependency lintas OS.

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
