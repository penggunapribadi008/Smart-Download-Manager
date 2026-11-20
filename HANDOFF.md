# KONTEKS PROYEK — Smart Download Manager

Pemilik: Rama. Diperbarui Claude tiap chat baru; unggah file ini di awal chat supaya tidak perlu menjelaskan ulang.

## Ringkasan
Download manager desktop Windows: unduhan multi-koneksi, resume, tray, ekstensi Chrome/Edge.
Stack: Tauri 2 (Rust) + HTML/CSS/JS. Versi saat ini: 0.4.2 (pra-release sampai 0.3.1 sudah terbit atau segera terbit).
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

- 2026-11-19 (v0.3.0): dua belas perbaikan dari Rama (Cargo check Rust lolos di Linux dengan Rust 1.91; kode khusus Windows belum bisa dikompilasi di sandbox):
  1. Dialog hapus kini dialog bawaan aplikasi (`askBox`/`alertBox` di common.js) dengan kotak centang "Hapus juga file dari disk"; tidak ada lagi pop-up "tauri.localhost says".
  2-3. Unduhan baru tidak tampil + daftar yang dihapus muncul lagi: dugaan penyebab = ada 2 proses aplikasi (tidak ada single instance; jendela ditutup ke tray lalu exe dibuka lagi). Diperbaiki dengan `tauri-plugin-single-instance`. Jendela utama juga sinkron ulang saat difokuskan. Sebelum menguji, tutup semua proses lama lewat Task Manager.
  4. Klik biasa tidak memilih. Ctrl+klik memilih (Shift+klik rentang, Ctrl+A semua, Esc batal). Klik dua kali = buka file.
  5. Kotak "Tutup jendela setelah selesai" dihapus; dialog progres selalu berubah jadi tampilan selesai.
  6. Unduhan ganda: ekstensi menandai URL yang sudah diserahkan ke aplikasi (15 dtk), membatalkan salinan dari browser, mengabaikan unduhan buatan ekstensi sendiri, dan ada jaring pengaman `downloads.onChanged`. Jika masih ganda: hapus semua salinan lama ekstensi di halaman ekstensi browser (path berbeda = ekstensi berbeda) lalu pasang sekali saja.
  7. Open folder/file: jika file atau folder sudah dipindahkan/dihapus, muncul peringatan (perintah Rust kini mengembalikan error).
  8. Ctrl+klik memilih baris; baris terpilih menampilkan ikon sampah untuk hapus massal; tombol jeda/lanjut tanpa pilihan berlaku untuk semua.
  9. Tombol Buka folder di dialog selesai kini menunggu hasil perintah dulu baru menutup (sebelumnya jendela tertutup sebelum perintah terkirim sehingga folder tidak terbuka).
  10. Folder sementara bawaan: `%APPDATA%\Smart Download Manager\Temp` (file `<id>.part`, dipindah saat selesai). Folder lama `com.rama.smartdownloadmanager` dihapus otomatis setelah datanya disalin.
  11. UI utama mengikuti gambar referensi Rama (sidebar "PUSAT", item aktif biru penuh, tabel tanpa kotak centang, tombol bulat tambah/lanjut/jeda/hapus di kanan judul, status berikon). Ikon aplikasi baru: kotak biru dengan panah unduh. Tombol tema pindah ke Pengaturan > Umum.
  12. Pengaturan > Browser: tombol "Buka folder ekstensi" (selalu menulis versi terbaru ke `%LOCALAPPDATA%\Smart Download Manager\extension`).
  Belum dikerjakan: porting ke Rust murni (iced) — butuh proyek terpisah, belum dimulai.

- 2026-11-19 (v0.3.1): temuan dari screenshot Rama:
  1. Unduhan ganda: jendela "Save As" Chrome tetap muncul walau unduhan dibatalkan ekstensi (Chrome menampilkannya sebelum pembatalan sempat berlaku, karena opsi "Ask where to save each file" aktif). Perbaikan: ekstensi memakai `downloads.onDeterminingFilename` untuk menahan Chrome sampai keputusan dibuat; jika dialihkan ke aplikasi, Save As tidak pernah muncul. Perlu diuji Rama di browser (tidak bisa diuji di sandbox).
  2. Dialog progres/selesai yang diminimalkan ke tray: klik ikon tray kini membuka dialog itu lebih dulu, bukan jendela utama. Saat unduhan selesai, dialog yang tersembunyi dimunculkan lagi (jika "Tampilkan jendela Unduhan selesai" aktif).
  3. Teks di UI utama tidak lagi ter-blok saat diklik (`user-select:none`). Masih menunggu klarifikasi Rama soal "klik sekali jadi select" (di mana persisnya).

