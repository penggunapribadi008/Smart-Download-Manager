# KONTEKS PROYEK — Smart Download Manager

Pemilik: Rama. Diperbarui Claude tiap chat baru; unggah file ini di awal chat supaya tidak perlu menjelaskan ulang.

## Ringkasan
Download manager desktop Windows: unduhan multi-koneksi, resume, tray, ekstensi Chrome/Edge.
Stack: Tauri 2 (Rust) + HTML/CSS/JS. Versi saat ini: 0.1.0.
Repo: https://github.com/penggunapribadi008/Smart-Download-Manager

## Yang sudah dikerjakan
- Engine, server lokal untuk ekstensi, UI, dialog, tray, ekstensi Chromium (lihat README bagian Status fitur).
- Workflow GitHub Actions build Windows (NSIS .exe) — jalan manual atau saat push tag `v*`.
- 2026-11-18: rilis dari tag kini otomatis **Pre-release** (`prerelease: true` + catatan rilis otomatis di `.github/workflows/build.yml`; README diperbarui).

- 2026-11-18: build Windows pertama berhasil dikompilasi (~5 menit), tapi langkah Upload installer gagal karena kuota penyimpanan artifact GitHub penuh, sehingga langkah rilis ikut terlewati. Perbaikan: upload artifact diberi `continue-on-error: true` dan `retention-days: 1` supaya rilis tetap jalan.

## Permintaan Rama
- Saat masuk ke GitHub, rilisnya harus berstatus pra-release. (SELESAI lewat workflow)

## Cara merilis pra-release
1. Commit & push perubahan ke GitHub.
2. `git tag v0.1.0` lalu `git push origin v0.1.0`.
3. Tunggu Actions selesai; installer muncul di Releases dengan label Pre-release.

## Catatan
- Kode belum pernah dikompilasi oleh penulisnya; jika build gagal, kirim log error ke Claude.
