# Publikasi ekstensi (agar pemasangan 1 klik)

Chrome dan Edge tidak mengizinkan ekstensi dipasang diam-diam dari luar toko. Satu-satunya cara untuk
"1 klik langsung terpasang" adalah menerbitkan ekstensi di toko resminya. Paket siap unggah ada di
`smart-download-manager-extension.zip` (folder ini).

## Chrome Web Store
1. Daftar akun developer di https://chrome.google.com/webstore/devconsole (biaya sekali bayar sekitar US$5).
2. Klik **Item baru**, unggah `smart-download-manager-extension.zip`.
3. Isi data toko:
   - **Nama**: Smart Download Manager
   - **Deskripsi singkat**: Alihkan unduhan browser ke aplikasi Smart Download Manager (multi-koneksi, resume).
   - **Kategori**: Produktivitas (Productivity)
   - **Visibilitas**: pilih *Tidak terdaftar* (Unlisted) jika hanya untuk pengguna aplikasi, atau Publik.
4. Tab **Privasi**:
   - **Tujuan tunggal**: Mengalihkan unduhan di browser ke aplikasi desktop Smart Download Manager.
   - **downloads**: mendeteksi unduhan baru lalu membatalkannya di browser agar diteruskan ke aplikasi.
   - **cookies** dan **host (<all_urls>)**: membaca cookie situs unduhan agar aplikasi bisa mengunduh file yang butuh login.
   - **contextMenus**: menu klik kanan "Unduh dengan Smart Download Manager".
   - **webRequest**: mengenali tautan media (mp4, m3u8, dll.) yang dimuat halaman agar bisa ditawarkan di tombol unduh video. Tidak memblokir atau mengubah permintaan apa pun.
   - **Content script (semua situs)**: menampilkan tombol "Unduh" di atas elemen video. Tidak membaca isi halaman selain mendeteksi elemen video.
   - **storage**: menyimpan pengaturan (aktif/nonaktif dan token pairing).
   - **Data**: tidak ada data yang dikirim ke server mana pun. Semua komunikasi hanya ke 127.0.0.1 (aplikasi di komputer pengguna).
   - Centang pernyataan bahwa data tidak dijual dan tidak dipakai di luar tujuan tunggal.
5. Kirim untuk ditinjau (biasanya beberapa hari).

## Microsoft Edge Add-ons (gratis)
1. Daftar di https://partner.microsoft.com/dashboard/microsoftedge/ (gratis).
2. Unggah zip yang sama dan isi data serupa.

## Setelah terbit
1. Salin alamat halaman ekstensi di toko.
2. Isi `CHROME_STORE_URL` dan `EDGE_STORE_URL` di `src-tauri/src/main.rs`.
3. Rilis versi baru. Di Pengaturan > Browser, tombol Chrome/Edge/Brave akan membuka halaman toko; pengguna cukup klik **Tambahkan**.
   Pairing token berjalan otomatis, tanpa folder atau token manual.
