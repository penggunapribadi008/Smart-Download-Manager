# HANDOFF — Konversi KasirKita (Capacitor/JS) → Kotlin Native (Jetpack Compose)

> Dokumen ini dibuat agar percakapan bisa dilanjutkan di chat baru tanpa penjelasan ulang.
> Pemilik proyek berbahasa Indonesia → **balas dan tulis komentar/pesan UI dalam bahasa Indonesia**.

## 1. Tujuan & aturan dari pemilik (WAJIB dipatuhi)
- Ubah aplikasi KasirKita (Android, Capacitor + HTML/CSS/JS) menjadi **aplikasi native Kotlin**.
- **Tanpa perubahan apa pun**: UI, logika, dan fitur harus sama persis dengan versi JS. Ini konversi, bukan redesign.
- Boleh bertahap (tidak harus instan). Pilihan yang disetujui: **rewrite bertahap ke Jetpack Compose**.
- **Pemilik tidak memakai Android Studio.** Semua build lewat **GitHub Actions**. Kode harus bisa dikompilasi di runner Ubuntu.
- Di sandbox Claude **tidak ada Android SDK/Gradle/kotlinc dan jaringan mati**, jadi kode tidak bisa dikompilasi di sana.
  Verifikasi dilakukan pemilik lewat GitHub Actions; mereka menempelkan log error ke chat, Claude memperbaikinya.
- **Cara kirim hasil (aturan terbaru dari pemilik, menggantikan "zip lengkap")**: kirim HANYA file yang berubah atau baru, dalam SATU folder
  (`KasirKita-update-<fase>/`, di dalam satu zip) dengan struktur path yang sama dengan proyek. Pemilik tinggal menimpa file yang sama dan
  menambah file baru. Jangan kirim seluruh proyek dan jangan kirim ulang workflow bila tidak berubah. **Selalu perbarui `HANDOFF.md`** (ikut di folder itu).
  Semua fase hidup di satu proyek Gradle.

## 2. Berkas yang harus ada di chat baru
Sandbox direset antar-chat. Minta pemilik meng-upload **dua** file:
1. `KasirKita-main.zip` — sumber asli (JS). Jadi acuan perilaku. Lihat isinya dengan `unzip -l`; ekstrak ke `/home/claude/kk`.
2. `KasirKitaNative.zip` — hasil terbaru proyek Kotlin (berisi file ini sebagai `HANDOFF.md`).
Baca `HANDOFF.md` dulu, lalu lanjut. Jangan minta pemilik menjelaskan ulang.

## 3. Sumber (JS) — fakta penting
- `appId`: `com.kasirkita.app`. Plugin Capacitor: bluetooth-serial (`@ascentio-it/capacitor-bluetooth-serial`), app, filesystem, keyboard, share, splash-screen, status-bar.
- Cloud: Firebase Auth + Firestore, project `kasirkita-online-cloud-5c5d3`; dokumen di `stores/{storeId}/{koleksi}/{id}`. (`firebase.js`, `cloud_auth.js`, `cloud_sync.js`, `firestore.rules`)
- Penyimpanan: `localforage` (IndexedDB) dengan key `kk_produk`, `kk_pelanggan`, `kk_pemasok`, `kk_grup`, `kk_transaksi`, `kk_pengeluaran`,
  `kk_katPengeluaran`, `kk_auditStok`, `kk_katStokKeluar`, `kk_hutangPemasok`, `kk_pembayaranHutangPemasok`, `kk_draftTxn`, `kk_nextId`,
  `kk_strSett`, `kk_appSett`, `kk_printSett`, `kk_katalogList`, `kk_pegawai`. Preferensi per-perangkat di localStorage `kk_deviceSett`.
- APK lama: `versionCode 76`, `versionName 1.0.0`, `minSdk 24`, `targetSdk 36`, ditandatangani keystore pemilik
  (GitHub secrets: `KEYSTORE_BASE64`, `KEYSTORE_PASS`, `KEY_ALIAS`).
- Skala: ±29.000 baris (`index.html` 8.603 baris + 28 JS). ±50 halaman (`id="page-..."` di index.html) dan ±32 modal.
- Tab bawah tetap: Home | Riwayat | FAB Kasir | Laporan | Master (`FIXED_TAB_IDS`).

### Ukuran modul JS (baris) dan fase tujuan
| JS | Baris | Fase |
|---|---|---|
| data.js, utils.js | 628, 436 | 1 (selesai) |
| navigation.js, home.js | 636, 582 | 2 |
| kasir.js, checkout.js, sukses_struk.js | 2070, 890, 1203 | 2 |
| riwayat.js, hutang.js, laporan.js, pengeluaran.js | 1340, 507, 1071, 157 | 3 |
| master.js, katalog.js, pegawai.js | 1555, 599, 777 | 4 |
| stok.js, settings.js | 1255, 1914 | 5 |
| keyboard.js, inapp-keyboard.js, datepicker.js, onboarding.js, donasi.js | 132, 1259, 350, 1005, 172 | 6 |
| firebase.js, cloud_auth.js, cloud_sync.js | 126, 484, 1296 | 7 |
File yang diabaikan oleh build lama: `*.bak` (`master.js.bak`), `_diskon_icon_b64.txt`.

## 4. Rencana fase
| Fase | Isi | Status |
|---|---|---|
| 1 | Fondasi: model, penyimpanan, harga/format/CSV, backup, tema, workflow | **Selesai — belum terverifikasi kompilasi** |
| 2a | Kerangka (topbar, sidebar, tab bawah, FAB, toast, dialog) + navigasi + Home | **Selesai — belum terverifikasi kompilasi** |
| 2b-1 | Kasir inti: kartu pelanggan, cari, mode harga, tab grup, daftar produk biasa, footer, keranjang | **Selesai — belum terverifikasi kompilasi** |
| 2b-2 | Kasir: dialog varian, eceran, berat, modifier, ubah harga/jumlah/catatan item, badge & info promo, label berat/varian di baris | **Selesai — belum terverifikasi kompilasi** |
| 2b-2b | Kasir: tampilan grid 2/3/4 kolom (`katalogView`) dan gambar produk (`tampilkanGambarProduk`, `ImageStorage`) | **Selesai — belum terverifikasi kompilasi** |
| 2b-3 | Kasir: pilih pelanggan, tambah produk cepat, draft (simpan/buka), konfirmasi keluar ke Home (`_confirmGoHome`) | **Selesai — belum terverifikasi kompilasi** (kecuali halaman `hutang-kasir`, lihat 5i) |
| 2c-1 | Checkout: halaman checkout, bayar sekarang/nanti, metode, potongan, ⚙️ pengaturan transaksi, `prosesTransaksi` (`checkout.js`) | **Selesai — belum terverifikasi kompilasi** |
| 2c-2 | Overlay Sukses + pratinjau struk (`sukses_struk.js`: `tampilkanSukses`, `buildStrukData`, `buildStruk`, `openStrukPreview`) | **Selesai — belum terverifikasi kompilasi** |
| 2c-3 | Cetak struk (Bluetooth/ESC-POS, `cetakStruk`), bagikan (`shareStruk`, `strukAsImage`), auto-print | **Selesai — belum terverifikasi kompilasi dan BELUM diuji dengan printer sungguhan** |
| 3a | Komponen UI bersama + Date Picker + Pengeluaran & Kategori Pengeluaran | **Selesai — belum terverifikasi kompilasi** |
| 3b | Hutang Pelanggan (daftar, detail, cicil, bayar semua, riwayat bayar) | **Selesai — belum terverifikasi kompilasi** |
| 3c-1 | Riwayat: daftar + filter + ringkasan + detail + catatan/tanggal/batalkan | **Selesai — belum terverifikasi kompilasi** |
| 3c-2 | Riwayat: edit item & harga, tambah/kurangi produk, ganti pelanggan, bayar hutang dari riwayat (dengan potongan) | **Selesai — belum terverifikasi kompilasi** (kurangi-item modal tidak dipindah: kode JS mati, lihat 5n) |
| 3d | Laporan + Laporan Detail | |
| 4 | Master Data (produk, pelanggan, pemasok, grup, promo, potongan, metode), Katalog, Pegawai | |
| 5 | Stok (masuk/keluar/audit), Pengaturan, Pengaturan Struk | |
| 6 | Printer Bluetooth (ESC/POS, mode gambar), keyboard in-app, datepicker, onboarding, donasi | |
| 7 | Firebase Auth + Cloud Sync | |

