# KONTEKS PROYEK — Smart Download Manager

Pemilik: Rama. Diperbarui Claude tiap chat baru; unggah file ini di awal chat supaya tidak perlu menjelaskan ulang.

## Ringkasan
Download manager desktop Windows: unduhan multi-koneksi, resume, tray, ekstensi Chrome/Edge.
Stack: Rust native + Slint (tanpa WebView/Node); satu-satunya JS = ekstensi browser. Versi saat ini: 0.5.0-dev (build 27). Catatan versi di bawah sampai v0.4.2 menyangkut versi Tauri lama yang sudah dihapus; logikanya dipertahankan di port native.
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

- 2026-11-20 (v0.5.0-dev, tahap 1 port native): tujuan Rama = ringan seperti IDM, jadi UI diganti Rust native tanpa WebView (Slint; Tauri tetap jalan di `src-tauri/` sampai versi native siap).
  Folder baru `sdm-native/`: `engine.rs`, `media.rs`, `server.rs` disalin dari `src-tauri/src` dan dilepas dari Tauri. `AppHandle` diganti trait `Host` (`host.rs`: downloads_changed, tools_progress, download_done, open_new_dialog, open_media_dialog) dan `tauri::async_runtime` diganti `host::spawn`/`spawn_blocking` (tokio). Migrasi data lama memakai `dirs::data_dir()`. `main.rs` sementara headless (`CliHost`, hanya log) untuk uji core + server ekstensi.
  Belum dikompilasi (sandbox tanpa Rust/jaringan). Cek pertama: `cd sdm-native && cargo check`. Tahap berikut: (2) UI Slint jendela utama + tray (`tray-icon`), (3) dialog Unduhan baru/Progres/Selesai/Video/Pengaturan, (4) ganti PowerShell (`pick_folder`, `file_icon`, autostart) dengan API native, lalu workflow build. Ekstensi browser tetap JS.

- 2026-11-20 (v0.5.0-dev, tahap 2 port native): jendela utama + tray dalam Slint di `sdm-native/` (belum dikompilasi, sandbox tanpa Rust).
  File: `ui/main.slint` (sidebar PUSAT/KATEGORI, tabel, footer, menu titik tiga, dialog konfirmasi/peringatan, tema mengikuti sistem), `ui/icons/*.svg` (dari ICONS common.js), `src/ui.rs` (state UI di thread_local, `SlintHost`, semua callback), `src/sys.rs` (buka file/folder), `src/main.rs` (runtime tokio 2 worker, tray-icon, satu instance lewat port server + `GET /show`, tutup ke tray sesuai `close_to_tray`, `--minimized`). Renderer Slint = software (ringan, tanpa OpenGL).
  Sementara (tahap 3 menggantinya): bingkai jendela bawaan Windows (tanpa title bar kustom); tombol + mengambil tautan dari clipboard lalu probe + unduh dengan folder bawaan kategori; permintaan ekstensi non-video diproses dengan cara yang sama; permintaan video dan Pengaturan hanya menampilkan peringatan; dialog "Unduhan selesai" belum ada; kategori buatan sendiri belum ada.
  Cek pertama: `cd sdm-native && cargo check`. Kesalahan paling mungkin ada di sintaks Slint (muncul dari build.rs) atau tipe di ui.rs/main.rs.

- 2026-11-20 (v0.5.0-dev, tahap 3a port native): dialog Unduhan baru, Progres, dan Selesai (belum dikompilasi).
  `ui/common.slint` (Th, Icons, Ico, CIco, ConfirmOverlay; dipakai bersama), `ui/dialogs.slint` (NewDialog, ProgressDialog, CatData), `src/dialogs.rs` (logika; state di thread_local). `main.slint` mengimpor lalu mengekspor `NewDialog, ProgressDialog, CatData` ke Rust (`export { ... }` tanpa titik koma; bila Slint menolaknya, coba pakai `;`).
  Perilaku: tombol + / permintaan ekstensi (non-video) membuka dialog Unduhan baru (URL dari clipboard terisi); cek tautan otomatis 500 ms (probe), kategori otomatis dari ekstensi, folder ikut kategori, dropdown kategori dengan hapus, kategori buatan sendiri (nama, jenis file, folder) disimpan di `settings.json` field `cats`. "Mulai unduh" membuka dialog Progres; bila selesai berubah jadi tampilan Selesai; unduhan yang selesai tanpa dialog Progres membuka dialog Selesai bila `show_done_window` aktif. Pemilih folder memakai `rfd` (bukan PowerShell).
  Berbeda dari versi Tauri: tombol minimize dialog Progres memakai minimize jendela biasa (belum ke tray), tidak ada ikon asli .exe/.msi (ikon kategori), tautan situs video hanya memberi peringatan.
  Tahap 3b: dialog Unduh video (yt-dlp, thumbnail, kualitas) + dialog Pengaturan (Umum, Unduhan, Folder, Browser/ekstensi, Tentang, autostart). Tahap 4: autostart/ekstensi tanpa PowerShell, workflow build, rapikan jadi satu proyek.

