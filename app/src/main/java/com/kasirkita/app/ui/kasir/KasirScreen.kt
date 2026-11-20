package com.kasirkita.app.ui.kasir

import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.grid.GridCells
import androidx.compose.foundation.lazy.grid.LazyVerticalGrid
import androidx.compose.foundation.lazy.grid.items as gridItems
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.TextUnit
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.compose.ui.zIndex
import com.kasirkita.app.R
import com.kasirkita.app.data.CartState
import com.kasirkita.app.data.KasirRepository
import com.kasirkita.app.data.KeranjangItem
import com.kasirkita.app.data.Produk
import com.kasirkita.app.logic.CartOp
import com.kasirkita.app.logic.TambahAksi
import com.kasirkita.app.logic.aksiTambah
import com.kasirkita.app.logic.apakahItemBerat
import com.kasirkita.app.logic.hapusItemKeranjang
import com.kasirkita.app.logic.labelSatuanBerat
import com.kasirkita.app.logic.namaItemKeranjang
import com.kasirkita.app.logic.promoTerjadwalAktif
import com.kasirkita.app.logic.simpanEditItem
import com.kasirkita.app.logic.tambahDenganModifier
import com.kasirkita.app.logic.HargaBanding
import com.kasirkita.app.logic.avInisial
import com.kasirkita.app.logic.avWarna
import com.kasirkita.app.logic.bandingHarga
import com.kasirkita.app.logic.cartKeys
import com.kasirkita.app.logic.filterProduk
import com.kasirkita.app.logic.fmt
import com.kasirkita.app.logic.hargaTampil
import com.kasirkita.app.logic.idCollator
import com.kasirkita.app.logic.jsNumberToString
import com.kasirkita.app.logic.kurangiProduk
import com.kasirkita.app.logic.qtyDiKeranjang
import com.kasirkita.app.logic.repriceCart
import com.kasirkita.app.logic.stepItem
import com.kasirkita.app.logic.stokTampil
import com.kasirkita.app.logic.totalTampil
import com.kasirkita.app.logic.ubahK
import com.kasirkita.app.nav.AppNav
import java.time.LocalDate
import com.kasirkita.app.ui.clickableNoRipple
import com.kasirkita.app.ui.components.EmptyState
import com.kasirkita.app.ui.icons.KkIcons
import com.kasirkita.app.ui.icons.SvgIcon
import com.kasirkita.app.ui.theme.KasirTheme

// ============================================================
// KASIR — port dari kasir.js + CSS "kv2" (index.html). Tahap 2b-1:
//   kartu pelanggan, cari, mode harga, tab grup, daftar produk (produk biasa), footer, keranjang.
// Tahap 2b-2: dialog varian/eceran/berat/modifier, ubah harga/jumlah/catatan item, lencana promo (dialog: KasirDialogs.kt).
// Tahap 2b-2b: tampilan grid 2–4 kolom (katalogView) dan gambar produk (tampilkanGambarProduk).
// Menyusul 2b-3: halaman pilih pelanggan, draft transaksi, tambah produk cepat.
// ============================================================

private val KvPrimary = Color(0xFF0A7A66)
private val KvSoft = Color(0xFFE3F4EE)
private val Mono = FontFamily.Monospace

/** Dialog kasir yang sedang terbuka (satu per satu). */
private sealed interface KasirDialog {
    data class Varian(val pid: Long) : KasirDialog
    data class Ecer(val pid: Long) : KasirDialog
    data class Berat(val pid: Long) : KasirDialog
    data class Modifier(val pid: Long) : KasirDialog
    data class Edit(val key: String) : KasirDialog
    data class Diskon(val pid: Long) : KasirDialog
}

