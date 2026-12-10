# Pedoman Agen — RA Media Tools

## Identitas dan sumber kebenaran

RA Media Tools adalah CLI lintas platform berbahasa Rust dengan executable `ra`, milik Random Activated. Dokumen spesifikasi dan roadmap di `docs/` adalah sumber kebenaran produk. URL repository GitHub, lisensi, model bisnis, dan keputusan distribusi yang belum disetujui tetap TBD.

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
- Utamakan modular monolith dalam Cargo workspace monorepo. Jangan membuat microservices.
- Jangan menyebut fitur tersedia atau format didukung sebelum implementasi dan pengujian selesai.
- Jaga file sumber: jangan menimpanya atau menghapusnya otomatis. Hindari overwrite; gunakan nama tujuan baru saat terjadi benturan.
- Validasi input URL dan path; hindari command injection dengan argumen proses terpisah. Jangan menyimpan token dalam kode atau mencatat cookie/kredensial.
- Gunakan timeout dan retry yang aman, verifikasi integritas jika relevan, dan tangani file sementara agar recovery tidak rusak.
- Periksa lisensi dependency, konfigurasi FFmpeg/codec, dan model sebelum redistribusi. Jangan mengunduh atau membundel binary tanpa pemeriksaan asal, lisensi, dan checksum.
- Downloader tidak boleh melewati DRM, autentikasi, paywall, atau kontrol akses.
- AI berjalan lokal; jelaskan bahwa detail dapat direkonstruksi dan tidak dijamin benar. CPU fallback harus tersedia; GPU perlu diuji.
- Update hanya dari distribusi resmi Random Activated setelah URL dan aset rilis resmi dikonfirmasi; verifikasi checksum/tanda tangan jika tersedia dan rencanakan rollback.
- Jangan menginisialisasi Git, membuat repository, mengubah remote/auth, commit, push, atau mengunggah apa pun kecuali pengguna secara eksplisit menyetujuinya.
- Jangan mengambil keputusan lisensi, model bisnis, atau distribusi yang berstatus TBD tanpa persetujuan.

## Tahap dokumentasi awal

Tahap pertama hanya membangun fondasi dokumentasi. Jangan membuat source code, Cargo workspace/crate, memasang dependency, memasang/mengunduh engine atau model, menjalankan build, membuat repository, atau menginisialisasi Git. Berhenti setelah deliverable tahap yang disetujui selesai dan tunggu arahan pengguna.

## Dokumentasi terminal

Setiap prosedur/perintah terminal yang didokumentasikan harus menjelaskan tujuan, fungsi, parameter, contoh, persyaratan, kemungkinan error, dan tautan dokumentasi relevan. Gunakan URL placeholder yang jelas untuk repository sampai URL resminya dikonfirmasi.
