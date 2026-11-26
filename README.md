# Smart Download Manager

Download manager desktop untuk Windows dengan unduhan multi-koneksi, resume, integrasi browser, dan tray.
Aplikasi sepenuhnya **Rust native** (UI memakai Slint, renderer software): tanpa WebView2, tanpa Node, satu file `.exe`.
Satu-satunya JavaScript di proyek ini adalah ekstensi browser di `extensions/chromium/` (browser mewajibkannya).

## Build lewat GitHub (tanpa install apa pun di PC)

1. Unggah seluruh isi folder ini ke repositori GitHub (termasuk folder `.github`).
2. Tab **Actions** → **Build Smart Download Manager** → **Run workflow**.
3. Hasilnya langsung muncul di **Releases** sebagai Pre-release: satu installer `SmartDownloadManager-Setup.exe` (pasang ke Program Files (x86), ada shortcut dan uninstaller).

Rilis: buat tag `v0.5.0` lalu push; otomatis jadi **Pre-release** di halaman Releases.

> Jika build gagal, salin pesan error merah dari log Actions ke Claude.

Lokal (opsional, butuh Rust stable): `cargo check` atau `cargo run`.

## Memasang ekstensi browser (Chrome / Edge / Brave)

Di aplikasi: **Pengaturan > Browser**, klik nama browser. Aplikasi menyiapkan ekstensi sebagai **satu file**
(`SmartDownloadManager-Extension.crx`, cadangan `.zip` di folder yang sama), membuka halaman ekstensi browser, dan menampilkan file itu di Explorer.
Di halaman ekstensi nyalakan **Mode pengembang** (pojok kanan atas), lalu **seret file .crx itu ke halaman tersebut**. Bila browser menolak .crx (Chrome membatasi paket di luar toko), seret file .zip.
Tombol **Tampilkan file .crx** menampilkan file yang sama kapan saja.

Paket .crx ditanam saat kompilasi dari `extension-store/SmartDownloadManager-Extension.crx`. **Setiap kali isi `extensions/chromium` berubah, jalankan `python tools/build_crx.py`** (butuh `pip install cryptography`) lalu commit file .crx hasilnya. Jangan hapus `extension-store/extension-key.pem` agar ID ekstensi tetap sama. Pairing berjalan otomatis (tidak ada token yang perlu disalin).

Pemasangan 1 klik hanya bisa lewat toko ekstensi (Chrome Web Store / Edge Add-ons). Lihat `extension-store/PUBLIKASI.md`.
Setelah ekstensi terbit, isi `CHROME_STORE_URL` dan `EDGE_STORE_URL` di `src/ext.rs`; tombolnya otomatis membuka halaman toko.

Setelah itu unduhan dari browser otomatis muncul di dialog **Unduhan baru**. Klik kanan tautan juga menyediakan
**Unduh dengan Smart Download Manager**. Jika aplikasi tidak berjalan, browser mengunduh seperti biasa.

## Unduh video / audio (YouTube dll.)

Saat mouse berada di atas video di browser, muncul tombol **Unduh** (seperti IDM). Pilih **Unduh video** (MP4) atau **Unduh audio** (MP3);
aplikasi membuka dialog untuk memilih kualitas dan folder. Menempel tautan YouTube dll. di dialog Unduhan baru juga menawarkan mode ini.
Prosesnya memakai yt-dlp, ffmpeg, dan deno yang diunduh otomatis sekali saja ke `%LOCALAPPDATA%\Smart Download Manager\tools\bin`
(yt-dlp diperiksa pembaruannya tiap hari; pesan galat lengkap tersimpan di `%LOCALAPPDATA%\\Smart Download Manager\\yt-dlp-log.txt`). Tombol di video bisa dimatikan dari popup ekstensi.

## Struktur

```
src/engine.rs    engine unduhan: probe URL, segmen, resume, status, kecepatan
src/media.rs     yt-dlp / ffmpeg / deno
src/server.rs    server lokal 127.0.0.1:38597 untuk ekstensi (pairing otomatis + cek Origin, GET /show)
src/host.rs      trait Host + runtime tokio
src/ui.rs        jendela utama + SlintHost
src/dialogs.rs   dialog Unduhan baru, Progres/Selesai, Unduh video, Pengaturan
src/sys.rs       buka file/folder, autostart (reg.exe), buka browser
src/ext.rs       pasang ekstensi browser (berkas di-embed dari extensions/chromium)
ui/*.slint       tampilan (main, dialogs, common) dan ui/icons/*.svg
extensions/chromium/   ekstensi Chrome/Edge (Manifest V3)
icons/           ikon aplikasi (.ico untuk exe, .png untuk tray)
.github/workflows/     build Windows di GitHub Actions
```

Data pengguna (daftar unduhan, pengaturan, token) ada di `%LOCALAPPDATA%\Smart Download Manager`.

## Status fitur

| Fitur | Status |
|---|---|
| Unduhan multi-koneksi (hingga 32 segmen) + resume | Ada |
| Simpan status, lanjut setelah aplikasi ditutup | Ada |
| Percobaan ulang otomatis saat koneksi putus | Ada |
| Dialog Unduhan baru (ikon jenis file + kategori ala IDM) | Ada |
| Progres pipih + minimize + minimize ke tray | Ada |
| Unduhan selesai (Buka folder / Buka file) | Ada |
| Tray (buka, jeda semua, lanjutkan semua, keluar) | Ada |
| Ekstensi Chrome/Edge + pairing otomatis | Ada |
| Tema terang dan gelap | Ada |
| Pengaturan (umum, unduhan, folder, browser) dengan sidebar | Ada |
| Antrian sungguhan, penjadwal, batas kecepatan | Belum |
| Pembagian segmen dinamis | Belum |
| Video grabber HLS/DASH | Belum |
| Unduh massal, proxy, checksum | Belum |
| Ekstensi Firefox | Belum |
| Pemilih folder (tombol folder), kategori buatan sendiri dengan folder pilihan | Ada |
| Batas kecepatan global + folder sementara | Ada |

Detail rencana ada di dokumen PRD dan Handoff.