@Composable
fun KasirScreen(nav: AppNav, repo: KasirRepository) {
    val c = KasirTheme.colors
    val produk by repo.produk.collectAsState()
    val grup by repo.grup.collectAsState()
    val cart by repo.cart.collectAsState()
    val app by repo.appSett.collectAsState()
    val pels by repo.pelanggan.collectAsState()
    val trx by repo.transaksi.collectAsState()
    val dev by repo.deviceSett.collectAsState()
    val widthDp = LocalConfiguration.current.screenWidthDp
    val twoCol = widthDp >= 680
    // katalogView: 0/1 = daftar, 2–4 = grid; 4 kolom hanya untuk tablet (>=600dp), di HP jadi 3.
    val kv = if (dev.katalogView == 4 && widthDp < 600) 3 else dev.katalogView
    val isGrid = kv > 1
    var q by remember { mutableStateOf("") }
    var showCart by remember { mutableStateOf(false) }
    var dialog by remember { mutableStateOf<KasirDialog?>(null) }
    var snap by remember { mutableStateOf<CartState?>(null) }
    val pel = remember(cart.selPelId, pels) { repo.getPel(cart.selPelId) }
    val getProd: (Long) -> Produk? = { repo.getProd(it) }
    val list = remember(produk, nav.kasirGrupId, q) { filterProduk(produk, nav.kasirGrupId, q) }

    fun apply(op: CartOp) {
        when {
            op.error != null -> nav.ui.showToast(op.error)
            op.unsupported != null -> nav.ui.showToast(op.unsupported)
            else -> { repo.cart.value = op.cart; repo.saveCartToSession() }
        }
    }
    // tambahProdukKasir(): berat → varian → eceran → modifier → langsung masuk keranjang.
    val tambah: (Produk) -> Unit = { p ->
        when (aksiTambah(p, app)) {
            TambahAksi.BERAT -> dialog = KasirDialog.Berat(p.id)
            TambahAksi.VARIAN -> { if (dialog !is KasirDialog.Varian) snap = cart; dialog = KasirDialog.Varian(p.id) }
            TambahAksi.ECER -> { if (dialog !is KasirDialog.Ecer) snap = cart; dialog = KasirDialog.Ecer(p.id) }
            TambahAksi.MODIFIER -> dialog = KasirDialog.Modifier(p.id)
            TambahAksi.LANGSUNG -> apply(ubahK(cart, p.id, 1, p, pel, app, nav.priceMode))
        }
    }
    // Tombol − di baris produk: kurangiProdukKasir() (item terakhir produk ini: biasa/varian/eceran).
    val kurang: (Produk) -> Unit = { p -> apply(kurangiProduk(cart, p.id, getProd, pel, app, nav.priceMode)) }
    // Batal/✕ di dialog varian & eceran memulihkan keranjang seperti saat dialog dibuka (_dkRestore).
    val batalDialog: () -> Unit = {
        snap?.let { repo.cart.value = it; repo.saveCartToSession() }
        snap = null; dialog = null
    }
    val tambahDialog: () -> Unit = { snap = null; repo.saveCartToSession(); dialog = null }
    // bukaItemKeranjang(): item berat → dialog berat; selain itu → dialog ubah harga/jumlah.
    val openItem: (String) -> Unit = { key ->
        cart.keranjang[key]?.let { v ->
            val pid = v.prodId ?: key.takeWhile { it.isDigit() }.toLongOrNull()
            val bp = pid?.let(getProd)
            dialog = if (bp != null && apakahItemBerat(key, bp)) KasirDialog.Berat(bp.id) else KasirDialog.Edit(key)
        }
    }
    val today = remember(list) { LocalDate.now().toString() }
    val step: (String, Int) -> Unit = { key, d -> apply(stepItem(cart, key, d, getProd, pel, app, nav.priceMode)) }
    val setMode: (String) -> Unit = { m ->
        if (nav.priceMode != m) {
            nav.priceMode = m
            repo.cart.value = repriceCart(cart, pel, getProd, app, m); repo.saveCartToSession()
        }
    }
    val bayar: () -> Unit = {
        // checkout.js openCheckout(): saat menambah item ke transaksi lama, tombol ini mengonfirmasi penambahan
        if (nav.addToTxnId != null) { showCart = false; com.kasirkita.app.ui.riwayat.konfirmasiTambahItem(nav, repo) }
        else if (cart.keranjang.isEmpty()) nav.ui.showToast("Keranjang masih kosong") else { showCart = false; nav.go("checkout") }
    }
    val simpanDraft: () -> Unit = { konfirmasiSimpanDraft(nav, repo) }
    val hutangCount = remember(cart.selPelId, trx) { cart.selPelId?.let { id -> trx.count { it.pelId == id && it.sisa > 0 && !it.dibatalkan } } ?: 0 }

    val custCard: @Composable () -> Unit = {
        // bukaPilihPelangganKasir(): pelanggan tidak boleh diganti saat menambah item ke transaksi yang sudah ada
        CustomerCard(
            pel?.nama ?: nav.tempPelNama.ifEmpty { "Umum" }, hutangCount,
            onHutang = {
                // showHutangPelKasir(): hanya bila pelanggan terpilih punya nota yang belum lunas
                val id = cart.selPelId
                if (id != null && trx.any { it.pelId == id && it.sisa > 0 && !it.dibatalkan }) { nav.hdId = "P_$id"; nav.go("hutang-kasir") }
            },
        ) {
            if (nav.addToTxnId != null) nav.ui.showToast("Tidak bisa mengganti pelanggan saat menambah item ke transaksi!") else nav.go("pilih-pelanggan")
        }
    }
    val main: @Composable (Modifier) -> Unit = { m ->
        Column(m) {
            Column(Modifier.fillMaxWidth().padding(start = 10.dp, end = 10.dp, top = 8.dp, bottom = 2.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                if (!twoCol) custCard()
                Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    KasirSearch(q, { q = it }, Modifier.weight(1f))
                    if (app.fiturReseller) PriceSeg(nav.priceMode, setMode)
                    if (!twoCol && cart.keranjang.isNotEmpty()) CartBtn(cart.keranjang.size) { showCart = true }
                }
            }
            if (grup.isNotEmpty()) {
                Row(Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()).padding(start = 10.dp, end = 10.dp, top = 6.dp, bottom = 8.dp), horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                    GrupTab("SEMUA", nav.kasirGrupId == "semua") { nav.kasirGrupId = "semua" }
                    for (g in grup.sortedWith { a, b -> idCollator.compare(a.nama, b.nama) }) GrupTab(g.nama, nav.kasirGrupId == g.id.toString()) { nav.kasirGrupId = g.id.toString() }
                }
            }
            if (list.isEmpty()) {
                EmptyState("🛒", if (produk.isEmpty()) "Belum ada produk. Tambahkan di Master Data." else "Produk tidak ditemukan")
            } else {
                if (isGrid) {
                    LazyVerticalGrid(
                        GridCells.Fixed(kv), Modifier.weight(1f).fillMaxWidth(),
                        contentPadding = PaddingValues(start = 14.dp, top = 4.dp, end = 14.dp, bottom = 14.dp),
                        verticalArrangement = Arrangement.spacedBy(10.dp), horizontalArrangement = Arrangement.spacedBy(10.dp),
                    ) {
                        gridItems(list, key = { it.id }) { p ->
                            val qty = qtyDiKeranjang(cart, p, app)
                            ProdCard(p, qty, cart, pel, app, nav.priceMode, today, dev.tampilkanGambarProduk, { tambah(p) }, { kurang(p) }, { dialog = KasirDialog.Diskon(p.id) })
                        }
                    }
                } else {
                    LazyColumn(Modifier.weight(1f).fillMaxWidth(), contentPadding = PaddingValues(start = 10.dp, end = 10.dp, bottom = 12.dp), verticalArrangement = Arrangement.spacedBy(7.dp)) {
                        items(list, key = { it.id }) { p ->
                            val qty = qtyDiKeranjang(cart, p, app)
                            ProdRow(p, qty, cart, pel, app, nav.priceMode, today, dev.tampilkanGambarProduk, { tambah(p) }, { kurang(p) }, { dialog = KasirDialog.Diskon(p.id) })
                        }
                    }
                }
            }
        }
    }

    Box(Modifier.fillMaxSize().background(c.bg)) {
        if (twoCol) {
            Row(Modifier.fillMaxSize()) {
                main(Modifier.weight(1f).fillMaxHeight())
                CartPanel(nav, cart, getProd, custCard, app, step, bayar, simpanDraft, openItem)
            }
        } else {
            Column(Modifier.fillMaxSize()) {
                main(Modifier.weight(1f).fillMaxWidth())
                if (cart.keranjang.isNotEmpty()) KasirFooter(cart, app, simpanDraft, bayar, if (nav.addToTxnId != null) "Tambah ke Transaksi" else "Bayar") { showCart = true }
            }
        }
        if (showCart && !twoCol) CartSheet(nav, cart, getProd, app, step, bayar, simpanDraft, { key -> showCart = false; openItem(key) }) { showCart = false }
        when (val d = dialog) {
            is KasirDialog.Varian -> VarianPickerDialog(nav, repo, d.pid, batalDialog, tambahDialog) { apply(it) }
            is KasirDialog.Ecer -> EcerPickerDialog(nav, repo, d.pid, batalDialog, tambahDialog) { apply(it) }
            is KasirDialog.Berat -> BeratPickerDialog(nav, repo, d.pid, { dialog = null }) { apply(it) }
            is KasirDialog.Modifier -> ModifierPickerDialog(nav, repo, d.pid, { dialog = null }) { mods, extra ->
                getProd(d.pid)?.let { apply(tambahDenganModifier(cart, it, 1, mods, extra, pel, app, nav.priceMode)) }
            }
            is KasirDialog.Edit -> EditItemDialog(
                nav, repo, d.key, { dialog = null }, { apply(it) },
                onHapus = { apply(hapusItemKeranjang(cart, d.key)); dialog = null },
                onSimpan = { q, h, cat ->
                    val op = simpanEditItem(cart, d.key, q, h, cat, app)
                    apply(op)
                    if (op.error == null) dialog = null
                },
            )
            is KasirDialog.Diskon -> DiskonInfoDialog(nav, repo, d.pid) { dialog = null }
            null -> {}
        }
    }
}