## 5. Yang sudah dibuat (Fase 1) — proyek `KasirKitaNative`
Paket `com.kasirkita.app`, Kotlin 2.0.21, AGP 8.7.3, Gradle 8.9 (dipasang oleh `gradle/actions/setup-gradle`, tidak ada `gradlew`), Compose BOM 2024.12.01, minSdk 24, compileSdk/targetSdk 35.
| File | Isi | Padanan JS |
|---|---|---|
| `data/Serializers.kt` | `NumSerializer`, `LenientLong/IntSerializer`, `KkJson`, `KkJsonPretty` | — |
| `data/Models.kt` | Produk, Varian, Pelanggan, Transaksi, TxnItem, KeranjangItem, DraftTxn, AuditStok, Pegawai, Akses, Promo, Potongan, NextId, dst. | objek di data.js/master.js/checkout.js |
| `data/Settings.kt` | AppSett, StrSett, PrintSett, DeviceSett, `FIXED_TAB_IDS` | appSett/strSett/printSett/_deviceSett |
| `data/JsonStore.kt` | file JSON per key, tulis atomik, file rusak di-rename `.corrupt-*` | localforage |
| `data/KasirRepository.kt` | StateFlow semua koleksi, `loadAll`, `saveDirty` (debounce 800 ms), `flush`, lookup `getProd/getPel/getPemasok/getGrup`, `getPegawaiAktif`, `validateNextId`, cart auto-save/restore, WAL | data.js |
| `data/Backup.kt` | `buildBackupJson`, `restoreBackupJson` (format **v5.1**, sama dgn JS), `defaultBackupName`, `sanitizeBackupName` | exportData/importData |
| `logic/Format.kt` | `jsRound`, `fmt`, `fmtFull`, `fmtNum`, `fmtTanggal`, `parseTanggal` | utils.js |
| `logic/Pricing.kt` | `getHarga`, `bulatHarga`, `totalK`, `totalKFinal`, `hitungDiskon`, `hitungPajak`, `totalHutangPel`, `setHargaKhususPelanggan` | utils.js |
| `logic/Csv.kt` | `buildProdukCsv`, `parseProdukCsv`, `previewProdukCsv`, `applyProdukCsv` | data.js CSV |
| `ui/theme/Theme.kt` | `KasirColors` terang/gelap dari CSS `:root`, `KasirShapes` (r=16dp, rs=10dp), `KasirKitaTheme(darkMode)` | variabel CSS index.html |
| `KasirKitaApp.kt`, `MainActivity.kt` | Application memegang `repo`; layar sementara "FoundationCheck"; `onStop` memanggil `flush()` | — |
| `res/drawable/ic_*.xml` | 23 ikon vektor berwarna (disalin dari `kasirkita_icons_warna/android`) | — |
| `src/test/*` | FormatTest, PricingTest, DataTest — nilai acuan format dihitung dari JS asli via Node | — |
| `.github/workflows/build-kotlin.yml` | Job `test` + job `build`; versionCode = 1000 + nomor run; tanda tangan pakai 3 secret yang sama; tag `v*` → Release | build-release.yml lama |

## 4b. PENTING — keamanan data & cara menguji
- `applicationId` sementara = `com.kasirkita.app.kotlin` (terpasang BERDAMPINGAN dengan aplikasi lama `com.kasirkita.app`). Aplikasi Kotlin menyimpan data sendiri (file JSON) dan TIDAK bisa membaca data aplikasi lama; jangan menimpa aplikasi lama sebelum konversi selesai. Di akhir: kembalikan ke `com.kasirkita.app` (keystore sama, versionCode > 76).
- Aplikasi Kotlin baru mulai KOSONG. Belum ada UI untuk memasukkan data: `Backup.kt` (restore backup v5.1) sudah ada tetapi belum ada tombolnya (Pengaturan = Fase 5) dan Master Data (tambah produk) = Fase 4. **SUDAH ADA: layar sementara "Backup & Restore"** (`ui/settings/BackupRestoreScreen.kt`, halaman `settings`, dari sidebar "Cloud & Backup" atau tombol Backup di Home) — impor file backup `.json` v5.1 dari aplikasi lama untuk menguji semua halaman dengan data nyata. Diganti halaman Pengaturan lengkap di Fase 5.

## 5b. Fase 2a — yang sudah dibuat
| File | Isi | Padanan JS |
|---|---|---|
| `nav/Pages.kt` | judul halaman, RBAC per halaman, halaman akar, halaman tanpa bottom bar, tujuan tombol kembali | `PAGE_TITLES`, `_PAGE_AKSES`, `goBack`, `renderBottomTab` |
| `nav/AppNav.kt` | `go()`, `goBack()`, `onSystemBack()` (modal → sukses → sidebar → kembali/keluar), `onTabClick`, `onFabKasirClick`; id halaman SAMA dengan JS (string) | navigation.js |
| `nav/UiBus.kt` | toast (maks 3, 2,5 dtk), `showConfirm`, modal keluar, status sidebar, daftar modal terbuka | `showToast`, `showConfirm`, `showExitConfirm` |
| `ui/shell/AppShell.kt` | topbar (gradien, varian Home lebih gelap), sidebar, tab bawah + FAB Kasir (besar di Home, kecil di halaman lain, badge jumlah item), petunjuk FAB sekali tampil, toast, dialog | index.html + CSS |
| `ui/home/HomeScreen.kt` | sapaan, kartu omzet, menu cepat 4 kolom, kartu draft, kartu stok (ringkas/lebar + modal semua), transaksi terbaru, pengingat backup; landscape ≥700dp 2 kolom; seluruh isi berskala 0,9 (CSS `zoom:.9`) | home.js + CSS home-v3 |
| `logic/HomeLogic.kt` | statistik hari ini, stok menipis/habis, transaksi terbaru, menu, draft, pengingat backup | home.js |
| `ui/icons/KkIcons.kt` | ikon dibuat OTOMATIS dari SVG asli (circle/ellipse/rect → path) | home.js, navigation.js, index.html |
| `ui/icons/SvgIcon.kt` | menggambar ikon garis 24×24 | — |
| `MainActivity.kt` | edge-to-edge, `BackHandler`, routing halaman; halaman selain Home masih `PlaceholderPage` | — |
| `tools/css_extract.py` | alat bantu: `python3 tools/css_extract.py '<regex selektor>'` mencetak aturan CSS dari index.html (nomor baris, @media). Aturan yang lebih bawah menimpa yang di atas (v2 baris 4193, v3 baris 5054) — **ambil yang terakhir**. | — |

### Pengait (hook) di `AppNav` yang HARUS diisi fase berikutnya
`confirmGoHomeHook` (`_confirmGoHome`, kasir), `openDraftsHook` (`bukaModalDraft`, kasir), `suksesIsOpen`/`suksesClose` (`tutupSukses`),
`openTxnDetailHook` (`openTxnDetail`, riwayat — sementara fallback `go("riwayat")` seperti JS), `gantiAkunHook` (`bukaModalGantiAkun`, pegawai),
`exportBackupHook` (`doExportBackup`, settings), `logoutHook` (`_doLogout`, cloud). Variabel bersama: `priceMode`, `addToTxnId`, `resetKasirIntent`,
`sidebarReturnPage`, `stokMode`, `katalogEditIsNew`.

### Temuan JS penting dari Fase 2a
- Warna/ukuran Home memakai CSS **v3** (baris 5054+) yang menimpa v2; `hqg-item` transparan tanpa kartu; `#page-home .home-v2-wrap { zoom: .9 }`.
- Area status bar & bar navigasi sistem digambar gradien utama (div `position:fixed`), apa pun halamannya.
- Tombol Back Android: urutan = keyboard in-app → semua modal → overlay sukses → sidebar → `goBack()` / konfirmasi keluar (settings.js).
- `checkAkses`: tanpa pegawai → true; owner atau `akses.aksespenuh` → true; selain itu `akses[key]`.
- `Produk.stok` bisa `undefined` (produk tanpa stok) → model `Double?`; Home melewatinya. `appSett.minStok || 5`.
- Home membaca `draftTxn[0].pelNama` (bukan `namaPelanggan`), jadi teks draft hampir selalu "Lanjutkan draft terakhir" — dipertahankan.
- `fmtRp`/`fmtRpFull` di home.js menimpa global dan berformat **tanpa spasi** ("Rp1.248.000"); format dengan spasi hanya `fmt()` di utils.js.
- DeviceSett bertambah: `homeShowStok`, `homeShowTrx`, `fabHintSeen`.
- Belum ditiru (menyusul): bayangan lembut tab bawah, animasi mengambang petunjuk FAB, filter terang ikon menu Home pada mode gelap, indikator cloud di sidebar, font Plus Jakarta Sans/DM Mono, Bluetooth, keyboard in-app.

