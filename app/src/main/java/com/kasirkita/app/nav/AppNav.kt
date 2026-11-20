package com.kasirkita.app.nav

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import com.kasirkita.app.data.CartState
import com.kasirkita.app.data.KasirRepository

/**
 * Navigasi aplikasi — port dari navigation.js (go, goBack, listener backButton, aksi tab bawah).
 * Halaman diidentifikasi dengan string id yang SAMA dengan JS ("home", "kasir", "form-produk-add", ...),
 * sehingga modul fase berikutnya bisa memanggil nav.go("riwayat") persis seperti go('riwayat').
 */
class AppNav(private val repo: KasirRepository, val ui: UiBus) {

    var curPage by mutableStateOf("home")
        private set

    /** Bertambah setiap pindah halaman; layar memakainya untuk mereset scroll/pencarian. */
    var pageVisit by mutableStateOf(0)
        private set

    // ── Variabel global JS yang dipakai navigasi (diisi modul masing-masing di fase berikutnya) ──
    /** window._addToTxnId: judul "Tambah Item" bila menambah item ke transaksi lama. */
    var addToTxnId: Long? by mutableStateOf(null)
    /** window._tempPelNama: nama pelanggan sementara (1x transaksi) dari halaman Pilih Pelanggan. */
    var tempPelNama by mutableStateOf("")
    /** Dialog struk: transaksi yang ditampilkan ("sukses" setelah checkout, "preview" dari Riwayat). null = tertutup. */
    var strukTxn by mutableStateOf<com.kasirkita.app.data.Transaksi?>(null)
    var strukMode by mutableStateOf("sukses")
    fun bukaStruk(txn: com.kasirkita.app.data.Transaksi, mode: String) { strukTxn = txn; strukMode = mode }
    /** Cetak/simpan/bagikan struk dan CoroutineScope aplikasi (dipasang MainActivity); scope aplikasi tetap hidup saat halaman berganti. */
    var printer: PrintController? = null
    var appScope: kotlinx.coroutines.CoroutineScope? = null
    /** Aksi tombol dialog struk; diisi Fase 2c-3 (cetak Bluetooth, simpan gambar, bagikan). */
    var cetakStrukHook: ((com.kasirkita.app.data.Transaksi) -> Unit)? = null
    var simpanStrukHook: ((com.kasirkita.app.data.Transaksi) -> Unit)? = null
    var bagikanStrukHook: ((com.kasirkita.app.data.Transaksi) -> Unit)? = null
    /** Keadaan halaman checkout (potongan, metode, catatan, pengaturan ⚙️). */
    val co = CheckoutState()
    /** window._pelFromKasir: form pelanggan dibuka dari Kasir → setelah simpan kembali ke Pilih Pelanggan. */
    var pelFromKasir by mutableStateOf(false)
    /** Dialog draft (bukaModalDraft) dan konfirmasi pulang ke Home saat keranjang berisi (_confirmGoHome). */
    var showDrafts by mutableStateOf(false)
    var showKasirHome by mutableStateOf(false)
    /** window._resetKasirIntent: "Transaksi Baru" yang eksplisit mengosongkan keranjang. */
    var resetKasirIntent = false
    /** window._sidebarReturnPage */
    var sidebarReturnPage: String? = null
    /** stokMode: "audit" | lainnya (dipakai tombol kembali 'stok-produk-list'). */
    var stokMode: String? = null
    /** `_editKatalogId == null` di katalog.js (katalog baru). */
    var katalogEditIsNew = false
    /** _priceMode: "konsumen" | "reseller". */
    var priceMode by mutableStateOf("konsumen")
    /** Judul topbar yang diisi dinamis oleh halaman (document.getElementById('tb-title').textContent = ...). Direset tiap pindah halaman. */
    var titleOverride by mutableStateOf<String?>(null)
    /** editPengeluaranId / editKatPengeluaranId (pengeluaran.js) */
    var editPengeluaranId: Long? = null
    var editKatPengeluaranId: Long? = null
    /** window._renderPengeluaranLimit: jumlah baris daftar pengeluaran yang ditampilkan (bertambah 50 per "Muat Lebih Banyak"). */
    var pengeluaranLimit by mutableStateOf(50)
    /** activeGrupId (kasir.js): "semua" atau id grup produk yang dipilih di tab Kasir. */
    var kasirGrupId by mutableStateOf("semua")
    /** window._hdId: kelompok hutang yang sedang dibuka ("P_<pelId>" atau "T_<nama>"). */
    var hdId: String? = null
    /** Filter Riwayat (input tersembunyi f-waktu/f-pel/f-kasir/cf-dari/cf-sampai) — bertahan selama aplikasi berjalan. */
    var riwayatFilter by mutableStateOf(com.kasirkita.app.logic.RiwayatFilter())
    /** window._renderRiwayatLimit */
    var riwayatLimit by mutableStateOf(50)
    /** Transaksi yang tampil di panel kanan (layar lebar) / halaman 'txn-detail'. */
    var txnDetailId by mutableStateOf<Long?>(null)
    /** Transaksi yang sedang dibuka menu pengaturannya (modal-txn-sett). */
    var rwSettingsId by mutableStateOf<Long?>(null)
    /** Dialog edit Riwayat (3c-2): (idTransaksi, indeksItem) untuk ubah item, dan id nota untuk bayar hutang. */
    var rwEditItem by mutableStateOf<Pair<Long, Int>?>(null)
    var rwBayarId by mutableStateOf<Long?>(null)
    /** Layar >= 640dp: Riwayat 2 kolom (daftar + detail). Diisi MainActivity dari konfigurasi layar. */
    var riwayatWide = false
    /** window._renderHutangLimit */
    var hutangLimit by mutableStateOf(50)
    /** openStrukPreview(txn) / tampilkanSukses(txn) — diisi fase Checkout/Struk. */
    var openStrukPreviewHook: ((com.kasirkita.app.data.Transaksi) -> Unit)? = null
    var tampilkanSuksesHook: ((com.kasirkita.app.data.Transaksi) -> Unit)? = null