// ── Bagian atas ──────────────────────────────────────────────

@Composable
private fun CustomerCard(nama: String, hutang: Int, onHutang: () -> Unit, onClick: () -> Unit) {
    val c = KasirTheme.colors
    val shape = RoundedCornerShape(14.dp)
    Row(
        Modifier.fillMaxWidth().clip(shape).background(c.surface).border(1.dp, c.border, shape).clickableNoRipple(onClick).padding(horizontal = 10.dp, vertical = 7.dp),
        verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        Box(Modifier.size(32.dp).clip(RoundedCornerShape(10.dp)).background(if (c.isDark) Color(0x400A7A66) else KvSoft), contentAlignment = Alignment.Center) {
            Text(avInisial(nama), color = if (c.isDark) Color(0xFF5EEAD4) else KvPrimary, fontSize = 12.sp, fontWeight = FontWeight.ExtraBold)
        }
        Column(Modifier.weight(1f)) {
            Text(nama, color = c.text, fontSize = 13.sp, fontWeight = FontWeight.Bold, maxLines = 1, overflow = TextOverflow.Ellipsis)
            Text("Pelanggan", color = c.text3, fontSize = 11.sp)
        }
        if (hutang > 0) {
            Row(
                Modifier.clip(RoundedCornerShape(10.dp)).background(Color(0xFFFDEAEA)).clickableNoRipple(onHutang).padding(start = 10.dp, end = 7.dp, top = 5.dp, bottom = 5.dp),
                verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(6.dp),
            ) {
                Text("Hutang", color = Color(0xFFD93A3A), fontSize = 12.sp, fontWeight = FontWeight.Bold)
                Box(Modifier.defaultMin18().background(Color(0xFFE5484D), RoundedCornerShape(10.dp)), contentAlignment = Alignment.Center) {
                    Text(hutang.toString(), color = Color.White, fontSize = 11.sp, fontWeight = FontWeight.ExtraBold, modifier = Modifier.padding(horizontal = 5.dp))
                }
            }
        }
        Text("›", color = c.text3, fontSize = 16.sp)
    }
}

