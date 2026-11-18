# KONTEKS PROYEK — Smart Download Manager

Pemilik: Rama. Diperbarui Claude tiap chat baru; unggah file ini di awal chat supaya tidak perlu menjelaskan ulang.

## Ringkasan
Download manager desktop Windows: unduhan multi-koneksi, resume, tray, ekstensi Chrome/Edge.
Stack: Tauri 2 (Rust) + HTML/CSS/JS. Versi saat ini: 0.2.0 (pra-release 0.1.0, 0.1.1, 0.1.2 sudah terbit).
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

- 2026-11-18 (v0.1.2): perbaikan dari uji coba v0.1.1:
  1. Ikon app di dialog progres sekarang dikenali dari ekstensi file (.exe/.msi dst), bukan dari kategori, jadi tetap muncul walau kategorinya buatan sendiri.
  2. Bug baris terpilih jadi sempit: class CSS `.sel` (dropdown) bentrok dengan `.row.sel`; dropdown diganti nama `.dd`.
  3. Dropdown kategori tidak terpotong: jendela Unduhan baru diperbesar sementara saat daftar dibuka (perintah `win_resize`), lalu kembali ke 320px.
  4. Kategori buatan sendiri: pengguna memilih folder lewat pemilih folder Windows (perintah `pick_folder`, PowerShell). Tombol folder di "Simpan ke" juga memakainya.
  5. Pengaturan ditulis ulang: batas kecepatan global (toggle + nilai KB/s atau MB/s), folder sementara (file ditulis ke `<id>.part` lalu dipindah saat selesai), koneksi, tray, ekstensi.
  6. Pasang ekstensi: tombol Chrome/Edge/Brave di Pengaturan menulis ekstensi ke `%APPDATA%\com.rama.smartdownloadmanager\extension` (token otomatis lewat config.json), menyalin path ke clipboard, dan membuka halaman ekstensi browser. Instal 1 klik sungguhan hanya mungkin lewat Chrome Web Store / Edge Add-ons (belum dibuat).
  7. Dialog progres: setelah selesai berubah jadi tampilan "Unduhan selesai" di jendela yang sama (tidak lagi tertulis "Mengunduh file").

- 2026-11-19 (v0.2.0): sepuluh perbaikan dari Rama:
  1. Installer default ke `C:\Program Files (x86)\Smart Download Manager`: `installMode: perMachine` + build 32-bit (`--target i686-pc-windows-msvc`, workflow ikut diubah). Installer minta izin admin.
  2. Data aplikasi di `%LOCALAPPDATA%\Smart Download Manager` (settings, downloads, token) dan WebView2 di subfolder `WebView2` (env `WEBVIEW2_USER_DATA_FOLDER` di `main()`). Data lama dari `%APPDATA%\com.rama.smartdownloadmanager` disalin otomatis sekali. Folder lama boleh dihapus manual.
  3. Pengaturan: sidebar (Umum, Unduhan, Folder, Browser, Tentang), jendela 720x520.
  4. Port dan token tidak lagi ditampilkan. Pairing otomatis lewat `GET /pair` (hanya asal ekstensi/tanpa Origin).
  5. Tombol Buka folder di dialog selesai menutup dialog.
  6. Kategori baru lewat modal: Nama, File Type (ekstensi, otomatis dipakai saat unduhan cocok), Folder (Browse). Kategori buatan bisa dihapus lewat tanda x di dropdown.
  7. Kotak di sekitar ikon di dialog Unduhan baru dihapus.
  8. UI utama didesain ulang (sidebar, tabel dua baris dengan host, status pill, aksi cepat saat hover, pilih semua, tombol aktif sesuai pilihan, empty state, footer ringkas).
  9. Pemasangan 1 klik hanya mungkin lewat toko ekstensi. Paket siap unggah + panduan: folder `extension-store/`. Setelah terbit isi `CHROME_STORE_URL`/`EDGE_STORE_URL` di `main.rs`.
  10. Unduhan ganda: ekstensi kini membatalkan unduhan browser lebih dulu (sebelum bicara ke app) dan mengembalikannya ke browser hanya jika app gagal; server membuang permintaan URL sama dalam 5 detik.

## Permintaan Rama
- Saat masuk ke GitHub, rilisnya harus berstatus pra-release. (SELESAI lewat workflow)

## Cara merilis pra-release
1. Commit & push perubahan ke GitHub.
2. `git tag v0.1.0` lalu `git push origin v0.1.0`.
3. Tunggu Actions selesai; installer muncul di Releases dengan label Pre-release.

## Ide berikutnya
- Antrian sungguhan (unduhan bersamaan maksimum), percobaan ulang yang bisa diatur, publikasi ekstensi ke Chrome Web Store / Edge Add-ons.

## Catatan
- Kode belum pernah dikompilasi oleh penulisnya; jika build gagal, kirim log error ke Claude.