## 5c. Fase 3a — yang sudah dibuat
Urutan fase diubah atas permintaan pemilik: **Fase 3 dikerjakan sebelum 2b (Kasir) dan 2c (Checkout)**. Kasir/Checkout/Sukses masih menunggu;
akibatnya aplikasi baru belum bisa MEMBUAT transaksi (data lama masuk lewat Restore backup).
Date Picker (semula Fase 6) dimajukan ke Fase 3 karena dipakai form Pengeluaran, filter Riwayat, dan Laporan.
| File | Isi | Padanan JS |
|---|---|---|
| `ui/components/KkComponents.kt` | `ListHeader`, `KkButton` (Default/Primary/Red/Green, small, footer), `FormSection/FormField/FInput/CurrencyInput/FSelector`, `FormFooter`, `EmptyState`, `FabAdd`, `SwipeItem` (+`SwipeState`), `LiInfo`, `KkModal`, `ModalTitle`, `CsOpt`, `PromptDialog`, `rememberCompact()` | CSS umum index.html + settings.js (swipe) |
| `ui/components/DatePickerDialog.kt` | kalender 3 mode (hari/bulan/tahun), header hijau, tombol Hari Ini/Batal/Pilih | datepicker.js |
| `ui/pengeluaran/PengeluaranScreens.kt` | `PengeluaranListScreen`, `PengeluaranFormScreen`, `KatPengeluaranListScreen`, `KatPengeluaranFormScreen` | pengeluaran.js |
| `logic/PengeluaranLogic.kt` | urutan, teks baris, `waktuDariTanggal`, format tanggal date picker, `idCollator` (localeCompare) | pengeluaran.js |
Cara memakai komponen di fase berikutnya: lihat `PengeluaranScreens.kt` sebagai contoh daftar (SwipeItem + FabAdd), form (FormSection/FormField/FormFooter), modal (KkModal/CsOpt), dan date picker.
Navigasi tambahan di `AppNav`: `titleOverride` (judul topbar dinamis, reset tiap pindah halaman), `editPengeluaranId`, `editKatPengeluaranId`, `pengeluaranLimit`.

### Ukuran font form/daftar
Mayoritas ponsel (lebar ≤ 540dp) memakai varian `@media(max-width:540px)` (f-label 11sp, f-input 13sp tinggi 36dp, btn 12sp, li-name 13sp, li-sub 11sp, list-title 13sp); komponen memilihnya lewat `rememberCompact()`.

### Bug JS yang SENGAJA diperbaiki (dicatat agar tidak membingungkan)
1. Tombol "+" pengeluaran dan "+ Tambah" kategori tidak mereset id edit → bisa membuka form edit bekas sebelumnya. Sekarang selalu form baru.
2. Tanggal pengeluaran dari date picker tersimpan "DD/MM/YYYY" sehingga `new Date(tanggal)` = NaN dan `waktu` hilang. Sekarang `waktu` tetap dihitung (UTC tengah malam). Teks `tanggal` tetap disimpan seperti JS (bisa "YYYY-MM-DD" atau "DD/MM/YYYY").
3. Date picker di JS tidak tertutup tombol Back (halaman di belakang ikut berpindah). Sekarang Back menutup date picker.
4. `prompt()` bawaan browser diganti `PromptDialog`.
Edit pengeluaran tidak mengubah `waktu` (sama dengan JS).

## 5d. Fase 3b — Hutang Pelanggan
| File | Isi | Padanan JS |
|---|---|---|
| `logic/HutangLogic.kt` | `hutangKey`, `buildHutangList`, `findHutangGroup`, `riwayatNota`, `riwayatPelanggan`, `bayarNota`, `bayarSemua`, `previewBayar`, `metodeHutangList`, `avInisial`/`avWarna`, `tglIdNumerik` | hutang.js, kasir.js (avatar) |
| `ui/hutang/HutangScreens.kt` | `HutangListScreen` ('hutang'), `HutangDetailScreen` ('hutang-detail'), modal Bayar/Metode/Riwayat, `bukaDetailHutang(nav, repo, id)` | hutang.js + CSS hd-*, mbh-*, mmh-*, mrh-* |
| `ui/icons/KkIcons.kt` | ditambah `hdChev/hdWallet/hdReceipt/hdClock/hdArrowIn/hdOk` | `_hdIc` |
| `ui/components/KkComponents.kt` | ditambah `SearchField`; `KkModal` kini punya `radius` & `contentPadding` | — |
Hook baru di `AppNav`: `openStrukPreviewHook` (`openStrukPreview`, tombol "Struk"), `tampilkanSuksesHook` (`tampilkanSukses`, "Struk gabungan"); keduanya dipasang fase Checkout/Struk. Sementara tombolnya menampilkan toast info.
Halaman `hutang-kasir` sudah ada (lihat 5m: rute memakai `HutangDetailScreen` yang sama). Sisa: setelah bayar hutang JS memanggil ulang `pilihPelangganKasir(selPelId)` (sinkron harga keranjang); di Kotlin chip hutang di Kasir sudah reaktif terhadap `transaksi`, sinkron harga tidak dipanggil.
Detail penting: daftar hutang tidak bisa digeser-hapus (di JS `swipe-item` tanpa tombol hapus); layout lebar mulai ≥751dp (2 kolom); tanggal riwayat bayar tersimpan `toLocaleDateString('id-ID')` = "5/11/2026" (tanpa nol di depan); `Umum` selalu di atas daftar; kelebihan uang pada cicilan dicatat di `riwayatBayar[].diterima` (hanya sebesar sisa yang dicatat sebagai pembayaran).
Cloud: setelah bayar JS mengunggah tiap transaksi yang berubah (`uploadSingleItemToCloud`) — belum ada (Fase 7); id yang berubah tersedia di `BayarHasil.changedIds`.

## 5e. Fase 3c-1 — Riwayat Transaksi
| File | Isi | Padanan JS |
|---|---|---|
| `logic/RiwayatLogic.kt` | `RiwayatFilter`, `filterRiwayat` (periode/rentang tanggal/pelanggan/kasir + aturan akses), `hitungDayStats`, `rwBadge`, `rwAvatar`, `ringkasItem`, `batalkanTransaksi` (kembalikan stok), `gantiCatatan(Internal)`, `gantiTanggalTransaksi`, `persenBayar` | riwayat.js |
| `ui/riwayat/RiwayatScreens.kt` | `RiwayatScreen` ('riwayat'; ≥640dp = daftar kiri + detail kanan), `TxnDetailScreen` ('txn-detail'), `TxnDetailContent`, modal Filter (+ pemilih pelanggan/kasir + date picker), menu Pengaturan transaksi, dialog catatan/catatan internal/ganti tanggal, konfirmasi batalkan | riwayat.js + CSS rw2-*, rwf-* |
| `data/Serializers.kt` | `WaktuSerializer`: `waktu` boleh angka atau teks ISO (dipakai Transaksi, RiwayatBayar, Pengeluaran, AuditStok) | — |
| `data/Models.kt` | `Transaksi.dicetak` ditambah | — |
| `AppNav` | `riwayatFilter`, `riwayatLimit`, `txnDetailId`, `rwSettingsId`, `riwayatWide`, `openTxnDetail(id)`; `openTxnDetailHook` kini dipasang di MainActivity (Home → detail transaksi) | — |
Ringkasan di header mengikuti hari yang sedang terlihat di daftar (indeks item paling atas LazyColumn).
**3c-2 sudah dikerjakan** (lihat 5n): tombol-tombol di detail transaksi kini membuka dialog sungguhan.
### Bug JS lagi yang diperbaiki
5. "Ganti Tanggal" menyimpan `waktu` sebagai TEKS ISO → transaksi itu hilang dari statistik Home & filter. Sekarang angka; data lama bertipe teks dibaca benar (`WaktuSerializer`) dan ditulis ulang sebagai angka.
6. `confirm()` bawaan browser pada "Batalkan transaksi" diganti dialog konfirmasi aplikasi.
Pengingat: jam hasil Ganti Tanggal berformat "HH:mm" (titik dua), sedangkan jam transaksi normal mengikuti `toLocaleTimeString` — keduanya tampil apa adanya.