private fun Modifier.defaultMin18(): Modifier = this.then(Modifier.heightIn(min = 18.dp).widthIn(min = 18.dp))

@Composable
private fun KasirSearch(value: String, onValueChange: (String) -> Unit, modifier: Modifier) {
    val c = KasirTheme.colors
    val shape = RoundedCornerShape(12.dp)
    val st = TextStyle(color = c.text, fontSize = 13.sp)
    Row(
        modifier.height(36.dp).clip(shape).background(c.surface).border(1.dp, c.border, shape).padding(horizontal = 10.dp),
        verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        SvgIcon(listOf("M3 11a8 8 0 1 0 16 0a8 8 0 1 0 -16 0Z", "M21 21l-4.3-4.3"), 16.dp, c.text3, 2f)
        Box(Modifier.weight(1f)) {
            if (value.isEmpty()) Text("Cari produk...", color = c.text3, style = st)
            BasicTextField(value, onValueChange, singleLine = true, textStyle = st, cursorBrush = SolidColor(KvPrimary), modifier = Modifier.fillMaxWidth())
        }
    }
}

@Composable
private fun PriceSeg(mode: String, onChange: (String) -> Unit) {
    val c = KasirTheme.colors
    Row(Modifier.clip(RoundedCornerShape(12.dp)).background(if (c.isDark) c.surface2 else Color(0xFFE3E9E7)).padding(3.dp)) {
        for ((id, lbl) in listOf("konsumen" to "Konsumen", "reseller" to "Reseller")) {
            val on = mode == id
            Text(
                lbl, color = if (on) KvPrimary else c.text2, fontSize = 12.sp, fontWeight = FontWeight.Bold, maxLines = 1,
                modifier = Modifier.clip(RoundedCornerShape(9.dp)).background(if (on) c.surface else Color.Transparent).clickableNoRipple { onChange(id) }.padding(horizontal = 12.dp, vertical = 6.dp),
            )
        }
    }
}

@Composable
private fun CartBtn(count: Int, onClick: () -> Unit) {
    val c = KasirTheme.colors
    Box(Modifier.size(36.dp)) {
        Box(Modifier.fillMaxSize().clip(RoundedCornerShape(12.dp)).background(if (c.isDark) Color(0x400A7A66) else KvSoft).clickableNoRipple(onClick), contentAlignment = Alignment.Center) {
            SvgIcon(KkIcons.kasirCart, 20.dp, KvPrimary, 2f)
        }
        Box(Modifier.align(Alignment.TopEnd).offset(x = 4.dp, y = (-4).dp).defaultMin18().background(Color(0xFFF28B3D), RoundedCornerShape(10.dp)).border(2.dp, c.bg, RoundedCornerShape(10.dp)), contentAlignment = Alignment.Center) {
            Text(if (count > 9) "9+" else count.toString(), color = Color.White, fontSize = 10.sp, fontWeight = FontWeight.ExtraBold, modifier = Modifier.padding(horizontal = 3.dp))
        }
    }
}

@Composable
private fun GrupTab(label: String, on: Boolean, onClick: () -> Unit) {
    val c = KasirTheme.colors
    val shape = RoundedCornerShape(16.dp)
    Box(
        Modifier.height(30.dp).clip(shape).background(if (on) KvPrimary else c.surface).border(1.dp, if (on) KvPrimary else c.border, shape)
            .clickableNoRipple(onClick).padding(horizontal = 14.dp),
        contentAlignment = Alignment.Center,
    ) { Text(label, color = if (on) Color.White else c.text2, fontSize = 12.sp, fontWeight = FontWeight.SemiBold, maxLines = 1) }
}

// ── Baris produk ─────────────────────────────────────────────

