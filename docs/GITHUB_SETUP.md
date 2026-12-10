# Git dan GitHub Setup

## Repository resmi

- **Pemilik:** `randomActivate`
- **Nama:** `ra-media-tools`
- **URL:** https://github.com/randomActivate/ra-media-tools
- **Visibilitas yang diminta:** Public
- **Deskripsi:** A cross-platform Rust CLI for downloading, converting, compressing, and enhancing media files.
- **Distribusi resmi aplikasi:** GitHub Releases

Public repository dapat dilihat, di-clone, dan diunduh semua pengguna GitHub. Hak push tetap memerlukan akses owner/kolaborator; kontribusi pengguna lain dapat diajukan melalui Pull Request. Visibility tidak menetapkan lisensi. **Lisensi, model bisnis, signing key, dan detail kebijakan distribusi tetap TBD. Jangan menambahkan LICENSE sebelum keputusan.** Belum ada release atau binary aplikasi yang diklaim tersedia.

## Status integrasi

Repository https://github.com/randomActivate/ra-media-tools telah dibuat sebagai Public. Branch utama lokal `main` melacak `origin/main`; remote memuat dokumentasi awal. Implementasi Fase 01 yang sedang ditinjau masih lokal dan belum di-commit atau di-push. Belum ada GitHub Release atau binary aplikasi yang dipublikasikan. Pada integrasi awal, Git `2.47.3` dan GitHub CLI `2.46.0` digunakan dan akun `randomActivate` diverifikasi.

## Prasyarat dan autentikasi

Perintah `gh auth login` membuka alur login interaktif melalui browser.