## 5f. Fase 2b-1 — Kasir inti
Urutan diubah (usulan Claude, agar aplikasi cepat bisa dipakai transaksi): Kasir/Checkout dikerjakan SEBELUM sisa Riwayat (3c-2) dan Laporan (3d).
| File | Isi | Padanan JS |
|---|---|---|
| `logic/KasirLogic.kt` | `ubahK` (stok, harga grosir/promo, satuan lain bertingkat, bulatkan, harga custom), `stepItem`, `kurangiProduk`, `minusK`, `qtyDiKeranjang`, `stokBadges`/`stokTampil`, `hargaTampil`/`bandingHarga`, `filterProduk` (`baseCollator`), `repriceCart` (ganti mode Konsumen/Reseller), `totalTampil`, `cartKeys` | kasir.js, utils.js |
| `ui/kasir/KasirScreen.kt` | halaman 'kasir': kartu pelanggan (+ chip hutang), cari, segmen Konsumen/Reseller (tampil bila `appSett.fiturReseller`), tab grup, baris produk (avatar, harga berwarna, badge stok, qty, tombol −), footer hijau (total, jumlah item, "Dibulatkan", Draft, Bayar), lembar keranjang (<680dp) / panel keranjang kanan (≥680dp) | kasir.js + CSS kv2 (`--kv2-primary #0a7a66`) |
| `AppNav` | `kasirGrupId` | `activeGrupId` |
Asumsi yang perlu dicek di perangkat/JS asli: (1) chip "Hutang" menampilkan JUMLAH nota belum lunas; (2) segmen harga hanya tampil bila `fiturReseller` true; (3) ambang layar lebar 680dp; (4) ketuk baris produk = tambah 1 (tidak ada tombol "+" terpisah); (5) warna harga lebih mahal dari harga umum = hijau #16a34a.
Item keranjang produk biasa hanya `{harga, qty, _hargaCustom}` (tanpa nama/prodId) — nama diturunkan dari key; format ini yang dibaca Checkout.
Belum (lihat 5g–5m untuk yang sudah selesai): sebelumnya pilih pelanggan (`go("pilih-pelanggan")` masih placeholder), draft, tombol Bayar → `go("checkout")` (placeholder sampai Fase 2c).

## 5g. Fase 2b-2 — Dialog kasir (varian, eceran, berat, modifier, ubah item, promo)
| File | Isi | Padanan JS |
|---|---|---|
| `logic/KasirPicker.kt` | `aksiTambah` (urutan berat → varian → eceran → modifier → langsung), `ubahKEcer`, `ubahVarian`, `ubahKVarian`, `hargaVarianKemasan`, `beliBerat`, `hitungModifier`, `tambahDenganModifier`, `simpanEditItem`, `promoTerjadwalAktif`/`teksDiskon`/`hargaSetelahDiskon`, `jsKeyOrder` | kasir.js `tambahProdukKasir`, `ubahKEcer`, `ubahVarian`, `ubahKVarian`, `konfirmasiBeliBerat`, `konfirmasiModifier`, `addModifiedToCart`, `_getPromoDiskonBadge`; checkout.js `editItemKasir` |
| `ui/kasir/KasirDialogs.kt` | `VarianPickerDialog` (tab Eceran/Kemasan, baris "Tanpa varian"), `EcerPickerDialog`, `BeratPickerDialog`, `ModifierPickerDialog`, `EditItemDialog` (+ `CatatanItemDialog`), `DiskonInfoDialog`; gaya CSS `dk-*` (index.html 5450–5496) | `showVarianPicker`, `showEcerPicker`, `showBeratPicker`, `showModifierPicker`, `modal-edit-co`, `modal-catatan-item`, `showDiskonInfo` |
| `ui/kasir/KasirScreen.kt` | state dialog (`KasirDialog`), snapshot keranjang untuk Batal/✕ (`_dkSnapshot/_dkRestore`), baris produk: chip "N varian", ikon promo, label ⚖️ berat (tanpa tombol −), keranjang: ketuk item → dialog, tag modifier, catatan, harga berwarna | `tambahProdukKasir`, `bukaItemKeranjang`, `_cartRowHtml`, `renderProdukList` |
| `data/Models.kt` | `KeranjangItem` + `_isBerat`, `_berat`, `_satuanBerat`, `_hargaPerSatuan` | `konfirmasiBeliBerat` |
| `logic/KasirLogic.kt` | `stepItem` kini meneruskan `id_vN(_ec)` ke `ubahVarian` dan `id_ec` ke `ubahKEcer`; `without`/`withItem` jadi `internal` | `stepItemKeranjang` |
| `res/drawable-nodpi/ic_diskon.png` | ikon diskon (dari `diskon_icon.js`, 144 px) | `_DISKON_ICON_SRC` |
| tes | `KasirPickerTest.kt` (baru; nilai acuan dihitung dengan Node dari rumus asli kasir.js) dan perbaikan `KasirLogicTest.stepItemDanKurangi` | — |

Perilaku penting yang dipertahankan: perubahan di dialog varian/eceran langsung masuk keranjang, Batal/✕ memulihkan snapshot, "Tambah ke keranjang" menyimpannya;
`ubahKEcer(isEcer=true)` menghapus lalu membuat ulang baris `id_ec` (pindah ke akhir `keranjangOrder`) dengan harga rata-rata (kemasan penuh + satuan lain bertingkat + sisa × `hargaEcer`);
`stok` yang tidak ada (`null`) tidak memblokir `ubahKEcer`; ketuk item berat di keranjang membuka dialog berat (menambah baris BARU, bukan mengedit); simpan di dialog ubah item
memberi `_hargaCustom` dan, bila `hargaVarian` mati, menyebarkan harga ke varian lain produk yang sama (kecuali baris eceran/satuan lain).

Perbedaan SENGAJA dari JS (bug/ketidakwajaran JS yang tidak ditiru):
1. Harga varian saat `hargaVarian` aktif dan TIDAK ada pelanggan: di JS `selPelId && getPel(...)?.harga?.[…]` bernilai `null` (bukan `undefined`) sehingga harga varian menjadi null/0. Di Kotlin dianggap "tidak ada harga khusus" → harga varian → harga dasar.
2. Pratinjau total di dialog berat di JS tertulis "Total: Rp Rp 12.000" (`fmt()` sudah memuat "Rp"); di Kotlin cukup satu "Rp".
3. Tombol − di baris produk memanggil `kurangiProduk` (item terakhir produk itu: biasa/varian/eceran), sesuai `kurangiProdukKasir` di JS. Sebelumnya (2b-1) salah memakai `minusK`.
4. Tombol − tidak ditampilkan untuk produk berat (`isBerat`), seperti JS.

Kode JS yang TIDAK dipindah karena tidak pernah dipanggil di UI: `tapProd` + dialog `modal-ubah-produk` (`upChangeQty`, `recalcUbahHarga`, `konfirmasiUbahProduk`, `_batalUbahProduk`), `plusK` (memanggil `beliEcer` yang tidak ada), `ubahKSatuanLain`, `pilihVarian`, `showVarianPickerMode`.
`openResellerSetup` (modal "Harga Jual Default") dipanggil dari Pengaturan → dikerjakan di Fase 5.

Grid dan gambar produk: lihat 5h (2b-2b). Chip "N varian" di mode DAFTAR sudah dikoreksi menjadi teks polos kecil (CSS `.pi-vchip`). Belum: tombol "Muat Lebih Banyak" (paginasi 60 baris; di Compose `LazyColumn` sudah malas, jadi mungkin tidak perlu), `keyboard-open`/fokus pencarian.
Belum (2b-3): pilih pelanggan, tambah produk cepat, draft. Tombol Bayar → `go("checkout")` masih placeholder sampai 2c.
Asumsi yang perlu dicek di perangkat: gaya chip "N varian" dan tag modifier (CSS `.pi-vchip`, `.co-mod-tag`, `.cr-note` tidak dibuka); warna baris `.dk-row.on` di mode gelap; tinggi dialog varian dengan banyak varian (dialog memakai `KkModal` yang menggulir seluruh isi, bukan hanya daftar).

## 5h. Fase 2b-2b — Grid & gambar produk
| File | Isi | Padanan JS |
|---|---|---|
| `data/ProductImages.kt` | `ProductImages.load` (data URI atau file `<filesDir>/images/<nama>`, cache LRU, sampel ≤ ~600 px), `safeImageName`, `imageSampleSize` | `ImageStorage.getProductImageSrc` (utils.js) |
| `ui/kasir/ProductImage.kt` | `rememberProductImage` — muat di thread I/O, hanya untuk item yang tampil (LazyColumn/LazyGrid) | `loadProductImages` + IntersectionObserver |
| `ui/kasir/KasirScreen.kt` | `LazyVerticalGrid` untuk `katalogView` 2–4 (4 kolom hanya ≥600dp, di HP jadi 3); `ProdCard` (gambar persegi + lencana: − kiri-atas, qty kanan-atas, "N varian" kiri-bawah, badge stok kanan-bawah, ikon promo); `ProdThumb` (foto atau inisial) dipakai juga di mode daftar; jarak antar baris daftar 7dp (CSS `gap:7px`) | `renderProdukList` + CSS `#prod-list.grid-view` |
| `ProductImagesTest.kt` | tes nama file aman dan ukuran sampel | — |