@Composable
private fun ProdRow(
    p: Produk, qty: Double, cart: CartState, pel: com.kasirkita.app.data.Pelanggan?, app: com.kasirkita.app.data.AppSett, priceMode: String, today: String, showImg: Boolean,
    onTap: () -> Unit, onMinus: () -> Unit, onPromo: () -> Unit,
) {
    val c = KasirTheme.colors
    val shape = RoundedCornerShape(14.dp)
    val inCart = qty > 0
    val st = stokTampil(p, cart, qty, app)
    val harga = hargaTampil(p, cart, pel, app, priceMode)
    val isBerat = app.ecerAktif && p.isBeratSatuan
    val adaPromo = promoTerjadwalAktif(app, p.id, today).isNotEmpty()
    val bandingColor = when (bandingHarga(harga, p, pel != null, app, priceMode)) {
        HargaBanding.LEBIH_MURAH -> Color(0xFFD97706); HargaBanding.LEBIH_MAHAL -> Color(0xFF16A34A); HargaBanding.SAMA -> KvPrimary
    }
    Row(
        Modifier.fillMaxWidth().then(if (st.pudar) Modifier.alpha(0.5f) else Modifier).clip(shape)
            .background(if (inCart) (if (c.isDark) Color(0x1F0A7A66) else Color(0xFFF3FAF7)) else c.surface)
            .border(1.dp, if (inCart) (if (c.isDark) Color(0x660A7A66) else Color(0xFFB9E2D4)) else c.border, shape)
            .clickableNoRipple(onTap).padding(horizontal = 10.dp, vertical = 7.dp),
        verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        ProdThumb(p, showImg, Modifier.size(38.dp).clip(RoundedCornerShape(11.dp)), 13.sp)
        Column(Modifier.weight(1f)) {
            Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                Text(p.nama, color = c.text, fontSize = 13.sp, fontWeight = FontWeight.Bold, maxLines = 2, overflow = TextOverflow.Ellipsis, modifier = Modifier.weight(1f, fill = false))
                if (app.varianProduk && p.varianAktif && p.varian.isNotEmpty()) {
                    // .pi-vchip (daftar): teks polos kecil di samping nama
                    Text("${p.varian.size} varian", color = c.text3, fontSize = 11.sp, fontWeight = FontWeight.Medium, maxLines = 1)
                }
            }
            Row(Modifier.padding(top = 2.dp), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                Text(fmt(harga), color = bandingColor, fontSize = 12.sp, fontWeight = FontWeight.Bold, fontFamily = Mono)
                if (adaPromo) Image(painterResource(R.drawable.ic_diskon), "Lihat info diskon", Modifier.size(18.dp).clickableNoRipple(onPromo))
                if (isBerat) Text("${fmt(harga)}/${labelSatuanBerat(p)}", color = c.text3, fontSize = 9.sp)
                for ((txt, red) in st.badges) {
                    Text(
                        txt, color = if (red) c.red else c.text2, fontSize = 10.sp, fontWeight = FontWeight.SemiBold, maxLines = 1,
                        modifier = Modifier.clip(RoundedCornerShape(8.dp)).background(if (red) c.redDim else c.surface2).padding(horizontal = 6.dp, vertical = 1.dp),
                    )
                }
            }
            if (isBerat) {
                Text(
                    "⚖️ per ${labelSatuanBerat(p)}", color = c.primary, fontSize = 10.sp, fontWeight = FontWeight.SemiBold,
                    modifier = Modifier.padding(top = 2.dp).clip(RoundedCornerShape(4.dp)).background(c.surface2).padding(horizontal = 4.dp, vertical = 2.dp),
                )
            }
        }
        if (inCart) {
            if (!isBerat) Box(Modifier.size(28.dp).clip(CircleShape).border(1.5.dp, KvPrimary, CircleShape).clickableNoRipple(onMinus), contentAlignment = Alignment.Center) {
                Text("−", color = KvPrimary, fontSize = 18.sp, fontWeight = FontWeight.Bold)
            }
            Text(jsNumberToString(qty), color = Color.White, fontSize = 11.sp, fontWeight = FontWeight.ExtraBold, modifier = Modifier.clip(RoundedCornerShape(14.dp)).background(KvPrimary).padding(horizontal = 10.dp, vertical = 3.dp))
        }
    }
}

/** Kotak gambar produk: foto bila ada dan diaktifkan, selain itu inisial di atas warna avatar (.pi-img-wrap). */
@Composable
private fun ProdThumb(p: Produk, showImg: Boolean, modifier: Modifier, fontSize: TextUnit, overlay: @Composable BoxScope.() -> Unit = {}) {
    val bmp = if (showImg && !p.gambar.isNullOrEmpty()) rememberProductImage(p.gambar) else null
    Box(modifier.background(Color(avWarna(p.nama))), contentAlignment = Alignment.Center) {
        if (bmp != null) Image(bmp, null, Modifier.fillMaxSize(), contentScale = ContentScale.Crop)
        else Text(avInisial(p.nama), color = Color(0x9E3C2D1E), fontSize = fontSize, fontWeight = FontWeight.ExtraBold)
        overlay()
    }
}