- 2026-11-20 (v0.5.0-dev, tahap 3b port native): dialog Unduh video dan Pengaturan (belum dikompilasi). Semua dialog sudah ada.
  Slint: `MediaDialog` dan `SettingsDialog` di `ui/dialogs.slint`; `ThemeCtl` (global mode tema 0/1/2) di `ui/common.slint`, diekspor lewat `main.slint`. Rust: `dialogs.rs` (open_media, open_settings, apply_theme_all), `ext.rs` (pasang ekstensi; berkas ekstensi di-embed dari `../extensions/chromium`, path relatif ke `sdm-native/src`), `sys.rs` (autostart lewat `reg.exe`, open_in_browser).
  Perilaku: tautan situs video di dialog Unduhan baru menawarkan "Unduh sebagai video / audio (MP3)" yang membuka dialog Unduh video (info yt-dlp, thumbnail JPEG/WebP didekode dengan crate `image`, kualitas mengikuti tinggi video, teks progres pemasangan alat tampil di hint). Pengaturan: Umum (tray, dialog selesai, autostart, mode gelap), Unduhan (batas kecepatan KB/MB, koneksi 1-32), Folder (folder sementara), Browser (Chrome/Edge/Brave + folder ekstensi), Tentang. Field baru `theme` ("", "light", "dark") di settings.json; kosong = ikut tema Windows.
  PowerShell sudah tidak dipakai lagi sama sekali (pemilih folder = rfd, ikon .exe dibuang).
  Tahap 4 (sisa): workflow GitHub Actions untuk sdm-native (tanpa Node/Tauri), tray untuk dialog yang diminimize (opsional), rapikan jadi satu proyek (pindahkan `sdm-native/*` ke root, perbaiki path `include_bytes!` ke `extensions/`, hapus `src-tauri/`, `src/` lama, `package.json`).

- 2026-11-20 (v0.5.0-dev, tahap 4 port native): workflow `.github/workflows/build-native.yml` (target i686-pc-windows-msvc seperti workflow Tauri, `cargo build --release` di `sdm-native/`, artifact `SmartDownloadManager.exe` + zip, tag `native-v*` untuk pra-rilis). Ikon .exe lewat `app.rc` + `embed-resource` (build.rs, hanya target Windows; `sdm-native/icons/icon.ico`). Tanpa installer: satu exe, ekstensi dan ikon tertanam.
  Folder Tauri (`src-tauri/`, `src/` lama, `package.json`, `build.yml`) SENGAJA belum dihapus: tunggu Rama menguji versi native. Setelah native lolos build dan dicoba: (1) pindahkan isi `sdm-native/` ke root (Cargo.toml, build.rs, app.rc, src/, ui/, icons/), (2) ubah `include_bytes!("../../extensions/...")` di `src/ext.rs` menjadi `"../extensions/..."`, (3) hapus `src-tauri/`, `src/` lama (HTML/JS/CSS), `package.json`, `.github/workflows/build.yml`, ganti `workspaces` di workflow native menjadi `". -> target"` dan hapus `working-directory`, (4) perbarui README. Belum dibuat: ikon tray untuk dialog yang diminimize (di native minimize = minimize jendela biasa), installer NSIS.