Aturan: foto tampil hanya bila `deviceSett.tampilkanGambarProduk` (default mati) dan `Produk.gambar` terisi; selain itu inisial di atas warna avatar.
**PENTING (data):** backup JSON hanya menyimpan NAMA file gambar, bukan isinya. File gambar lama ada di folder data aplikasi LAMA (`Directory.Data/images`) dan TIDAK ikut terbawa ke aplikasi baru (id aplikasi berbeda) —
foto berupa nama file baru tampil setelah file-nya ada di `<filesDir>/images/` (Fase 4 Master Data akan menyimpan foto baru ke sana: crop tengah persegi, 300×300, JPEG kualitas 0,8, nama `prod_img_<id>_<waktu>.jpg`). Foto berupa data URI langsung tampil.
Perilaku JS yang ikut: di grid, ikon promo (kiri-atas, 32dp) menutupi tombol − pada produk yang sedang promo dan ada di keranjang (z-index JS: promo 4 > tombol − 2) — tidak diubah.
Belum: tombol "Muat Lebih Banyak" (paginasi 60 baris; `LazyColumn`/`LazyVerticalGrid` sudah malas), pengaturan untuk mengubah `katalogView`/`tampilkanGambarProduk` (UI-nya di Pengaturan, Fase 5; sementara nilai dibaca dari `deviceSett` hasil restore backup).
Asumsi yang perlu dicek di perangkat: tampilan grid (CSS kv2 baris 5430–5593 dibaca; bayangan badge stok tidak ditiru), chip "N varian" di grid putih 85%.

## 5i. Fase 2b-3 — Pilih pelanggan, draft, tambah produk cepat
| File | Isi | Padanan JS |
|---|---|---|
| `ui/kasir/PilihPelangganScreen.kt` | halaman 'pilih-pelanggan': cari, tombol ＋ (→ `form-pel-add`, set `nav.pelFromKasir`), isian "nama sementara" + tombol Pilih ›, daftar urut nama (hutang merah), "Muat Lebih Banyak" (+50); memilih → `selPelId`, `nav.tempPelNama`, `repriceCart` (syncKeranjangHarga), `go("kasir")` | kasir.js `renderPilihPelPage`, `pilihPelangganKasir`; `#page-pilih-pelanggan` |
| `logic/KasirDraft.kt` | `buatDraft` (total tanpa pembulatan), `waktuLokalId` (= `toLocaleString('id-ID')` → "5/3/2026, 07.04.09"), `namaPelangganDraft`, `urutanDraft`, `cartDariDraft` | `simpanDraftAktif`, `renderDraftList`, `_loadDraft` |
| `ui/kasir/DraftActions.kt` | `konfirmasiSimpanDraft`, `simpanDraftAktif` (kosongkan keranjang, `saveAll`, ke Home), `lanjutkanDraft` (bila keranjang terisi: tawarkan simpan dulu), `hapusDraft`; dialog `DraftListDialog` (modal-draft) dan `KasirHomeConfirmDialog` (modal-kasir-home: Kembali Ke Home / Batal / Simpan Draft) | kasir.js draft; navigation.js `_confirmGoHome` |
| `logic/ProdukCepat.kt` + `ui/kasir/TambahProdukCepatScreen.kt` | form produk cepat (foto, nama, harga, harga khusus pelanggan, grup, jumlah, varian) → produk baru + item keranjang key id polos | `renderFormProdukCepat`, `simpanProdukCepat` |
| `data/ProductImages.kt` | + `decodeUri` (EXIF), `saveFromUri` (potong tengah persegi, 300×300, JPEG 80 → `<filesDir>/images/prod_img_<id>_<waktu>.jpg`; gagal tulis → data URI), `namaFileGambar` | `ImageStorage.saveProductImage` |
| `nav/AppNav.kt` | + `tempPelNama` (dikosongkan saat keranjang dibersihkan), `pelFromKasir`, `showDrafts`, `showKasirHome` | `window._tempPelNama`, `_pelFromKasir` |
| `MainActivity.kt`, `ui/shell/AppShell.kt` | rute `pilih-pelanggan`, `tambah-produk-cepat`; `openDraftsHook` dan `confirmGoHomeHook` dipasang; dialog draft/konfirmasi dirender di AppShell (zIndex 30, di bawah toast/konfirmasi) | — |
| `ui/kasir/KasirScreen.kt` | tombol draft → `konfirmasiSimpanDraft`; kartu pelanggan memakai nama sementara bila ada dan menolak ganti pelanggan saat `addToTxnId` terisi | `syncPelLabel`, `bukaPilihPelangganKasir` |
| tes | `KasirDraftTest`, `ProdukCepatTest`, `ProductImagesTest` (+nama file) | — |

Perbedaan SENGAJA dari JS:
1. Tambah produk cepat menyimpan juga `pelanggan` dan `nextId` (JS hanya `produk, keranjang, appSett` → harga khusus pelanggan dan penaikan id produk bisa hilang setelah restart). Jumlah kosong/0 dianggap 1 (JS membiarkan NaN).
2. Isian "nama sementara" diisi awal dengan `nav.tempPelNama` (di JS isi elemen input bertahan antar kunjungan).

Catatan penting:
- Halaman `tambah-produk-cepat` TIDAK punya tombol pembuka di aplikasi JS (`openTambahProdukCepat` tidak dipanggil dari mana pun); halaman tetap dibuat dan bisa dibuka lewat `nav.go("tambah-produk-cepat")` bila nanti ditambahkan tombolnya.
- Home → kartu draft kini membuka `DraftListDialog` (lewat `openDraftsHook`). Draft lama dari backup tampil dengan `namaPelanggan`/`waktu` aslinya.
- `form-pel-add` masih placeholder (Master Data, Fase 4). Saat dikerjakan: setelah simpan, bila `nav.pelFromKasir` true → set false dan `go("pilih-pelanggan")`, selain itu `go("form-pel-list")` (master.js `simpanPelanggan`).
- Mode "tambah item ke transaksi yang sudah ada" (`addToTxnId`) hanya dijaga di kartu pelanggan; alurnya sendiri belum ada (Riwayat/Checkout).
- Halaman `hutang-kasir` dikerjakan setelah 2c (lihat 5m).
- Asumsi yang perlu dicek di perangkat: tampilan `DraftListDialog` (padding 32dp seperti CSS, bisa terasa sempit di HP kecil), tinggi tombol di `KasirHomeConfirmDialog`, tampilan sticky header pencarian di Pilih Pelanggan, foto dari galeri (butuh `GetContent`; izin tidak diperlukan).

## 5j. Fase 2c-1 — Checkout
| File | Isi | Padanan JS |
|---|---|---|
| `logic/CheckoutLogic.kt` | `urutanKunciKeranjang`, `barisCheckout` (+A-Z), `kolomCheckout` (Kemasan/Eceran/⚖ Berat), `ringkasanTotal`, `infoSisa`, `labelPotongan`, `daftarMetode`, `buatTransaksi` (items + HPP, diskon, pajak, pembulatan, mode/metode, tanggal pilihan), `kurangiStokTxn`, `simpanHargaCustomPelanggan` | `renderCheckout`, `hitungSisa`, `prosesTransaksi` |
| `nav/CheckoutState.kt` (+ `AppNav.co`) | keadaan yang di JS global: `coSortAZ`, `_activePotongan`, `selMetode`, isi catatan, `_coPendingSettings` (pelanggan/tanggal/catatan internal); `reset()` dipanggil setelah transaksi dan saat keranjang dibersihkan | variabel global checkout.js |
| `ui/checkout/CheckoutScreen.kt` | halaman 'checkout': daftar item (kolom bila ≥2 jenis), baris catatan transaksi, footer (total + rincian sub/pajak, isian bayar + kotak Kurang/Kembalian/Pas, tab Bayar Sekarang/Nanti bila `tundaBayar`, tombol metode/potongan bila `nonTunai`/`potonganAktif`, numpad hanya di layar lebar, Batal/Selesaikan); dialog: ubah item (memakai `EditItemDialog` Kasir), catatan transaksi, metode, potongan kustom, ⚙️ pengaturan, pilih pelanggan, catatan internal | `#page-checkout`, `editItemCo`, `setModeBayar`, `openCatatanDialog`, `renderMetodePopup`, `openPotonganModal`, `openCheckoutSettings` |
| `MainActivity.kt` | rute `checkout` | — |
| `CheckoutLogicTest.kt` | total/diskon/pajak/pembulatan, sisa, kolom, transaksi sekarang/nanti, HPP, stok, harga khusus pelanggan | — |

Alur Selesaikan: konfirmasi → `buatTransaksi` → `nextId.txn++` → `transaksi` (di depan) → kurangi stok → harga custom ke profil pelanggan (bila ada pelanggan dan `ubahHarga`) → keranjang & `co` dikosongkan,
`tempPelNama` dikosongkan, `priceMode` kembali ke default, sesi keranjang dihapus, `walClear` → `saveDirty(transaksi, produk, pelanggan, nextId)` → `go("kasir", false)` → `nav.tampilkanSuksesHook?.(txn)`.
Sejak 2c-2 hook itu membuka `StrukDialog` (lihat 5k); toast "✓ Transaksi #id tersimpan" hanya muncul bila hook kosong. Cetak otomatis (`printSett.autoPrint`) dan cloud upload belum ada (2c-3, Fase 7).

