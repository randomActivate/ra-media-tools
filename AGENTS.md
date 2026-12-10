# Pedoman Agen — RA Media Tools

## Identitas dan sumber kebenaran

RA Media Tools adalah CLI lintas platform berbahasa Rust dengan executable `ra`, milik Random Activated. Repository resmi adalah [randomActivate/ra-media-tools](https://github.com/randomActivate/ra-media-tools), Public, branch utama `main`, dengan remote lokal `origin`. Dokumen spesifikasi dan roadmap di `docs/` adalah sumber kebenaran produk. Lisensi, model bisnis, signing key, dan detail keputusan distribusi yang belum disetujui tetap TBD.

## Sebelum mengerjakan tugas

1. Baca `AGENTS.md` ini.
2. Baca bagian relevan di `docs/PROJECT_SPEC.md`, `docs/ROADMAP.md`, `docs/ARCHITECTURE.md`, `docs/DEVELOPMENT.md`, dan `docs/GITHUB_SETUP.md`.
3. Periksa kondisi repository, berkas yang sudah ada, dan perubahan lokal.
4. Tentukan fase dan ruang lingkup yang telah disetujui pengguna.
5. Kerjakan hanya ruang lingkup tersebut. Jangan lanjut ke fase berikutnya tanpa persetujuan.
6. Jalankan pemeriksaan atau pengujian relevan jika diminta atau menjadi bagian tugas yang disetujui. Jangan mengarang hasil.
7. Perbarui dokumentasi yang terdampak.
8. Laporkan berkas yang berubah, pemeriksaan yang dijalankan beserta hasil, dan risiko/pekerjaan tersisa.

## Aturan kerja

- Gunakan Rust Stable dan konvensi idiomatis Rust, termasuk `snake_case` untuk fungsi dan variabel.
- Utamakan bahasa Indonesia untuk identifier internal, parameter, field, konstanta, modul internal, komentar, dan dokumentasi kode; nama crate/API/identifier eksternal mengikuti konvensi ekosistem Rust.
- Komentari setiap baris logika Rust dengan komentar bahasa Indonesia yang menjelaskan tujuan/alasan; satu komentar blok boleh menjelaskan deklarasi atau boilerplate terkait. Dokumentasikan modul, fungsi, struct, dan enum penting.
- Utamakan modular monolith dalam Cargo workspace monorepo. Jangan membuat microservices.
- Jangan menyebut fitur tersedia atau format didukung sebelum implementasi dan pengujian selesai.
- Jaga file sumber: jangan menimpanya atau menghapusnya otomatis. Hindari overwrite; gunakan nama tujuan baru saat terjadi benturan.
- Validasi input URL dan path; hindari command injection dengan argumen proses terpisah. Jangan menyimpan token dalam kode atau mencatat cookie/kredensial.
- Gunakan timeout dan retry yang aman, verifikasi integritas jika relevan, dan tangani file sementara agar recovery tidak rusak.
- Periksa lisensi dependency, konfigurasi FFmpeg/codec, dan model sebelum redistribusi. Jangan mengunduh atau membundel binary tanpa pemeriksaan asal, lisensi, dan checksum.
- Downloader tidak boleh melewati DRM, autentikasi, paywall, atau kontrol akses.
- AI berjalan lokal; jelaskan bahwa detail dapat direkonstruksi dan tidak dijamin benar. CPU fallback harus tersedia; GPU perlu diuji.
- Update direncanakan mengambil informasi rilis dari [GitHub Releases resmi](https://github.com/randomActivate/ra-media-tools/releases). URL repository sudah dikonfirmasi, tetapi belum ada implementasi, release, atau binary yang dinyatakan tersedia. Signing key serta detail distribusi tetap TBD; verifikasi checksum/tanda tangan dan rollback harus dirancang sebelum implementasi.
- Jangan menginisialisasi Git, membuat repository, mengubah remote/auth, commit, push, atau mengunggah apa pun kecuali pengguna secara eksplisit menyetujuinya.
- Jangan mengambil keputusan lisensi, model bisnis, atau distribusi yang berstatus TBD tanpa persetujuan.

## Status fondasi

Fondasi dokumentasi, integrasi repository, dan Fase 01 — Project Foundation sudah selesai serta diverifikasi. Jangan memulai fase berikutnya sebelum pengguna menyetujuinya.

## Dokumentasi terminal

Setiap prosedur/perintah terminal yang didokumentasikan harus menjelaskan tujuan, fungsi, parameter, contoh, persyaratan, kemungkinan error, dan tautan dokumentasi GitHub atau dependency yang relevan. Gunakan URL resmi `https://github.com/randomActivate/ra-media-tools`; jangan menggantinya dengan placeholder.