- 2026-11-20 (v0.5.0-dev, pembersihan): build native pertama gagal: `No exported type called 'ColorScheme' found in "std-widgets.slint"` (`ui/common.slint:1`). `ColorScheme` adalah enum bawaan Slint, bukan ekspor std-widgets; import diubah jadi `import { Palette } from "std-widgets.slint";`. Semua sisa Tauri/JS dihapus (`src-tauri/`, `src/` HTML/JS/CSS, `package.json`, workflow Tauri). Proyek native dipindah ke root, `include_bytes!` di `src/ext.rs` kini `"../extensions/..."`, workflow tunggal `.github/workflows/build.yml` (tag `v*`, pra-rilis). Belum dikompilasi di sandbox (tanpa jaringan): error Slint/Rust berikutnya mungkin muncul satu per satu dari log Actions.

- 2026-11-20 (v0.5.0-dev, build native lolos): perbaikan dari uji Rama: (1) tray `MenuEvent::set_event_handler` harus `Fn`: id menu diklon di dalam handler (E0525). (2) Tidak ada installer: ditambah `installer/installer.nsi` (NSIS: Program Files (x86), shortcut desktop + Start Menu, uninstaller, entri Add/Remove Programs; data di %LOCALAPPDATA% dibiarkan saat uninstall). Workflow membuat `SmartDownloadManager-Setup.exe` dan hanya itu yang dilampirkan ke pra-rilis (zip dan exe lepas dihapus; tanpa Artifacts). (3) Dialog muncul di pojok kiri layar: `ui::show_centered` meletakkan dialog baru di tengah jendela utama (atau tengah layar bila utama tersembunyi/minimize), dipakai semua dialog di `dialogs.rs`. Belum diuji di Windows.