Perbedaan SENGAJA dari JS:
1. `prosesTransaksi` JS mengunci `_isProcessingTxn = true` lalu `return` saat "Masukkan nominal pembayaran!" tanpa membukanya lagi (setelah itu semua percobaan menampilkan "Transaksi sedang diproses..."). Di Kotlin kunci dibuka kembali.
2. `co.reset()` (potongan, metode, catatan, pengaturan ⚙️) juga dipanggil saat keranjang dibersihkan lewat Home ("Kembali Ke Home"/draft); di JS `_activePotongan` bisa tersisa ke transaksi berikutnya.
3. Tanggal pilihan di ⚙️ ditampilkan dengan `fmtTanggal` (format "pendek-hari"); teks tampilan date picker JS (`showCustomDatePicker`) tidak dibaca.

Perilaku JS yang ditiru (jangan "diperbaiki"): memilih pelanggan di ⚙️ langsung tersimpan ke `co`, tetapi baru mengubah `selPelId` saat tombol Simpan dan TIDAK menghitung ulang harga keranjang (tidak memanggil `syncKeranjangHarga`); `tempPelNama` diisi nama pilihan (juga untuk pelanggan terdaftar);
nominal bayar diisi otomatis dengan total akhir setiap total berubah dan dicetak ulang bila item/potongan diubah; di HP baris mode/metode/numpad/tombol disembunyikan selama papan ketik terbuka (class `co-typing`), numpad hanya tampil di layar ≥768dp atau ≥600dp mendatar.
`TxnItem` tidak membawa field berat (`_isBerat` dst.) — memang tidak dibawa JS; info berat hanya ada di `nama` ("Beras (0.35kg)").
`konfirmasiTambahItem` dikerjakan di 3c-2 (lihat 5n).
Asumsi yang perlu dicek di perangkat: perilaku pilih-semua saat isian bayar difokus (teks terpilih penuh agar ketikan pertama menggantikan nilai otomatis), tinggi footer di layar kecil, bayangan footer, bentuk dialog metode.

## 5k. Fase 2c-2 — Dialog Sukses & pratinjau struk
| File | Isi | Padanan JS |
|---|---|---|
| `logic/StrukLogic.kt` | `buildStrukData(txn, strSett, paperSize, getPel, produk, isPreview)` → `StrukData(lines, pw)` (32 karakter untuk 58 mm, 42 untuk 80 mm; format item detail/1baris/simple, catatan item, modifier, potongan, pajak, total, metode, kembali, kurang, status Lunas/Belum Lunas, catatan, footer), `daftarPembayaran` (pembayaran awal + cicilan), `waktuBayar`, pembaca nilai bebas-tipe `strOrNull/numOrNull/truthy` untuk field `StrSett` bertipe JsonElement | `buildStrukData`, `_sdPembayaran`, `_sdWaktu` |
| `ui/struk/StrukDialog.kt` | `StrukPaper` (kertas putih 190/260 dp + padding, gaya per jenis baris, logo, stempel Lunas mode overlay/bawah) dan `StrukDialog` (kepala: ikon ✓/🧾, "Struk nota", pelanggan · tanggal, lencana Lunas/Sisa; layar lebar ≥600dp atau mendatar = dua kolom dengan rincian pembayaran; HP = bottom sheet; tombol Cetak/Simpan/Bagikan/Tutup) | `_sdOpen`, `_sdMarkup`, `buildStruk` |
| `nav/AppNav.kt` | `strukTxn`, `strukMode` ("sukses"/"preview"), `bukaStruk(txn, mode)`, hook `cetakStrukHook`/`simpanStrukHook`/`bagikanStrukHook` (diisi 2c-3; bila kosong tombol menampilkan toast) | `lastTxn`, `tampilkanSukses`, `openStrukPreview` |
| `MainActivity.kt`, `ui/shell/AppShell.kt` | `tampilkanSuksesHook = bukaStruk(txn, "sukses")`; dialog dirender di AppShell (zIndex 30) | — |
| `data/Settings.kt` | `StrSett` + `catatanBold`, `catatanItemBold` (dipakai JS, sebelumnya hilang saat restore) | — |
| `StrukLogicTest.kt` | nilai acuan dari fungsi `buildStrukData` ASLI yang dijalankan dengan Node (format detail, 1baris, bayar nanti, bayar sebagian, 80 mm, pembungkusan nama panjang saat cetak) | — |

Pemakaian: Riwayat (Fase 3) membuka pratinjau dengan `nav.bukaStruk(txn, "preview")`; setelah checkout dialog terbuka otomatis (mode "sukses").
Perbedaan/ketidakpastian: ukuran font kertas memakai dp tetap (tidak mengikuti skala font sistem) supaya proporsi sama dengan JS; kertas tidak diskalakan otomatis (`_sdFit`) karena lebarnya tetap ≤ 280 dp; gestur geser-handle-untuk-menutup dan animasi `closing` tidak ada (tutup lewat tombol, ketuk luar, atau Back);
`mix-blend-mode: multiply` untuk stempel overlay tidak ditiru (stempel digambar dengan alpha biasa); `lastTxn` global tidak dibuat (hook membawa `txn`). `StrSett` loose-typed (`stempel*`, `alamatSize`, `telpSize`, dst.) dibaca lewat `JsonElement`; tipe aslinya dari JS: string/angka — dicek saat modul Pengaturan Struk (Fase 5).
Gaya `item-catatan` mengikuti kejanggalan JS: ukuran = `peta[x] || -1`, jadi "normal" (0) tetap jadi −1.
Cetak otomatis (`printSett.autoPrint`) dipasang di 2c-3 (lihat 5l).
Asumsi yang perlu dicek di perangkat: tampilan kertas (jarak antar baris dihitung dari `line-height` JS), posisi stempel overlay, tinggi dialog di layar kecil, dua kolom di layar lebar.

## 5l. Fase 2c-3 — Cetak, simpan gambar, bagikan
| File | Isi | Padanan JS |
|---|---|---|
| `logic/EscPos.kt` | konstanta ESC/POS, `lebarTitikPrinter` (384/576), `bitmapKeBaris` (ambang abu-abu 215), `langkahCetakBitmap` / `langkahCetakTeks` (urutan perintah + jeda: init 150 ms, potongan bitmap 8 baris @30 ms, teks per 100 byte @50 ms, salinan: gambar +1200 ms, teks +1000 ms; laci kas), `strukTeksEscPos` | `printCanvasViaBT`, `printViaBT`, `buatStrukTeks` (settings.js) |
| `data/BluetoothPrinter.kt` | soket SPP/RFCOMM ke alamat printer yang sudah di-pairing, `sambung`, `jalankan(steps)`, `tutup`; cek izin `BLUETOOTH_CONNECT` | plugin `BluetoothSerial` |
| `ui/struk/StrukBitmap.kt` | `renderStrukBitmap(ctx, txn, data, strSett, ModeRender, paperSize)` — struk digambar dengan Canvas (StaticLayout); CETAK: lebar logis = lebar titik/2 (192/288), tanpa padding samping, skala 2x → 384/576 titik; BAGIKAN: lebar kertas+20, padding 10, skala 2x; logo & stempel; `pikselUntukPrinter` | `html2canvas(buildStruk(...))` |
| `nav/PrintController.kt` | `cetak` (peringatan bila `deviceAddress` kosong; overlay; izin Bluetooth; batas waktu 8 dtk (+3 dtk per salinan tambahan); `markDicetak` hanya bila berhasil; toast), `simpanGambar` (PNG ke `Documents/KasirKita/` lewat MediaStore; Android 8–9 ke folder Documents bila boleh, kalau tidak folder aplikasi), `bagikan` (PNG di cache + FileProvider + chooser "Bagikan Struk") | `cetakStruk`, `strukAsImage`, `shareStruk`, `markDicetak` |
| `ui/struk/PrintOverlays.kt` | `ProsesOverlay` (layar penuh "Mengirim ke printer…"/"Menyimpan gambar struk…"), `PrinterWarnDialog` ("Printer Belum Terhubung" → Buka Pengaturan → `go("printer-settings")`, placeholder sampai Fase 5) | `_showPrintOverlay`, `_showActionOverlay`, `kk-no-printer-warn` |
| `AndroidManifest.xml`, `res/xml/file_paths.xml` | izin Bluetooth (+`BLUETOOTH_CONNECT` runtime di Android 12+), `WRITE_EXTERNAL_STORAGE` ≤ API 28, `FileProvider` `${applicationId}.fileprovider` | — |
| `MainActivity.kt`, `nav/AppNav.kt`, `ui/shell/AppShell.kt`, `ui/checkout/CheckoutScreen.kt` | `pasangCetak` (PrintController + hook cetak/simpan/bagikan + peminta izin), `AppNav.printer` & `appScope`, overlay dirender di AppShell, cetak otomatis `printSett.autoPrint` 700 ms setelah transaksi (scope aplikasi), `walClear` kini juga memakai scope aplikasi | `checkout.js` baris 889 |
| `EscPosTest.kt` | ambang bitmap, header raster, urutan & jeda langkah bitmap/teks, teks ESC/POS | — |

