# Smart Download Manager

Download manager desktop dengan unduhan multi-koneksi, resume, integrasi browser, dan tray.
Dibangun dengan **Tauri 2 (Rust)** untuk engine dan **HTML/CSS/JS** untuk tampilan (desain dari Figma).

## Build lewat GitHub (tanpa install apa pun di PC)

1. Buat repositori baru di GitHub, lalu unggah seluruh isi folder ini (termasuk folder `.github`).
2. Buka tab **Actions** → pilih workflow **Build Smart Download Manager** → **Run workflow**.
3. Tunggu sekitar 8–15 menit (build pertama paling lama).
4. Buka run yang selesai → bagian **Artifacts** → unduh **SmartDownloadManager-windows** → jalankan installer `.exe`.

Untuk merilis: buat tag `v0.1.0` dan push. Installer otomatis terlampir di halaman **Releases** dan ditandai sebagai **Pre-release**.

> Kode ini ditulis tanpa bisa dikompilasi di lingkungan penulisnya. Jika build gagal, salin pesan error
> dari log Actions (bagian merah) ke Claude; biasanya perbaikannya satu atau dua baris.

## Menjalankan lokal (opsional)

Butuh Node.js 20+, Rust stable, dan WebView2 (sudah ada di Windows 11).

```
npm install
npm run dev      # mode pengembangan
npm run build    # buat installer
```

## Versi native (v0.5.0-dev, folder `sdm-native/`)

Versi baru tanpa WebView2/Node: seluruh aplikasi Rust, tampilan memakai Slint (renderer software, ringan).
Satu file `.exe` (ikon dan ekstensi browser sudah tertanam), tanpa installer.
Versi Tauri di `src-tauri/` tetap ada sampai versi native selesai diuji.

Build tanpa install apa pun: tab **Actions** → **Build Smart Download Manager (native)** → **Run workflow**.
Hasilnya di **Artifacts**: `SmartDownloadManager.exe` dan zip-nya. Jika build gagal, salin pesan error merah dari log ke Claude.

Lokal (opsional, butuh Rust stable): `cd sdm-native` lalu `cargo check` atau `cargo run`.
Rilis lewat tag `native-v0.5.0` (otomatis jadi pra-rilis di Releases).

Isi `sdm-native/`:

```
src/engine.rs    engine unduhan (sama dengan versi Tauri, dilepas dari AppHandle lewat trait Host)
src/media.rs     yt-dlp / ffmpeg / deno
src/server.rs    server lokal untuk ekstensi (+ GET /show agar instance kedua menampilkan jendela)
src/host.rs      trait Host + runtime tokio
src/ui.rs        jendela utama + SlintHost
src/dialogs.rs   dialog Unduhan baru, Progres/Selesai, Unduh video, Pengaturan
src/sys.rs       buka file/folder, autostart (reg.exe), buka browser
src/ext.rs       pasang ekstensi browser (berkas di-embed dari ../extensions/chromium)
ui/*.slint       tampilan (main, dialogs, common) dan ui/icons/*.svg
```

## Memasang ekstensi browser (Chrome / Edge / Brave)

Di aplikasi: **Pengaturan > Browser**, klik nama browser. Aplikasi menyiapkan ekstensi dan membuka halaman ekstensi browser.
Di sana nyalakan **Mode pengembang**, klik **Muat yang belum dikemas**, lalu tempel folder yang sudah disalin ke clipboard.
Tombol **Buka folder ekstensi** membuka folder yang perlu dipilih. Pairing berjalan otomatis (tidak ada token yang perlu disalin).

Pemasangan 1 klik hanya bisa lewat toko ekstensi (Chrome Web Store / Edge Add-ons). Lihat `extension-store/PUBLIKASI.md`.
Setelah ekstensi terbit, isi `CHROME_STORE_URL` dan `EDGE_STORE_URL` di `src-tauri/src/main.rs`; tombolnya otomatis membuka halaman toko.

Setelah itu unduhan dari browser otomatis muncul di dialog **Unduhan baru**. Klik kanan tautan juga menyediakan
**Unduh dengan Smart Download Manager**. Jika aplikasi tidak berjalan, browser mengunduh seperti biasa.

## Unduh video / audio (YouTube dll.)

Saat mouse berada di atas video di browser, muncul tombol **Unduh** (seperti IDM). Pilih **Unduh video** (MP4) atau **Unduh audio** (MP3);
aplikasi membuka dialog untuk memilih kualitas dan folder. Menempel tautan YouTube dll. di dialog Unduhan baru juga menawarkan mode ini.
Prosesnya memakai yt-dlp, ffmpeg, dan deno yang diunduh otomatis sekali saja ke `%LOCALAPPDATA%\Smart Download Manager\tools\bin`
(yt-dlp diperiksa pembaruannya tiap 3 hari). Tombol di video bisa dimatikan dari popup ekstensi.

## Struktur

```
src-tauri/src/engine.rs   engine: probe URL, unduhan bersegmen, resume, status, kecepatan
src-tauri/src/server.rs   server lokal 127.0.0.1:38597 untuk ekstensi (pairing otomatis + cek Origin)
src-tauri/src/main.rs     jendela, tray, perintah (command) ke UI
src/                      UI: index.html (utama), dialog.html (Unduhan baru, Progres, Selesai, Pengaturan)
extensions/chromium/      ekstensi Chrome/Edge (Manifest V3)
src-tauri/icons/          ikon aplikasi (dibuat dari ikon bola dunia)
.github/workflows/        build Windows di GitHub Actions
```

Data pengguna (daftar unduhan, pengaturan, token) disimpan di folder data aplikasi:
`%APPDATA%\com.rama.smartdownloadmanager`.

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