- 2026-11-21 (v0.5.0-dev, update dari uji Rama): (1) Semua dialog (Unduhan baru, Progres/Selesai, Unduh video, Pengaturan) dinaikkan ke paling depan saat ditampilkan: properti Slint `top-most` -> `always-on-top`, dinyalakan lalu dilepas 600 ms kemudian di `ui::show_centered(win, Dialog::set_top_most)`. (2) Klik area kosong (TouchArea di latar `FocusScope` + pengisi sisa ruang di bawah baris daftar) memanggil `clear-selection`. (3) Pesan "Terkirim" di tombol video browser dihapus (panel langsung menutup; pesan hanya muncul bila gagal). (4) Situs lain selain yang dikenal yt-dlp: ekstensi mengirim `candidates` (src elemen `<video>` + URL media terdeteksi webRequest, m3u8/mpd diutamakan; referer = alamat iframe bila video di iframe); `dialogs::open_media` mencoba kandidat bila yt-dlp gagal membaca URL halaman, lalu memakai kandidat itu sebagai URL unduhan. Ekstensi naik ke 0.5.0 (perlu di-reload di chrome://extensions). Belum diuji di Windows.

- 2026-11-21 (v0.5.0-dev): dialog ringkas `QuickDialog` dibatalkan (bukan yang dimau Rama). Dialog Unduhan baru (`NewDialog`) didesain ulang mengikuti tampilan Tauri lama: label di kiri, kartu di kanan (ikon sesuai jenis file TANPA kotak latar, ekstensi ".EXE", ukuran), kategori tetap SATU kolom dropdown + tombol "+" (modal "Kategori baru"). Dialog ini dipakai untuk unduhan dari browser maupun tambah manual. Ikon mengikuti jenis file: `ui::file_type(nama) -> (ikon, warna)`, ikon `ui/icons/t-*.svg` (exe, zip, iso, apk, pdf, doc, xls, ppt, img, video, audio, text, code, file) didaftarkan di `Icons.get`; dipakai di kartu NewDialog, dialog Progres/Selesai (`file-tint`), dan daftar utama (`RowData.icon-tint`). Belum diuji di Windows.

- 2026-11-21 (v0.5.0-dev, revisi tampilan dari uji Rama): NewDialog diperkecil (640x284, tanpa ruang kosong), kartu ikon tanpa kotak, ikon 40px. Ikon = ikon APLIKASI yang diunduh: `peicon.rs` membaca resource ikon PE (RT_GROUP_ICON/RT_ICON) lewat HTTP Range (atau dari berkas lokal untuk unduhan selesai, `app_icon_file`); cache memori per URL di `dialogs.rs` (`icon_fetch`, `exe_icon`), dipakai di NewDialog (setelah probe, hanya .exe), Progres/Selesai, dan daftar utama (`RowData.fav/has-fav`, daftar disegarkan via `ui::refresh_main`). Bila bukan .exe/gagal/server tanpa Range: ikon jenis file (`ui::file_type`). Daftar kategori kini JENDELA TERPISAH `CatPopup` (tanpa bingkai, judul "SDM Pilih Kategori", diposisikan dari `sys::client_origin` dialog "Unduhan baru"; menutup sendiri saat fokus pindah, dipantau Timer + `sys::foreground_window`) dan "Kategori baru" juga jendela terpisah `CatNewDialog` (tengah dialog Unduhan baru), supaya tidak terpotong jendela kecil. Favicon situs tidak dipakai lagi. Belum diuji di Windows.

## 2026-11-21 Tombol unduh di video lebih redup + tag audio

- `extensions/chromium/content.js`: tombol unduh di video: terang penuh hanya saat kursor di atas tombol; samar (.32) saat kursor di atas video; hampir hilang (.1) saat kursor di luar video.
- `src/tags.rs` (baru): untuk unduhan MP3, cari artis/judul/album/tahun/sampul lewat iTunes Search API, tanam dengan ffmpeg (ID3v2.3). Bila tidak cocok, pakai tebakan dari judul video + thumbnail dipotong persegi. Gagal = unduhan tetap sukses tanpa tag.
- `src/media.rs`: `MediaInfo` +artist/track/album; hook tag setelah `find_output` di `run()`. `src/main.rs`: `mod tags;`.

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

- 2026-11-21 (v0.5.0-dev, build25 -> perbaikan): empat permintaan Rama (belum dikompilasi di sandbox, tanpa Rust):
  1. Dialog "Unduhan selesai": saat status berubah ke selesai, `render()` memanggil `ui::show_centered_force` (baru di `ui.rs`): selalu ditengahkan ulang (+ sekali lagi 80 ms kemudian karena ukuran jendela berubah) dan dinaikkan ke paling depan lewat `always-on-top` sementara, sama seperti dialog unduhan, walau tadinya diminimize/digeser.
  2. Dialog Unduhan baru, kartu jenis file: teks ekstensi 16px -> 11px dan titik dihapus (`EXE`, bukan `.EXE`) di `paint_type` (`dialogs.rs`) + `ui/dialogs.slint`.
  3. Sortir kolom di tabel utama: klik Nama File / Ukuran / Progress / Status; klik pertama naik (A-Z, kecil-besar), klik lagi turun (Z-A). Tanda panah ↑/↓ di kolom aktif. State `sort_key`/`sort_asc` di `State` (`ui.rs`), diurutkan di `refresh()` sebelum `view_ids` dibuat (jadi klik baris, seleksi, dsb tetap cocok). Komponen `SortHead` di `ui/main.slint`. Status diurutkan berdasarkan teks (abjad).
  4. Ikon baru dari `icon-v4-1.png` (bola dunia + panah hijau): `icons/icon.png`, `icons/icon.ico` (16-256), `app-icon.png`, dan ikon ekstensi (`extensions/chromium/icon16/48/128.png`); `extension-store/*.zip` dibuat ulang dari folder ekstensi. Ekstensi perlu di-reload di chrome://extensions agar ikonnya berganti.


- 2026-11-22 (v0.5.0-dev, build 27): dua permintaan Rama:
  1. Ikon app terlihat pecah/pixelated. Penyebab: ikon .exe diperkecil Slint (renderer software, tanpa mipmap) langsung dari 128 px ke 22-40 px, dan ikon kecil (32/48 px) diperbesar kasar; ikon 24-bit/8-bit juga tampil dengan latar buram karena AND mask tidak dipakai. Perbaikan: `peicon.rs` kini memakai `resize_rgba` (Lanczos3, alpha di-premultiply), mendukung DIB 4/8/24/32-bit + AND mask, master maksimal 128 px. `dialogs.rs`: `icon_buf` menyiapkan ikon 2x ukuran tampil (daftar 22 -> 44 px, progres 28 -> 56 px, dialog Unduhan baru 40 -> 80 px) dan di-cache per ukuran; `exe_icon(d, px)` kini punya parameter ukuran. Belum dikompilasi (sandbox tanpa Rust): bila gagal, cek `icon_buf`/`resize_rgba` (tipe `image::RgbaImage`, `Arc<Rgba>`).
  2. Pop-up unduh di video (`content.js`, ekstensi 0.5.1): tombol kini disisipkan di bar kontrol pemutar, di antara subtitle dan pengaturan (YouTube, video.js, Plyr, JW Player, serta heuristik barisan tombol untuk pemutar lain). Pemutar yang tidak dikenal memakai tombol bulat cadangan di sudut video. Warna biru diganti hitam transparan (menu `rgba(0,0,0,.82)`, ikon putih, hover putih transparan). Menu naik ke atas dari tombol bar; ikut pindah ke elemen layar penuh agar terlihat saat fullscreen. Diuji struktur injeksi YouTube di jsdom (urutan: subtitle | SDM | pengaturan); tampilan sebenarnya belum diuji di browser. Perlu reload ekstensi di chrome://extensions.

- 2026-11-23 (v0.5.0-dev, build 29): Rama kirim 2 gambar referensi (dialog Unduhan baru + dialog Progres/Selesai, nuansa neon gelap) dan minta: layout/UI mengikuti gambar, IKON FILE/APP JANGAN DIUBAH, ETA diganti Tanggal, dan tanggal bisa difilter.
  1. `ui/dialogs.slint`: komponen baru `NBtn` (tombol 46px, ikon + teks), `NField` (kolom teks membulat; TextInput di luar layout supaya URL panjang tidak melebarkan jendela; opsional tombol folder di dalam kolom), `NLabel` (ikon + label kiri). `NewDialog` 780x352: label berikon, tombol **Salin** di samping URL (`copy-url` -> `copy_text`), Simpan ke dengan tombol folder di dalam kolom, Kategori dropdown + tombol +, garis pemisah vertikal lalu ikon file/app (logika `fav`/`type-icon` TIDAK diubah, hanya ukuran 52px), tombol bawah "Tambahkan ke antrian" (ikon jam) / "Mulai unduh" (ikon play) / "Batal". Panah kecil di "Tambahkan ke antrian" sengaja tidak dibuat karena belum ada menunya.
  2. `ProgressDialog` 640x336 (selesai 640x208): kartu ikon membulat, lencana persen, bar 12px, "x MB dari y MB" + **tanggal** (menggantikan "n detik lagi"), baris Kecepatan / Waktu tersisa / Waktu berjalan berikon, segmen, tombol Jeda/Lanjutkan berikon. Tampilan selesai: lencana centang hijau di ikon, ukuran + tanggal selesai, folder, tombol Buka folder / Buka file. Status koneksi ("4 koneksi aktif") dipindah ke baris host.
  3. Daftar utama: kolom ETA diganti **Tanggal** (`RowData.eta` -> `date`, `fmt_date(created_at)`), bisa disortir (kunci 5). **Filter tanggal** (chip di samping jumlah file): Semua / Hari ini / Kemarin / 7 hari terakhir / 30 hari terakhir (`date_filter` di State `ui.rs`, `date_ok`).
  4. `ui.rs`: `fmt_date`, `fmt_datetime`, `tz_offset_secs` (Windows: `GetTimeZoneInformation`, tanpa crate baru). Algoritma tanggal sudah dicek terhadap Python (20.000 sampel cocok). `dialogs.rs`: `set_date_text`, ukuran+tanggal di dialog selesai, `on_copy_url`.
  5. `common.slint`: token tema baru `Th.dbg/fld/fln/neon/neon-soft` (dipakai dialog saja; jendela utama tidak berubah) + ikon glyph UI baru `grid`, `bolt`, `timer`.
  Diperiksa: semua .slint lolos kompilasi (paket Python slint 1.19) dan dirender di Xvfb (mode terang). Kode Rust belum dikompilasi (sandbox tanpa cargo): bila build gagal, cek `ui.rs` (`date_ok`, `civil_from_days`, `tz_offset_secs`) dan `dialogs.rs` (`on_copy_url`).
  Catatan: bingkai jendela tetap bawaan Windows (title bar kustom seperti di gambar belum dibuat).

- 2026-11-23 (v0.5.0-dev, build 30): revisi dari build 29 (Rama: kotak terlalu tinggi/"gembuk", teks bawah dialog dihapus, ikon app pixelated lagi):
  1. Kotak diperpendek: kolom/tombol 46/44px -> 36-38px, radius 10px, font 13-13.5px; dialog Unduhan baru 740x264, Progres 600x262, Selesai 600x166 (`ui/dialogs.slint`).
  2. Dialog Unduhan baru: baris ukuran + "N koneksi paralel" dan teks "Tautan valid · Koneksi aman HTTPS" DIHAPUS (`paint_meta` kini hanya mengosongkan `meta`; hint valid dikosongkan). Pesan galat tautan dan tawaran "Unduh sebagai video/audio" dipindah ke bar bawah (antara tombol antrian dan Mulai unduh) supaya jarak antar baris form rata. Ukuran file tetap tampil di kartu kanan.
  3. Ikon app pixelated lagi: penyebabnya di build 29 ukuran tampil ikon diubah tanpa menyesuaikan buffer (aturan: buffer = TEPAT 2x ukuran tampil karena Slint software tanpa mipmap). Kini: Unduhan baru 48px -> `icon_buf(.., 96)`; Progres dan Selesai 36px -> `exe_icon(d, 36)` (buffer 72); daftar utama tetap 22px (44). JANGAN ubah ukuran tampil ikon tanpa mengubah buffer-nya.
  Berkas berubah: `ui/dialogs.slint`, `src/dialogs.rs`, `KONTEKS-PROYEK.md`. Rust belum dikompilasi (sandbox tanpa cargo).

- 2026-11-26 (v0.5.0-dev, build 31): lima permintaan Rama (Rust/Slint belum dikompilasi di sandbox: tanpa akses crates.io):
  1. Tema tanpa biru: palet netral (abu hangat, aksen = warna tinta: hampir hitam di mode terang, hampir putih di mode gelap) di `Th` (`ui/common.slint`, token baru `Th.on-acc` untuk teks di atas aksen). Item sidebar aktif memakai latar `Th.sel`, bukan blok warna. Warna ikon jenis file TIDAK diubah (permintaan lama).
  2. Kolom/tombol lebih pendek dan sudut kecil: kontrol 30px (sebelumnya 36-42px), radius 3-4px (sebelumnya 8-21px). Dialog diperkecil: Unduhan baru 740x236, Progres 600x254 (selesai 150), Unduh video 560x392. Widget bawaan Slint (ComboBox, LineEdit, SpinBox, Switch) bergaya Fluent beraksen biru, jadi diganti komponen sendiri di `ui/dialogs.slint`: `DSwitch`, `DSeg` (pilihan segmen), `DStep` (kualitas video), `DNum` (jumlah koneksi), `NField` (kolom teks, kini punya `enabled`/`input-type`), `VCenter`. Callback `DSeg.picked` sengaja bukan `changed` (bentrok dengan sintaks `changed prop =>` Slint).
  3. Ekstensi jadi SATU file: `ext.rs` membuat `SmartDownloadManager-Extension.zip` (manifest.json di akar, tanpa kompresi) di folder data, membuka halaman ekstensi browser, lalu menampilkan file itu di Explorer. Pengguna menyalakan Mode pengembang dan menyeret .zip ke halaman ekstensi. CRX tidak dipakai: Chrome menolak CRX di luar toko (CRX_REQUIRED_PROOF_MISSING). Belum diuji di browser sungguhan.
  4. Unduh video/audio gagal "Video tidak tersedia atau bersifat pribadi" padahal publik. Penyebab: pesan itu dipakai untuk SEMUA galat yang memuat "not available", termasuk "Requested format is not available" (yt-dlp tidak mendapat format YouTube: deno/solver gagal, atau YouTube menolak karena cookie sesi browser dikirim lewat header). Perbaikan di `media.rs`: (a) YouTube dibaca dulu TANPA cookie/referer, cookie hanya percobaan kedua (`is_plain_site`, `needs_cookies`); (b) pesan galat spesifik + detail asli yt-dlp selalu ikut tampil; (c) kegagalan deno dipasang kini terlihat (`DENO_ERR`); (d) galat lengkap ditulis ke `yt-dlp-log.txt` di folder data; (e) `--no-warnings` dibuang agar peringatan JS runtime tercatat; (f) PYTHONUTF8 agar judul non-ASCII aman; (g) yt-dlp diperbarui tiap hari (sebelumnya 3 hari). Penyebab pasti di PC Rama belum terbukti: bila masih gagal, kirim isi `yt-dlp-log.txt`.
  5. Klik ganda baris tidak terjadi apa-apa: `refresh()` memakai `VecModel::set_vec` (sinyal reset, semua baris dibuat ulang tiap klik), jadi klik kedua tidak pernah sampai ke baris yang sama. Kini `sync_model` memperbarui baris di tempat. Klik ganda pada unduhan selesai = buka folder (file terpilih); yang belum selesai = dialog progres.
  6. "Buka file" memakai `ShellExecuteW("open")` (`sys::open_default`), sehingga .rar/.zip terbuka di aplikasi default (WinRAR), bukan dijelajahi Explorer (`explorer.exe <berkas>` membuka arsip sebagai folder).
- 2026-11-26 (build 32), keluhan Rama setelah build 31:
  1. Dialog "Unduhan baru" muncul sendiri saat PC baru nyala (URL github release-assets, "HTTP 618"): ekstensi mencegat unduhan lama yang dipulihkan browser saat startup. `background.js` kini mengabaikan unduhan yang `startTime`-nya lebih dari 30 detik lalu atau tidak `in_progress` (versi ekstensi 0.5.2). Probe (`engine::probe`) juga mencoba ulang tanpa header Range bila jawaban non-2xx.
  2. Ekstensi dikemas sebagai .crx (CRX3, ditandatangani kunci sendiri `extension-store/extension-key.pem`) dibuat oleh `tools/build_crx.py` dan ditanam via `include_bytes!` di `ext.rs`; .zip tetap ditulis di sebelahnya sebagai cadangan karena Chrome bisa menolak .crx di luar toko (CRX_REQUIRED_PROOF_MISSING). WAJIB jalankan ulang `tools/build_crx.py` tiap `extensions/chromium` berubah. Belum diuji di browser sungguhan.
  3. Dashboard: kolom Kecepatan diganti "Type" (ekstensi huruf besar), diletakkan sebelum Ukuran, bisa diurutkan (sort-key 6). Field `RowData.speed` menjadi `ftype`. Kecepatan total tetap di sidebar.
  4. Arsip (zip/rar/7z/gz/tar...): klik ganda membuka FILE dengan aplikasi default (WinRAR dll.); jenis lain klik ganda membuka folder. Ikon baris/dialog = ikon aplikasi default untuk ekstensi itu (`sys::assoc_icon`: AssocQueryString + SHGetFileInfo + GetDIBits); bila default-nya Explorer/tidak ada, tetap ikon oranye `t-zip`. `open_default` punya cadangan `cmd /C start` sebelum menampilkan di Explorer.
  5. Tautan ke berkas di situs video (mis. installer TikTok LIVE Studio di tiktok.com) tidak lagi dianggap video: `looks_like_file` + probe; bila server menjawab bukan text/html, tawaran video disembunyikan dan jadi unduhan biasa (`ProbeInfo.html`).
- 2026-11-26 (build 33): .crx DIBATALKAN. Diuji Rama: ekstensi .crx terpasang tetapi Chrome mengunci saklarnya di Off ("not listed in the Chrome Web Store"). Kembali ke .zip (drag ke halaman ekstensi, Mode pengembang menyala, jadi ekstensi unpacked). `ext.rs` kembali hanya menulis .zip; `include_bytes!` .crx dibuang. File `extension-store/SmartDownloadManager-Extension.crx`, `extension-key.pem` dan `tools/build_crx.py` tidak terpakai lagi dan boleh dihapus.
- 2026-11-27 (build 34): ikon aplikasi default kini berlaku untuk SEMUA jenis selain .exe (`ui::assoc_ext`, `dialogs::assoc_image`), termasuk kartu jenis file di dialog Unduhan baru (`paint_type`). Klik ganda baris selesai = buka FILE dengan aplikasi default untuk semua jenis (sebelumnya hanya arsip); folder lewat tombol/menu "Buka folder". Bila default-nya Explorer/tidak ada, ikon bawaan berwarna dipakai.