/** Kartu produk mode grid (#prod-list.grid-view): gambar persegi + lencana di atasnya, nama, harga. */
@Composable
private fun ProdCard(
    p: Produk, qty: Double, cart: CartState, pel: com.kasirkita.app.data.Pelanggan?, app: com.kasirkita.app.data.AppSett, priceMode: String, today: String, showImg: Boolean,
    onTap: () -> Unit, onMinus: () -> Unit, onPromo: () -> Unit,
) {
    val c = KasirTheme.colors
    val shape = RoundedCornerShape(14.dp)
    val inCart = qty > 0
    val st = stokTampil(p, cart, qty, app)
    val harga = hargaTampil(p, cart, pel, app, priceMode)
    val isBerat = app.ecerAktif && p.isBeratSatuan
    val adaPromo = promoTerjadwalAktif(app, p.id, today).isNotEmpty()
    val bandingColor = when (bandingHarga(harga, p, pel != null, app, priceMode)) {
        HargaBanding.LEBIH_MURAH -> Color(0xFFD97706); HargaBanding.LEBIH_MAHAL -> Color(0xFF16A34A); HargaBanding.SAMA -> KvPrimary
    }
    Column(
        Modifier.fillMaxWidth().then(if (st.pudar) Modifier.alpha(0.45f) else Modifier).clip(shape)
            .background(if (inCart) (if (c.isDark) Color(0xFF0F2A26) else Color(0xFFF3FAF7)) else c.surface)
            .border(1.dp, if (inCart) (if (c.isDark) Color(0xFF1F5A4D) else Color(0xFFB9E2D4)) else c.border, shape)
            .clickableNoRipple(onTap),
    ) {
        ProdThumb(p, showImg, Modifier.fillMaxWidth().aspectRatio(1f), 18.sp) {
            if (inCart && !isBerat) {
                Box(
                    Modifier.align(Alignment.TopStart).padding(6.dp).size(26.dp).clip(CircleShape).background(c.surface).border(1.5.dp, KvPrimary, CircleShape).clickableNoRipple(onMinus),
                    contentAlignment = Alignment.Center,
                ) { Text("−", color = KvPrimary, fontSize = 17.sp, fontWeight = FontWeight.Bold) }
            }
            if (adaPromo) Image(painterResource(R.drawable.ic_diskon), "Lihat info diskon", Modifier.align(Alignment.TopStart).padding(6.dp).size(32.dp).clickableNoRipple(onPromo))
            if (inCart) {
                Text(
                    jsNumberToString(qty), color = Color.White, fontSize = 11.sp, fontWeight = FontWeight.ExtraBold, textAlign = androidx.compose.ui.text.style.TextAlign.Center,
                    modifier = Modifier.align(Alignment.TopEnd).padding(6.dp).clip(RoundedCornerShape(10.dp)).background(KvPrimary).widthIn(min = 20.dp).padding(horizontal = 5.dp, vertical = 2.dp),
                )
            }
            if (app.varianProduk && p.varianAktif && p.varian.isNotEmpty()) {
                Text(
                    "${p.varian.size} varian", color = c.text2, fontSize = 10.5.sp, fontWeight = FontWeight.SemiBold, maxLines = 1,
                    modifier = Modifier.align(Alignment.BottomStart).padding(6.dp).clip(RoundedCornerShape(6.dp)).background(Color.White.copy(alpha = 0.85f)).padding(horizontal = 6.dp, vertical = 1.dp),
                )
            }
            if (st.badges.isNotEmpty()) {
                Row(Modifier.align(Alignment.BottomEnd).padding(6.dp), horizontalArrangement = Arrangement.spacedBy(3.dp)) {
                    for ((txt, red) in st.badges) {
                        Text(
                            txt, color = if (red) c.red else c.text2, fontSize = 10.sp, fontWeight = FontWeight.SemiBold, maxLines = 1,
                            modifier = Modifier.clip(RoundedCornerShape(8.dp)).background(if (red) c.redDim else c.surface2).padding(horizontal = 6.dp, vertical = 1.dp),
                        )
                    }
                }
            }
        }
        Column(Modifier.padding(start = 10.dp, end = 10.dp, top = 7.dp, bottom = 8.dp)) {
            Text(p.nama, color = c.text, fontSize = 12.5.sp, fontWeight = FontWeight.Bold, lineHeight = 15.6.sp, maxLines = 2, overflow = TextOverflow.Ellipsis)
            Text(fmt(harga), color = bandingColor, fontSize = 12.5.sp, fontWeight = FontWeight.Bold, fontFamily = Mono, modifier = Modifier.padding(top = 2.dp))
            if (isBerat) {
                Text("${fmt(harga)}/${labelSatuanBerat(p)}", color = c.text3, fontSize = 9.sp)
                Text(
                    "⚖️ per ${labelSatuanBerat(p)}", color = c.primary, fontSize = 10.sp, fontWeight = FontWeight.SemiBold,
                    modifier = Modifier.padding(top = 2.dp).clip(RoundedCornerShape(4.dp)).background(c.surface2).padding(horizontal = 4.dp, vertical = 2.dp),
                )
            }
        }
    }
}

// ── Footer & keranjang ───────────────────────────────────────