- **Tujuan/fungsi:** mengautentikasi GitHub CLI ke GitHub.com dan menyiapkan Git protocol.
- **Parameter/contoh:** `gh auth login -h github.com`; pilih HTTPS dan Login with a web browser, lalu selesaikan persetujuan di browser.
- **Persyaratan:** GitHub CLI, koneksi ke GitHub, akses browser.
- **Kemungkinan error:** token/session tidak valid, jaringan terblokir, device flow gagal, atau izin akun tidak memadai. Periksa dengan [`gh auth status`](https://cli.github.com/manual/gh_auth_status) dan pastikan akun yang aktif benar.
- **Dokumentasi resmi:** [gh auth login](https://cli.github.com/manual/gh_auth_login), [Authenticating with GitHub CLI](https://docs.github.com/en/github-cli/github-cli/authenticating-with-github-cli).

Jangan memakai `--show-token`, menyalin token ke log, atau mengirim token/password lewat chat. Jika GitHub CLI belum tersedia, ikuti [instruksi instalasi resmi](https://github.com/cli/cli/blob/trunk/docs/install_linux.md).

## Clone

```sh
git clone https://github.com/randomActivate/ra-media-tools.git
cd ra-media-tools
```

- **Tujuan/fungsi:** membuat salinan repository dan masuk ke direktori hasil clone.
- **Parameter:** URL repository resmi.
- **Persyaratan:** Git dan akses jaringan; repository Public dapat di-clone tanpa hak push.
- **Kemungkinan error:** URL tidak ditemukan, koneksi gagal, atau folder tujuan sudah ada.
- **Dokumentasi:** [git clone](https://git-scm.com/docs/git-clone), [Cloning a repository](https://docs.github.com/en/repositories/creating-and-managing-repositories/cloning-a-repository).

## Pull perubahan

```sh
git pull --ff-only origin main
```

- **Tujuan/fungsi:** mengambil dan menerapkan fast-forward dari `origin/main` tanpa membuat merge commit otomatis.
- **Parameter:** remote `origin`, branch `main`, opsi `--ff-only`.
- **Persyaratan:** berada di repository yang benar; perubahan lokal harus disimpan/ditangani; jaringan dan remote tersedia.
- **Kemungkinan error:** konflik/perubahan lokal, tidak ada fast-forward, autentikasi/akses, atau remote tidak ditemukan.
- **Dokumentasi:** [git pull](https://git-scm.com/docs/git-pull), [Syncing a fork](https://docs.github.com/en/pull-requests/collaborating-with-pull-requests/working-with-forks/syncing-a-fork) (konsep sinkronisasi), [About remote repositories](https://docs.github.com/en/get-started/git-basics/about-remote-repositories).

## Branch dan Pull Request

```sh
git switch -c docs/update-guide
git push -u origin docs/update-guide
gh pr create --base main --head docs/update-guide --title "docs: update guide" --body "Summarize the documentation changes."
```

- **Tujuan/fungsi:** membuat branch kerja, menerbitkannya ke `origin`, lalu membuka Pull Request menuju `main`.
- **Parameter:** nama branch, base/head PR, judul, dan isi PR; sesuaikan dengan perubahan nyata.
- **Persyaratan:** berada di repository, perubahan siap ditinjau, autentikasi/izin push untuk branch, `gh` terautentikasi.
- **Kemungkinan error:** branch sudah ada, hak push tidak tersedia, jaringan gagal, atau pemeriksaan repository/PR gagal.
- **Dokumentasi:** [git switch](https://git-scm.com/docs/git-switch), [gh pr create](https://cli.github.com/manual/gh_pr_create), [About pull requests](https://docs.github.com/en/pull-requests/collaborating-with-pull-requests/proposing-changes-to-your-work-with-pull-requests/about-pull-requests).

## Stage, commit, dan push

Stage file yang memang ditinjau, bukan seluruh workspace secara membabi buta:

```sh
git add AGENTS.md docs/PROJECT_SPEC.md docs/ROADMAP.md docs/ARCHITECTURE.md docs/DEVELOPMENT.md docs/GITHUB_SETUP.md
git diff --cached --check
git diff --cached
git commit -m "docs: update project documentation"
git push origin main
```

- **Tujuan/fungsi:** menambahkan file tertentu ke index, memeriksa whitespace dan isi staged, membuat commit, lalu mengirim branch `main`.
- **Parameter:** enam path eksplisit; pesan commit; remote dan branch target.
- **Persyaratan:** tinjau `git status` dan diff, identitas `user.name`/`user.email` tersedia, tidak ada rahasia, autentikasi serta hak push tersedia.
- **Kemungkinan error:** identitas Git belum disetel, hook gagal, konflik, remote belum ada, atau akses/network gagal. Gunakan email noreply GitHub jika tidak ingin email pribadi tercatat di commit.
- **Dokumentasi:** [git add](https://git-scm.com/docs/git-add), [git diff](https://git-scm.com/docs/git-diff), [git commit](https://git-scm.com/docs/git-commit), [git push](https://git-scm.com/docs/git-push), [Setting your commit email address](https://docs.github.com/en/account-and-profile/setting-up-and-managing-your-personal-account-on-github/setting-your-commit-email-address), [Adding a file to a repository](https://docs.github.com/en/repositories/working-with-files/managing-files/adding-a-file-to-a-repository).

## GitHub Release

Contoh perintah setelah ada artefak rilis yang telah dibangun, diuji, dan disetujui:

```sh
gh release create vX.Y.Z ./path/to/verified-artifact --title "RA Media Tools vX.Y.Z" --notes-file RELEASE_NOTES.md
```

- **Tujuan/fungsi:** menerbitkan GitHub Release dengan tag, aset binary terverifikasi, judul, dan catatan rilis.
- **Parameter:** ganti `vX.Y.Z`, path artefak, dan file catatan dengan nilai rilis yang nyata.
- **Persyaratan:** aset telah diuji dan diperiksa sumber/lisensinya; autentikasi dan izin release tersedia. Jangan mengunggah artefak yang belum diverifikasi.
- **Kemungkinan error:** tag/asset tidak ada, izin tidak cukup, nama tag bentrok, atau koneksi gagal.
- **Dokumentasi:** [gh release create](https://cli.github.com/manual/gh_release_create), [About releases](https://docs.github.com/en/repositories/releasing-projects-on-github/about-releases).

## Catatan konfigurasi lokal

Inisialisasi Git, remote, commit, dan push hanya dilakukan pada scope integrasi yang disetujui. URL `origin` adalah `https://github.com/randomActivate/ra-media-tools.git`. Periksa [`git remote -v`](https://git-scm.com/docs/git-remote) dan [`git status --short --branch`](https://git-scm.com/docs/git-status) sebelum mengirim perubahan. Gunakan identitas Git lokal repository dan alamat noreply akun untuk menjaga email pribadi.
