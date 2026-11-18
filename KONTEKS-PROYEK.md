# KONTEKS PROYEK — Smart Download Manager

Pemilik: Rama. Diperbarui Claude tiap chat baru; unggah file ini di awal chat supaya tidak perlu menjelaskan ulang.

## Ringkasan
Download manager desktop Windows: unduhan multi-koneksi, resume, tray, ekstensi Chrome/Edge.
Stack: Tauri 2 (Rust) + HTML/CSS/JS. Versi saat ini: 0.1.1 (pra-release 0.1.0 sudah terbit).
Repo: https://github.com/penggunapribadi008/Smart-Download-Manager

## Yang sudah dikerjakan
- Engine, server lokal untuk ekstensi, UI, dialog, tray, ekstensi Chromium (lihat README bagian Status fitur).
- Workflow GitHub Actions build Windows (NSIS .exe) — jalan manual atau saat push tag `v*`.
- 2026-11-18: rilis dari tag kini otomatis **Pre-release** (`prerelease: true` + catatan rilis otomatis di `.github/workflows/build.yml`; README diperbarui).

- 2026-11-18: build Windows pertama berhasil dikompilasi (~5 menit), tapi langkah Upload installer gagal karena kuota penyimpanan artifact GitHub penuh, sehingga langkah rilis ikut terlewati. Perbaikan: upload artifact diberi `continue-on-error: true` dan `retention-days: 1` supaya rilis tetap jalan.

- 2026-11-18: Rama sudah membuat tag dan merilisnya sebagai pra-release di GitHub. Langkah berikut: pastikan installer .exe menempel di rilis, uji instal di PC, lalu uji ekstensi browser.

- 2026-11-18 (v0.1.1): perbaikan dari uji coba Rama:
  1. Kategori di dialog Unduhan baru jadi satu kotak pilihan (dropdown) + tombol "+" untuk kategori buatan sendiri (disimpan di localStorage, folder otomatis Downloads\\<Nama>).
  2. Toolbar disederhanakan jadi ikon saja (tambah, jeda, lanjut, hapus); Pengaturan jadi ikon gear di title bar di samping tombol tema.
  3. Tombol minimize/maksimalkan/tutup (dan tema) sebelumnya tidak bisa diklik karena `pointer-events:none` ikut turun dari `.bar` ke `.wc`; sudah diperbaiki di style.css.
  4. Ikon app: dialog Unduhan baru/progres menebak ikon dari nama file atau situs sumber (favicon, mis. Discord); setelah selesai, file .exe/.msi menampilkan ikon aslinya lewat perintah baru `file_icon` (PowerShell, hanya Windows).

## Permintaan Rama
- Saat masuk ke GitHub, rilisnya harus berstatus pra-release. (SELESAI lewat workflow)

## Cara merilis pra-release
1. Commit & push perubahan ke GitHub.
2. `git tag v0.1.0` lalu `git push origin v0.1.0`.
3. Tunggu Actions selesai; installer muncul di Releases dengan label Pre-release.

## Catatan
- Kode belum pernah dikompilasi oleh penulisnya; jika build gagal, kirim log error ke Claude.