@Composable
private fun KasirFooter(cart: CartState, app: com.kasirkita.app.data.AppSett, onDraft: () -> Unit, onBayar: () -> Unit, labelBayar: String, onOpenCart: () -> Unit) {
    val (total, dibulatkan) = totalTampil(cart, app)
    val items = cart.keranjang.values.sumOf { it.qty }
    Row(
        Modifier.fillMaxWidth().background(Brush.horizontalGradient(listOf(Color(0xFF08695A), KvPrimary))).padding(horizontal = 12.dp, vertical = 8.dp),
        verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        Column(Modifier.weight(1f).clickableNoRipple(onOpenCart)) {
            Text(fmt(total), color = Color.White, fontSize = 17.sp, fontWeight = FontWeight.ExtraBold, maxLines = 1)
            Text(jsNumberToString(items) + " item" + if (dibulatkan) " · Dibulatkan" else "", color = Color.White.copy(alpha = 0.78f), fontSize = 11.sp)
        }
        Box(Modifier.size(38.dp).clip(RoundedCornerShape(12.dp)).background(Color.White.copy(alpha = 0.18f)).clickableNoRipple(onDraft), contentAlignment = Alignment.Center) {
            SvgIcon(KkIcons.homeClock, 20.dp, Color.White, 2f)
        }
        Box(Modifier.widthIn(min = 92.dp).height(38.dp).clip(RoundedCornerShape(12.dp)).background(Color.White).clickableNoRipple(onBayar), contentAlignment = Alignment.Center) {
            Text(labelBayar, color = KvPrimary, fontSize = 14.sp, fontWeight = FontWeight.ExtraBold, modifier = Modifier.padding(horizontal = 16.dp))
        }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun CartRows(nav: AppNav, cart: CartState, getProd: (Long) -> Produk?, step: (String, Int) -> Unit, onOpen: (String) -> Unit) {
    val c = KasirTheme.colors
    val keys = cartKeys(cart)
    if (keys.isEmpty()) { EmptyState("🛒", "Keranjang kosong"); return }
    keys.forEachIndexed { i, key ->
        val v = cart.keranjang.getValue(key)
        val pid = v.prodId ?: key.takeWhile { it.isDigit() }.toLongOrNull()
        val nama = namaItemKeranjang(key, v, getProd)
        val pr = pid?.let(getProd)
        // Harga berwarna bila ada pelanggan: lebih murah dari harga produk = kuning, lebih mahal = hijau.
        val hargaClr = if (cart.selPelId != null && pr != null) (if (v.harga < pr.harga) Color(0xFFD97706) else if (v.harga > pr.harga) Color(0xFF16A34A) else c.text2) else c.text2
        val hargaBold = cart.selPelId != null && pr != null && v.harga != pr.harga
        Row(
            Modifier.fillMaxWidth()
                .then(if (i < keys.lastIndex) Modifier.drawBehind { drawLine(c.border, Offset(0f, size.height), Offset(size.width, size.height), strokeWidth = 1.dp.toPx()) } else Modifier)
                .clickableNoRipple { onOpen(key) }.padding(vertical = 10.dp),
            verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(10.dp),
        ) {
            Box(Modifier.size(34.dp).clip(RoundedCornerShape(10.dp)).background(Color(avWarna(nama))), contentAlignment = Alignment.Center) {
                Text(avInisial(nama), color = Color(0x9E3C2D1E), fontSize = 12.sp, fontWeight = FontWeight.ExtraBold)
            }
            Column(Modifier.weight(1f)) {
                Text(nama, color = c.text, fontSize = 13.sp, fontWeight = FontWeight.Bold, maxLines = 1, overflow = TextOverflow.Ellipsis)
                Text(fmt(v.harga), color = hargaClr, fontSize = 12.sp, fontFamily = Mono, fontWeight = if (hargaBold) FontWeight.Bold else FontWeight.Normal)
                if (v.modifiers.isNotEmpty()) {
                    FlowRow(Modifier.padding(top = 3.dp), horizontalArrangement = Arrangement.spacedBy(4.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                        for (m in v.modifiers) {
                            Text(
                                m.nama + (if (m.harga != 0.0) " +" + com.kasirkita.app.logic.fmtNum(m.harga) else ""), color = c.primary, fontSize = 10.sp, fontWeight = FontWeight.SemiBold,
                                modifier = Modifier.clip(RoundedCornerShape(10.dp)).background(c.primaryDim).padding(horizontal = 8.dp, vertical = 2.dp),
                            )
                        }
                    }
                }
                if (!v.catatan.isNullOrEmpty()) Text("📝 " + v.catatan, color = c.text3, fontSize = 11.sp, modifier = Modifier.padding(top = 2.dp))
            }
            Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                StepBtn("−") { step(key, -1) }
                Text(jsNumberToString(v.qty), color = c.text, fontSize = 13.sp, fontWeight = FontWeight.ExtraBold, modifier = Modifier.widthIn(min = 18.dp))
                StepBtn("+") { step(key, 1) }
            }
            Text(fmt(v.harga * v.qty), color = c.text, fontSize = 13.sp, fontWeight = FontWeight.ExtraBold, fontFamily = Mono, modifier = Modifier.widthIn(min = 70.dp), maxLines = 1)
        }
    }
}

@Composable
private fun StepBtn(label: String, onClick: () -> Unit) {
    Box(Modifier.size(28.dp).clip(CircleShape).border(1.5.dp, KvPrimary, CircleShape).clickableNoRipple(onClick), contentAlignment = Alignment.Center) {
        Text(label, color = KvPrimary, fontSize = 17.sp, fontWeight = FontWeight.Bold)
    }
}

@Composable
private fun CartActions(cart: CartState, app: com.kasirkita.app.data.AppSett, onDraft: () -> Unit, onBayar: () -> Unit, labelBayar: String = "Bayar") {
    val c = KasirTheme.colors
    val (total, dibulatkan) = totalTampil(cart, app)
    Column(Modifier.fillMaxWidth().drawBehind { drawLine(c.border, Offset(0f, 0f), Offset(size.width, 0f), strokeWidth = 1.dp.toPx()) }.padding(16.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
            Text("Total" + if (dibulatkan) " (dibulatkan)" else "", color = c.text2, fontSize = 13.sp, fontWeight = FontWeight.SemiBold)
            Text(fmt(total), color = c.text, fontSize = 18.sp, fontWeight = FontWeight.ExtraBold, fontFamily = Mono)
        }
        Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
            Box(Modifier.size(48.dp).clip(RoundedCornerShape(12.dp)).background(c.surface2).border(1.dp, c.border, RoundedCornerShape(12.dp)).clickableNoRipple(onDraft), contentAlignment = Alignment.Center) {
                SvgIcon(KkIcons.homeClock, 20.dp, c.text2, 2f)
            }
            Box(Modifier.weight(1f).height(48.dp).clip(RoundedCornerShape(12.dp)).background(Brush.horizontalGradient(listOf(Color(0xFF08695A), KvPrimary))).clickableNoRipple(onBayar), contentAlignment = Alignment.Center) {
                Text(labelBayar, color = Color.White, fontSize = 15.sp, fontWeight = FontWeight.ExtraBold)
            }
        }
    }
}

/** Mode 2 kolom (layar >= 680dp): panel keranjang tetap di kanan, kartu pelanggan dipindah ke dalamnya. */
@Composable
private fun CartPanel(
    nav: AppNav, cart: CartState, getProd: (Long) -> Produk?, cust: @Composable () -> Unit, app: com.kasirkita.app.data.AppSett,
    step: (String, Int) -> Unit, onBayar: () -> Unit, onDraft: () -> Unit, onOpen: (String) -> Unit,
) {
    val c = KasirTheme.colors
    Column(Modifier.width(340.dp).fillMaxHeight().background(c.surface).drawBehind { drawLine(c.border, Offset(0f, 0f), Offset(0f, size.height), strokeWidth = 1.dp.toPx()) }) {
        Box(Modifier.padding(start = 10.dp, end = 10.dp, top = 8.dp)) { cust() }
        Row(Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 12.dp), horizontalArrangement = Arrangement.SpaceBetween) {
            Text("Keranjang", color = c.text, fontSize = 15.sp, fontWeight = FontWeight.ExtraBold)
            Text(jsNumberToString(cart.keranjang.values.sumOf { it.qty }) + " item", color = c.text3, fontSize = 12.sp)
        }
        Column(Modifier.weight(1f).verticalScroll(rememberScrollState()).padding(horizontal = 16.dp)) { CartRows(nav, cart, getProd, step, onOpen) }
        if (cart.keranjang.isNotEmpty()) CartActions(cart, app, onDraft, onBayar, if (nav.addToTxnId != null) "Tambah ke Transaksi" else "Bayar")
    }
}