- 2026-11-20 (v0.4.0): tujuh permintaan baru dari Rama:
  1. Menu titik tiga: **Unduh ulang** (`redownload` di engine.rs; progres dibuang, file lama ditimpa; mendukung unduhan media).
  2. Kotak di belakang ikon app di daftar dihapus (`.tile` tanpa latar/garis).
  3. Seleksi: klik biasa = pilih satu baris, Ctrl+klik = multi, Shift+klik = rentang. (Sebelumnya salah dibaca: yang dimau Rama adalah klik sekali memilih.)
  4. **Deteksi video ala IDM**: content script ekstensi (`content.js`) menampilkan tombol Unduh di atas `<video>` (MP4/MP3 + tautan media terdeteksi lewat `webRequest`). Server lokal punya route `POST /media`; app membuka dialog "Unduh video" (`initMedia` di dialog.js: judul, thumbnail, format, kualitas, folder). Unduhan dijalankan `media.rs` lewat yt-dlp (progress template `SDMP|...`, argumen sudah divalidasi dengan yt-dlp 2026.10.26 + ffmpeg asli di sandbox). Alat (yt-dlp, ffmpeg, deno) diunduh otomatis sekali ke `tools\bin`. Tautan situs video yang ditempel di dialog Unduhan baru menawarkan mode video/audio. Belum diuji di Windows dengan YouTube sungguhan.
  5. Pengaturan > Folder: kotak "Folder bawaan" dihapus; lokasi Temporary Files langsung terisi di kolom Browse (tombol Bawaan mengembalikan).
  6. Tombol minimize di dialog progres kini menyembunyikan ke tray (tombol tray terpisah dihapus).
  7. **Jalankan saat Windows menyala**: toggle di Pengaturan > Umum (Registry HKCU Run + argumen `--minimized`; jendela utama dibuat tersembunyi di tauri.conf dan ditampilkan saat setup kecuali `--minimized`).

- 2026-11-20 (v0.4.1): tiga permintaan Rama:
  1. Tombol video di browser (`content.js`): hanya logo (tanpa tulisan "Unduh"); menu hanya **Video** dan **Audio** (tanpa deskripsi, tanpa "Tautan media terdeteksi", tanpa "Sembunyikan tombol ini" — tombol tetap bisa dimatikan dari popup ekstensi). Tombol tetap ada selama video terlihat tetapi redup (opacity .28); .7 saat kursor di atas video; 1 saat kursor di atas tombol/menu terbuka.
  2. Jendela putih "Not Responding" saat Mulai unduh di dialog Unduh video: penyebabnya command `add_media` dan `open_media_dialog` bersifat sinkron (jalan di thread utama) dan membuat jendela baru, yang membekukan WebView2 di Windows. Keduanya kini `async`. Dialog progres dibuka SEBELUM `engine::start` (unduhan cepat tidak lagi memunculkan dialog "selesai" ganda). Jendela `media` juga ditambahkan ke `capabilities/default.json` (sebelumnya tidak punya izin event, jadi teks progres alat tidak tampil).
  3. Dialog Unduh video langsung siap: ekstensi memanggil `POST /prefetch` saat kursor menyentuh tombol; app membaca info yt-dlp di latar belakang dan menyimpannya di cache (`media::probe_cached`, 10 menit, patungan dengan pemanggilan dialog). Prefetch dilewati bila yt-dlp/ffmpeg belum terpasang (agar tidak mengunduh ±100 MB hanya karena kursor lewat). Ekstensi juga mengirim judul halaman (`title`) sehingga nama file langsung terisi, dan tombol Mulai unduh aktif sejak dialog muncul (hanya mati bila info gagal dibaca).
  4. Tray dipisah: tray aplikasi ("main", ikon biru) hanya membuka jendela utama. Dialog progres/selesai yang diminimalkan punya tray sendiri (id `dialogs`, ikon hijau bulat `icons/tray-dialog.png`) yang muncul hanya saat ada dialog tersembunyi dan hilang saat semua sudah tampil/ditutup.
  Belum diuji di Windows (tidak bisa dikompilasi di sandbox). Titik yang perlu dicek bila build gagal: `remove_tray_by_id`/`tray_by_id` dengan argumen `&str` di `main.rs`.

- 2026-11-20 (v0.4.2): dua temuan dari Rama:
  1. Tanda + di tombol bulat tidak simetris: ikon dibungkus `<span>` inline sehingga ikut garis dasar teks. Perbaikan di style.css (`.rb [data-i]` grid + `svg{display:block}`).
  2. Unduhan macet di 88% (= 7 dari 8 segmen selesai) lalu file rusak setelah jeda/lanjut. Perbaikan di `engine.rs`:
     - `req.send()` tidak punya batas waktu, jadi server yang menahan permintaan membuat satu segmen macet selamanya. Kini batas 30 dtk lalu diulang otomatis; jeda juga langsung terasa (tunggu data per 500 ms).
     - Client memakai `http1_only()` agar tiap segmen benar-benar koneksi TCP sendiri (dengan HTTP/2 semua segmen berbagi satu koneksi, satu aliran macet menahan yang lain).
     - Progres (`done`) sebelumnya dicatat saat data baru masuk buffer, bukan saat sudah di disk. Karena file dialokasikan penuh di awal, data yang belum tertulis (mis. saat jeda/keluar/error) menjadi lubang berisi nol, dan lanjut menganggapnya sudah selesai. Kini `commit()` melakukan flush dulu baru mencatat progres (tiap 256 KB / 500 ms dan di semua jalur keluar).
     - Respons 206 divalidasi: awal rentang harus sama dengan yang diminta dan total ukuran harus sama dengan ukuran saat unduhan dimulai; jika tidak, unduhan berhenti dengan pesan jelas (tidak diulang).
     - Jaring pengaman: sebelum dipindah ke folder tujuan dan ditandai selesai, semua segmen harus lengkap.
  Unduhan lama yang sudah terlanjur rusak tidak bisa diperbaiki: pakai menu titik tiga > Unduh ulang. Belum diuji di Windows.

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