Syarat agar cetak jalan: `printSett.deviceAddress` terisi (alamat MAC printer yang sudah di-pairing di pengaturan Bluetooth Android) — datang dari backup yang di-restore atau dari Pengaturan Printer (Fase 5, belum ada).
`printSett.connected` (flag runtime JS) tidak dibuat: "terhubung" = `deviceAddress` tidak kosong, koneksi dibuat saat cetak dan dipakai ulang.
Mode cetak: `printMode == "gambar"` (default JS) → bitmap 1-bit; selain itu teks ESC/POS (Latin-1). Salinan: `copies`. Laci kas: `cashDrawer` (mode gambar: di tiap halaman; mode teks: hanya salinan pertama — sama dengan JS).
Perbedaan/ketidakpastian: render struk memakai Canvas, bukan html2canvas — tata letak sangat dekat tetapi tidak identik piksel demi piksel (baseline kolom kanan diselaraskan dengan baris pertama kolom kiri; `line-height` lewat pengali StaticLayout); fallback `window.print()` tidak relevan di APK native; toast "✓ Berhasil dibagikan!" tidak ada karena hasil chooser tidak bisa diketahui;
animasi GIF printer (`printer_printing_v4.gif`) diganti indikator putar; JS membatalkan menunggu setelah 8 dtk tetapi pengiriman tetap berjalan, di Kotlin pengiriman dihentikan.
Belum: halaman Pengaturan Printer (cari perangkat ter-pairing, sambung, cetak tes, ukuran kertas, salinan, laci kas, mode) dan Pengaturan Struk (editor tampilan) — Fase 5.
Asumsi yang perlu dicek di perangkat: SEMUANYA yang menyangkut printer (belum ada printer sungguhan untuk menguji): koneksi SPP, kecepatan kirim bitmap, kepekatan cetak, lebar 58/80 mm, potong kertas; serta tampilan gambar PNG yang dibagikan dan folder tujuan simpan.

## 5m. Integrasi setelah 2c — hook struk & hutang dari Kasir
- `MainActivity`: `openStrukPreviewHook = { t -> n.bukaStruk(t, "preview") }` — tombol "Struk" di Riwayat (detail transaksi) dan Detail Hutang kini membuka `StrukDialog` mode pratinjau (sebelumnya hanya toast). `tampilkanSuksesHook` (mode "sukses") dipakai checkout dan "Struk gabungan" hutang (`buatStrukGabungan`).
- Rute `hutang-kasir` → `HutangDetailScreen` (memakai `nav.hdId`). Pemicunya: chip "Hutang N" di kartu pelanggan Kasir (`CustomerCard.onHutang`, JS `#kasir-hutang-warn onclick=showHutangPelKasir()`); hanya bila pelanggan terpilih punya nota `sisa > 0` dan tidak dibatalkan; mengisi `nav.hdId = "P_<selPelId>"`. Mengetuk bagian lain kartu tetap membuka Pilih Pelanggan. Kembali (Back) → `kasir` (peta di `Pages.kt`).
- Belum: `cetakStrukHutang`/`bayarSemuaHutangKasir`/`gabunganStrukHutangKasir` JS memakai modal bayar yang sama dengan halaman Hutang — di Kotlin sudah tercakup oleh `HutangDetailScreen` (Bayar, Bayar semua, Struk, Struk gabungan); belum diuji lewat jalur Kasir.

## 5n. Fase 3c-2 — Edit transaksi di Riwayat
| File | Isi | Padanan JS |
|---|---|---|
| `logic/RiwayatEdit.kt` | `hitungUlangTxn` (recalcTxn: total = Σ harga×qty, diskon/pajak lama TIDAK ikut), `stokTambah`/`stokKurang`, `simpanEditItemRiwayat`, `hapusItemRiwayat`, `previewBayarRiwayat`, `bayarHutangRiwayat`, `metodeRiwayat`, `gantiPelangganTxn`, `tambahItemKeTransaksi` | riwayat.js `editItemRiwayat`, `recalcTxn`, `previewBayarRiwayat`, `konfirmasiBayarRiwayat`, `gantiPelangganTxn`, `konfirmasiTambahItem` |
| `ui/riwayat/RiwayatEditDialogs.kt` | `EditItemRiwayatDialog` (nama + tombol catatan, "Default · Khusus", harga bila `ubahHarga`, jumlah dengan −/+, Hapus/Batal/Simpan), `BayarHutangRiwayatDialog` (Potongan, Metode, jumlah, kotak Kurang/Lunas/Kembali; sub-dialog potongan dan metode), `GantiPelangganDialog` (cari, Umum, Manual, Batal) | `modal-edit-item-rw`, `modal-bayar-hutang-riwayat`, `modal-potongan-riwayat`, `modal-metode-riwayat`, `modal-ganti-pel-txn` |
| `ui/riwayat/RiwayatActions.kt` | `tambahItemRiwayat` (isi `selPelId`, `nav.addToTxnId`, buka Kasir), `konfirmasiTambahItem` | `tambahItemRiwayat`, `konfirmasiTambahItem` |
| `ui/riwayat/RiwayatScreens.kt`, `nav/AppNav.kt` | ketuk item → `nav.rwEditItem`, tombol Bayar hutang → `nav.rwBayarId`, "Tambah produk", "Ganti Pelanggan" (di modal Pengaturan); dialog dirender di `TxnModals` | — |
| `ui/kasir/KasirScreen.kt` | saat `nav.addToTxnId` terisi, tombol Bayar berlabel "Tambah ke Transaksi" dan memanggil `konfirmasiTambahItem` (JS `openCheckout`) | `openCheckout`, `kf-btn` |
| `RiwayatEditTest.kt` | stok varian/produk, edit item (stok, harga khusus, jumlah 0 → 1), hapus item, bayar dengan potongan, preview, metode, ganti pelanggan, tambah item | — |

Perilaku JS yang ditiru (jangan "diperbaiki" tanpa keputusan pemilik): `recalcTxn` membuang diskon/pajak nota; bayar hutang dari riwayat tidak menulis `riwayatBayar` (struk menganggapnya "Bayar di kasir") dan tidak membatasi bayar ≤ sisa; mengubah harga item memperbarui harga khusus pelanggan hanya untuk item kemasan (key produk saja, tanpa varian) dan memberi toast bila harga khusus dihapus;
ubah jumlah menyesuaikan stok hanya varian terpilih atau produk tanpa varian (tanpa pengali isi eceran); hapus item bisa mengosongkan nota; "Tambah produk" TIDAK mengosongkan keranjang yang sudah terisi dan menggabungkan item eceran (`id_ec`) ke item kemasan produk yang sama (qty satuan eceran masuk ke kemasan — bug JS); `addToTxnId` tidak dibatalkan bila pengguna meninggalkan Kasir tanpa konfirmasi.
TIDAK dipindah (kode JS tidak punya pemanggil): `editHargaRiwayat` (dialog "Ubah Harga" terpisah), `kurangiItemDariRiwayat` + `kurangiSatuItemModal`/`tambahSatuItemModal`/`hapusItemModal`/`selesaiKurangiItem` (modal "Kurangi / Hapus Item"). Fungsinya sudah tercakup oleh dialog ubah item (qty, hapus).
Asumsi yang perlu dicek di perangkat: tampilan dialog ubah item (CSS `modal-edit-item-rw` tidak dibuka; ukuran tombol −/+ 52dp dan font dari markup), grid tombol metode (3 kolom), alur Kasir → Tambah ke Transaksi → kembali ke detail nota.

## 6. Keputusan desain (jangan diubah tanpa alasan)
- **Penyimpanan = file JSON key-value, bukan Room.** Alasan: data JS diload utuh ke memori; Room memaksa skema relasional baru dan memutus kompatibilitas backup v5.1.
- **Uang = `Double`, id = `Long`, qty/stok = `Double`** (meniru Number JS; qty berat bisa pecahan). `NumSerializer` menulis angka bulat tanpa ".0".
- Model **immutable** (`data class`, ubah dengan `copy`), koleksi di `MutableStateFlow`. Setelah mengubah data panggil `repo.saveDirty("produk", ...)`.
- `KkJson`: `ignoreUnknownKeys`, `isLenient`, `coerceInputValues`, `encodeDefaults`, `explicitNulls=false`.
  **Risiko diketahui:** key yang tidak ada di model akan hilang saat disimpan ulang. Bila menemukan field baru di JS, tambahkan ke model.
