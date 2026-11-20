# KasirKita (Kotlin Native)

Rewrite KasirKita dari Capacitor/HTML/JS ke Kotlin + Jetpack Compose.
Target: UI, logika, dan fitur **identik** dengan versi JS. `applicationId` SEMENTARA `com.kasirkita.app.kotlin` (terpasang berdampingan dengan aplikasi lama); dikembalikan ke `com.kasirkita.app` di akhir konversi.

## Build lewat GitHub (tanpa Android Studio)
1. Buat repo **baru** (mis. `KasirKita-Kotlin`). Jangan campur dengan repo lama: workflow lama ikut jalan saat push ke `main`.
2. Upload **isi** folder ini ke root repo (bukan foldernya). Folder tersembunyi `.github` harus ikut.
3. Settings → Secrets and variables → Actions, isi 3 secret yang sama dengan repo lama:
   `KEYSTORE_BASE64`, `KEYSTORE_PASS`, `KEY_ALIAS`. (Tanpa secret, hasilnya APK debug untuk uji coba saja.)
4. Tab **Actions** → *Build Kotlin APK* → *Run workflow*.
   - Job **Unit Test**: hasil test format Rp/tanggal, harga, CSV, backup.
   - Job **Build APK**: APK ada di run → *Artifacts*. Error kompilasi terlihat di log langkah build.
5. Rilis resmi: `git tag v1.0.0 && git push origin v1.0.0` → APK masuk tab Releases.

`versionCode` otomatis = 1000 + nomor run. Selama konversi berjalan, `applicationId` = `com.kasirkita.app.kotlin`, jadi aplikasi ini terpasang BERDAMPINGAN dengan aplikasi lama (data terpisah; pindahkan data lewat Backup → Restore). Setelah konversi selesai, ganti kembali ke `com.kasirkita.app` agar bisa meng-update aplikasi lama (keystore sama).

## Cara buka (opsional, kalau suatu saat pakai Android Studio)
Android Studio → *Open* folder ini → Gradle sync → Run.

## Status per fase
| Fase | Isi | Status |
|---|---|---|
| 1 | Fondasi: model data, penyimpanan, logika harga/format/CSV, backup, tema | **selesai (belum dikompilasi)** |
| 2a | Kerangka aplikasi (topbar, sidebar, tab bawah, toast, dialog) + navigasi + Home | **selesai (belum dikompilasi)** |
| 2b-1 | Kasir inti (daftar produk, keranjang, footer) | **selesai (belum dikompilasi)** |
| 2b-2 | Kasir: dialog varian, eceran, berat, modifier, ubah item, promo | **selesai (belum dikompilasi)** |
| 2b-2b | Kasir: tampilan grid dan gambar produk | **selesai (belum dikompilasi)** |
| 2b-3 | Kasir: pilih pelanggan, draft, tambah produk cepat | **selesai (belum dikompilasi)** |
| 2c-1 | Checkout | **selesai (belum dikompilasi)** |
| 2c-2 | Overlay Sukses + pratinjau struk | **selesai (belum dikompilasi)** |
| 2c-3 | Cetak & bagikan struk | **selesai (belum dikompilasi, printer belum diuji)** |
| 3a | Komponen UI bersama + Date Picker + Pengeluaran | **selesai (belum dikompilasi)** |
| 3b | Hutang Pelanggan | **selesai (belum dikompilasi)** |
| 3c-1 | Riwayat Transaksi (daftar, filter, detail) | **selesai (belum dikompilasi)** |
| 3c-2 | Riwayat: edit item, tambah produk, ganti pelanggan, bayar hutang | **selesai (belum dikompilasi)** |
| 3d | Laporan | |
| 4 | Master Data (produk, pelanggan, pemasok, grup, promo, potongan), Katalog, Pegawai | |
| 5 | Stok (masuk, keluar, audit), Pengaturan, Struk | |
| 6 | Printer Bluetooth (ESC/POS), keyboard in-app, datepicker, onboarding | |
| 7 | Firebase Auth + Cloud Sync (Firestore) | |

## Padanan file JS → Kotlin (Fase 1)
| JS | Kotlin |
|---|---|
| `data.js` (variabel global, loadAll, saveDirty, WAL, validateNextId) | `data/KasirRepository.kt` |
| `data.js` (appSett, strSett, printSett, _deviceSett) | `data/Settings.kt` |
| bentuk objek produk/pelanggan/transaksi/dst. | `data/Models.kt` |
| `localforage` | `data/JsonStore.kt` (file JSON, tulis atomik) |
| `data.js` (backup/restore, format v5.1) | `data/Backup.kt` |
| `data.js` (CSV produk) | `logic/Csv.kt` |
| `utils.js` (fmt, fmtTanggal) | `logic/Format.kt` |
| `utils.js` (getH, bulatHarga, totalKFinal, totalHutangPel, setHargaKhususPelanggan) | `logic/Pricing.kt` |
| variabel CSS di `index.html` | `ui/theme/Theme.kt` |
| `kasirkita_icons_warna/android/*.xml` | `res/drawable/` (disalin apa adanya) |

## Pindah data dari aplikasi lama
Di aplikasi lama: Pengaturan → Backup. Di aplikasi baru: Restore dengan file `.json` itu (format v5.1 sama).