/** Keranjang layar sempit: sheet dari bawah (bukaKeranjangPortrait). */
@Composable
private fun CartSheet(
    nav: AppNav, cart: CartState, getProd: (Long) -> Produk?, app: com.kasirkita.app.data.AppSett,
    step: (String, Int) -> Unit, onBayar: () -> Unit, onDraft: () -> Unit, onOpen: (String) -> Unit, onClose: () -> Unit,
) {
    val c = KasirTheme.colors
    DisposableEffect(Unit) { nav.ui.registerModal(onClose); onDispose { nav.ui.unregisterModal(onClose) } }
    if (cart.keranjang.isEmpty()) { onClose(); return }
    Box(Modifier.fillMaxSize().zIndex(5f).background(Color.Black.copy(alpha = 0.7f)).clickableNoRipple(onClose), contentAlignment = Alignment.BottomCenter) {
        Column(
            Modifier.fillMaxWidth().widthIn(max = 520.dp).heightIn(max = (LocalConfiguration.current.screenHeightDp * 0.8f).dp)
                .clip(RoundedCornerShape(topStart = 20.dp, topEnd = 20.dp)).background(c.surface).clickableNoRipple { },
        ) {
            Box(Modifier.align(Alignment.CenterHorizontally).padding(top = 10.dp, bottom = 6.dp).width(32.dp).height(4.dp).alpha(0.4f).background(c.border2, RoundedCornerShape(99.dp)))
            Row(Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 8.dp), horizontalArrangement = Arrangement.SpaceBetween) {
                Text("Keranjang", color = c.text, fontSize = 17.sp, fontWeight = FontWeight.ExtraBold)
                Text(jsNumberToString(cart.keranjang.values.sumOf { it.qty }) + " item", color = c.text3, fontSize = 12.sp)
            }
            Column(Modifier.weight(1f, fill = false).verticalScroll(rememberScrollState()).padding(horizontal = 16.dp)) { CartRows(nav, cart, getProd, step, onOpen) }
            CartActions(cart, app, onDraft, onBayar, if (nav.addToTxnId != null) "Tambah ke Transaksi" else "Bayar")
        }
    }
}