- Field berjenis campur/belum jelas disimpan sebagai `JsonElement?` sampai modulnya dikerjakan:
  `StrSett` (alamatPelanggan, alamatSize, catatanItem*, catatanSize, stempel*, strukMode, telpSize), `AppSett.homeMenuOrder`,
  `AuditStok.batchId/auditId`, `Transaksi.metodeBayar/tundaBayar`. **Tentukan tipe & default aslinya dari JS saat mengerjakan Struk/Home.**
- Key khusus perangkat (`_LOCAL_KEYS`: katalogView, customKeyboard, keyboardTheme, showBottomBar, activeTabIds, backupReminder, backupFreq, lastBackup,
  tampilkanGambarProduk, uiScale, modeDuaKolom, posisiKeranjang) ada di `DeviceSett`, **bukan** `AppSett`; tidak ikut backup/cloud.
- Tanggal diformat manual (nama bulan/hari Indonesia hard-coded) agar tidak bergantung ICU perangkat.
- `fmt()` memotong angka ≥ 1 miliar menjadi `Rp 1.234.567....` (perilaku asli); `fmtFull()` tidak memotong (dipakai di laporan).

## 7. Perilaku/keunikan JS yang HARUS dipertahankan
- `Math.round` JS membulatkan .5 ke +∞ → pakai `jsRound` (bukan `roundToInt`).
- `getH` prioritas: mode harga alternatif (reseller) → harga khusus pelanggan → promo (terjadwal/grosir, ambil termurah) → diskon pelanggan (Rp lebih diutamakan dari %).
  Kebalikan mode: bila `defaultPriceMode == "reseller"`, mode alternatif = "konsumen".
- Key `keranjang`: `"id"`, `"id_vN"` (varian), `"id_ec"` (eceran), `"id_brt_…"` (berat), plus satuan lain; urutan tampil memakai `keranjangOrder`
  (karena `Object.keys` JS mengurutkan key numerik).
- Harga khusus pelanggan: key `"prodId"` atau `"prodId_vIdx"`; dihapus bila 0 atau sama dengan harga default.
- Transaksi dibatalkan: `dibatalkan=true, bayar=0, sisa=0`, stok dikembalikan. Hutang: `mode == "nanti"`, `sisa = total`; pelunasan menambah `riwayatBayar`
  (`diterima` hanya bila uang > sisa).
- `fiturReseller` di JS sering dicek `!== false` (di master.js) sementara default data.js `false` — periksa konteks sebelum menyalin.
- Backup `importData`: key yang ada menimpa; `nextId/strSett/appSett` di-*assign* (gabung); preferensi perangkat tidak diambil dari backup; sebelum import cloud sync harus dihentikan.
- Keranjang disimpan otomatis (`kk_cart_bak`) dan dipulihkan; toast: "♻️ Keranjang sebelumnya dipulihkan".
- WAL transaksi (`kk_wal`): kedaluwarsa 5 menit.
- Printer: mode cetak `gambar` (struk dirender jadi gambar), ukuran kertas 58/80, `cashDrawer`, `copies`, auto reconnect Bluetooth.

## 8. Cara mengerjakan Fase 2 (saran langkah)
1. Ekstrak `KasirKita-main.zip`; baca `navigation.js`, `home.js`, `kasir.js`, `checkout.js`, `sukses_struk.js` dan bagian `index.html` (halaman `page-home`, `page-kasir`, `page-checkout`, modal terkait + CSS-nya).
2. Terjemahkan CSS → Compose per komponen (warna sudah di `Theme.kt`; ukuran font/padding/radius/bayangan harus dibaca dari CSS asli, jangan ditebak).
3. Bundel font **Plus Jakarta Sans** dan **DM Mono** (belum ada; cek `index.html` untuk bobot yang dipakai) ke `res/font`.
4. Launcher icon & splash dari `assets/public/Icon.png`, `splash.png`, `splash_baru.png`, `img/*` (qr-dana/gopay/shopeepay, ikon metode bayar, gif printer).
5. Buat navigasi (bottom tab + FAB Kasir), lalu Home, Kasir (termasuk varian, eceran, satuan lain, berat, modifier, promo, mode reseller), Checkout, layar Sukses.
6. Logika tidak boleh disalin "kira-kira": porting baris per baris, tambahkan unit test dengan nilai acuan dari Node bila memungkinkan.
7. Perbarui `README.md` (tabel status) dan file ini, lalu kirim zip lengkap.

## 9. Cara memverifikasi (oleh pemilik, via GitHub)
Repo baru (jangan campur repo lama — workflow lamanya membangun ulang APK web tiap push ke main) → upload isi zip ke root (termasuk `.github`) →
isi secret → Actions → *Build Kotlin APK* → *Run workflow*. APK ada di Artifacts. Tag `vX.Y.Z` → Releases.
Status terakhir: pemilik sudah menjalankan workflow (repo `KasirKita-Native`). **Run pertama GAGAL di kompilasi Kotlin** (job Unit Test dan Build APK, sebab sama). Error yang dilaporkan dan sudah diperbaiki:
1. `data/Serializers.kt:16,41` — `kotlin.math.rint` tidak ada → diganti `kotlin.math.round` (pembulatan ke genap, sama dengan `Math.rint`).
2. `ui/home/HomeScreen.kt:371,440` — `drawBehind` dipanggil sebagai fungsi top-level → jadi `this.drawBehind { ... }` + import `androidx.compose.ui.draw.drawBehind`.
3. `ui/shell/AppShell.kt:388` — `Modifier.weight` di `SidebarContent` tanpa receiver → `private fun ColumnScope.SidebarContent(...)` + import `ColumnScope`.
Run kedua: kompilasi Kotlin LOLOS (langkah *Build APK debug* hijau). Job Build APK tetap merah karena upload artifact ditolak (`Artifact storage quota has been hit`, kuota akun GitHub penuh — bukan masalah kode). Workflow diubah: upload artifact `continue-on-error` + `retention-days: 1`, dan APK tiap build ditimpa ke satu rilis pra-rilis `build-terbaru` di Releases (tidak memakai kuota artifact). Job Unit Test masih merah: penyebabnya belum diketahui (log belum dilihat) — minta pemilik menempelkan baris `FAILED`/`AssertionError` dari langkah *Jalankan unit test*.
**Belum diverifikasi ulang**: perbaikan ini dikirim tanpa kompilasi (sandbox tidak punya SDK). Kompilasi Kotlin bisa memunculkan error gelombang kedua setelah gelombang pertama beres; bila ada, pemilik menempelkan log (cari `e: file` di langkah *Build APK debug*) dan Claude memperbaikinya. **Status verifikasi (sampai 2c-3):** paket 2b-2, 2b-2b, 2b-3, 2c-1, 2c-2, 2c-3 BELUM PERNAH dikompilasi atau dijalankan. Yang sudah dilakukan hanya pemeriksaan statis di sandbox (tanpa Android SDK): semua `import com.kasirkita.app.*` menunjuk ke simbol yang ada, semua anggota `repo`/`nav`/`nav.ui` yang dipakai ada, nama argumen bernama pada komponen UI cocok dengan tanda tangannya, kurung seimbang di semua file, tidak ada deklarasi publik ganda. Itu TIDAK menjamin tipe/inferensi benar — langkah pertama sesi berikutnya: minta pemilik menjalankan build dan menempelkan baris `e: file` / `FAILED`.
Fase 2b-2 sudah ditulis (lihat 5g) di atas kode yang kompilasinya lolos; **kode 2b-2 belum pernah dikompilasi** — error baru kemungkinan hanya berasal dari file 2b-2 (`KasirPicker.kt`, `KasirDialogs.kt`, `KasirScreen.kt`, `Models.kt`). Job Unit Test menjalankan `KasirPickerTest`.

## 10. Prompt untuk ditempel di chat baru
> Lanjutkan proyek konversi KasirKita ke Kotlin native. Aku upload `KasirKita-main.zip` (sumber JS) dan `KasirKitaNative.zip` / folder update terakhir. Kirim hasil HANYA berupa file yang berubah/baru dalam satu folder (struktur path sama) dan perbarui HANDOFF.md.
> Baca `HANDOFF.md` di dalam zip Kotlin dulu, lalu lanjut ke fase berikutnya sesuai isinya. Aku pakai GitHub Actions (bukan Android Studio). Balas dalam bahasa Indonesia.
> (Kalau build Fase 1 error, ini lognya: …)