    // ── Pengait ke modul lain (dipasang pada fase Kasir/Sukses) ──
    /** window._confirmGoHome */
    var confirmGoHomeHook: (() -> Unit)? = null
    /** Overlay sukses transaksi: apakah terbuka & cara menutupnya (tutupSukses). */
    var suksesIsOpen: () -> Boolean = { false }
    var suksesClose: () -> Unit = {}
    /** bukaModalDraft() (kasir.js) */
    var openDraftsHook: (() -> Unit)? = null
    /** bukaModalGantiAkun() (pegawai.js) */
    var gantiAkunHook: (() -> Unit)? = null
    /** openTxnDetail(id) (riwayat.js) */
    var openTxnDetailHook: ((Long) -> Unit)? = null
    /** doExportBackup() (data.js) */
    var exportBackupHook: (() -> Unit)? = null
    /** _doLogout() (cloud_auth.js) */
    var logoutHook: (() -> Unit)? = null

    private fun clearCartAndCustomer() {
        repo.cart.value = CartState()
        tempPelNama = ""
        co.reset()
        repo.clearCartSession()
    }

    /** go(page, pushState, isBack, forceHome) */
    fun go(page: String, pushState: Boolean = true, isBack: Boolean = false, forceHome: Boolean = false) {
        ui.sidebarOpen = false

        // RBAC
        val req = Pages.aksesRequired[page]
        if (req != null && !repo.checkAkses(req)) {
            ui.showToast("🔒 Akses ditolak: " + (Pages.aksesLabel[req] ?: req))
            return
        }

        // Pulang ke Home saat keranjang berisi: konfirmasi dulu (kecuali forceHome)
        if (page == "home" && pushState && repo.cart.value.keranjang.isNotEmpty()) {
            if (!forceHome) {
                val hook = confirmGoHomeHook
                if (hook != null) { hook(); return }
            }
            clearCartAndCustomer()
        }

        // "Transaksi Baru" eksplisit -> mulai dari keranjang kosong
        if (page == "kasir" && resetKasirIntent) {
            resetKasirIntent = false
            clearCartAndCustomer()
        }

        titleOverride = null
        curPage = page
        pageVisit++
    }

    /** goBack(): tombol ‹ di topbar dan tombol Back Android. */
    fun goBack() {
        if (curPage == "checkout") { go("kasir", pushState = false, isBack = true); return }
        val target = when {
            curPage in Pages.masterLists -> "master"
            curPage == "stok-menu" -> "home"
            curPage == "stok-produk-list" -> if (stokMode == "audit") "stok-menu" else "stok-riwayat"
            curPage == "brand-customize" || curPage == "donasi-qr" -> sidebarReturnPage ?: "home"
            curPage == "katalog-edit" && katalogEditIsNew -> "katalog-list"
            else -> Pages.backTarget[curPage] ?: "home"
        }
        go(target, pushState = false, isBack = true)
    }

    /** Listener backButton (settings.js): modal -> overlay sukses -> sidebar -> halaman sebelumnya / konfirmasi keluar. */
    fun onSystemBack() {
        if (ui.closeAllModals()) return
        if (suksesIsOpen()) { suksesClose(); return }
        if (ui.sidebarOpen) { ui.sidebarOpen = false; return }
        if (curPage != "home") goBack() else ui.exitConfirm = true
    }

    /** openTxnDetail(id): di layar lebar & halaman Riwayat -> panel kanan; selain itu halaman 'txn-detail'. */
    fun openTxnDetail(id: Long) {
        if (repo.transaksi.value.none { it.id == id }) return
        txnDetailId = id
        if (riwayatWide && curPage == "riwayat") return
        go("txn-detail")
    }

    /** Klik tab bawah (renderBottomTab). */
    fun onTabClick(id: String) {
        if (id == "home") {
            if (repo.cart.value.keranjang.isNotEmpty()) {
                val hook = confirmGoHomeHook
                if (hook != null) { hook(); return }
            }
            // Keranjang kosong: hanya bersihkan pelanggan terpilih, JANGAN hapus keranjang
            repo.cart.value = repo.cart.value.copy(selPelId = null)
        }
        if (id == curPage && id != "home") return
        go(id, pushState = false, isBack = false, forceHome = true)
    }

    /** Klik FAB Kasir: lanjutkan keranjang bila berisi, kalau kosong mulai baru. */
    fun onFabKasirClick() {
        priceMode = repo.appSett.value.defaultPriceMode.ifEmpty { "konsumen" }
        if (repo.cart.value.keranjang.isEmpty()) resetKasirIntent = true
        go("kasir")
    }

    /** Item menu sidebar "Kasir": selalu mulai baru. */
    fun onSidebarKasir() {
        priceMode = repo.appSett.value.defaultPriceMode.ifEmpty { "konsumen" }
        resetKasirIntent = true
        go("kasir")
    }

    /** bukaNotifikasi(): halaman 'notifikasi' belum ada -> hanya info singkat (perilaku JS). */
    fun onNotifClick() { ui.showToast("Belum ada notifikasi baru") }
}
