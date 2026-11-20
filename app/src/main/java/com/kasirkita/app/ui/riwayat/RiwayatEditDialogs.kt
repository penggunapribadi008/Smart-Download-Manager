package com.kasirkita.app.ui.riwayat

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.TextRange
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.input.TextFieldValue
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.kasirkita.app.data.KasirRepository
import com.kasirkita.app.logic.SisaJenis
import com.kasirkita.app.logic.bayarHutangRiwayat
import com.kasirkita.app.logic.fmt
import com.kasirkita.app.logic.fmtNum
import com.kasirkita.app.logic.gantiPelangganTxn
import com.kasirkita.app.logic.hapusItemRiwayat
import com.kasirkita.app.logic.ikonMetode
import com.kasirkita.app.logic.jsNumberToString
import com.kasirkita.app.logic.metodeRiwayat
import com.kasirkita.app.logic.parseIntJs
import com.kasirkita.app.logic.previewBayarRiwayat
import com.kasirkita.app.logic.simpanEditItemRiwayat
import com.kasirkita.app.nav.AppNav
import com.kasirkita.app.ui.clickableNoRipple
import com.kasirkita.app.ui.components.BtnStyle
import com.kasirkita.app.ui.components.CurrencyInput
import com.kasirkita.app.ui.components.FInput
import com.kasirkita.app.ui.components.KkButton
import com.kasirkita.app.ui.components.KkModal
import com.kasirkita.app.ui.kasir.CatatanItemDialog
import com.kasirkita.app.ui.theme.KasirTheme

// ============================================================
// DIALOG EDIT RIWAYAT (Fase 3c-2) — port riwayat.js: modal-edit-item-rw, modal-bayar-hutang-riwayat (+ potongan, metode),
// modal-ganti-pel-txn (+ nama manual). Perubahan langsung ke repo lalu disimpan (saveDirty).
// ============================================================

private val Mono = FontFamily.Monospace
private val KvPrimary = Color(0xFF0A7A66)

/** Kotak angka besar (jumlah / nominal): hanya digit, rata tengah, font mono. */
@Composable
private fun AngkaBesar(teks: String, onChange: (String) -> Unit, ukuran: Int, modifier: Modifier = Modifier, placeholder: String = "") {
    val c = KasirTheme.colors
    val shape = RoundedCornerShape(12.dp)
    BasicTextField(
        value = TextFieldValue(teks, TextRange(teks.length)), onValueChange = { onChange(it.text) }, singleLine = true, cursorBrush = SolidColor(c.primary),
        textStyle = TextStyle(color = c.text, fontSize = ukuran.sp, fontWeight = FontWeight.ExtraBold, fontFamily = Mono, textAlign = TextAlign.Center),
        keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Number),
        decorationBox = { inner ->
            Box(modifier.fillMaxWidth().clip(shape).background(c.surface2).border(1.5.dp, c.border2, shape).padding(horizontal = 14.dp, vertical = 12.dp), contentAlignment = Alignment.Center) {
                if (teks.isEmpty() && placeholder.isNotEmpty()) Text(placeholder, color = c.text3, fontSize = ukuran.sp, fontFamily = Mono)
                inner()
            }
        },
        modifier = modifier,
    )
}

// ── Ubah item ────────────────────────────────────────────────

@Composable
fun EditItemRiwayatDialog(nav: AppNav, repo: KasirRepository, txnId: Long, idx: Int, onClose: () -> Unit) {
    val c = KasirTheme.colors
    val trx by repo.transaksi.collectAsState()
    val app by repo.appSett.collectAsState()
    val txn = trx.firstOrNull { it.id == txnId }
    val k = txn?.items?.getOrNull(idx)
    if (txn == null || k == null) { onClose(); return }
    val p = repo.getProd(k.prodId)
    val isEcer = k.isEcer || k.isSatuanLain

    var qtyText by remember(txnId, idx) { mutableStateOf(jsNumberToString(k.qty)) }
    var harga by remember(txnId, idx) { mutableStateOf(k.harga.toLong()) }
    var catatan by remember(txnId, idx) { mutableStateOf(k.catatan) }
    var catatanDialog by remember { mutableStateOf(false) }

    val defaultH = p?.harga ?: k.harga
    val pelH = txn.pelId?.let { repo.getPel(it)?.harga?.get(k.prodId.toString()) }
    val shape10 = RoundedCornerShape(10.dp)

    KkModal(nav.ui, onDismiss = onClose, center = true, maxWidth = 440.dp) {
        Row(Modifier.fillMaxWidth().padding(bottom = 4.dp), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            Text(k.nama, color = c.text, fontSize = 19.sp, fontWeight = FontWeight.ExtraBold, maxLines = 1, overflow = TextOverflow.Ellipsis, modifier = Modifier.weight(1f))
            Box(
                Modifier.size(38.dp).clip(shape10).background(if (catatan.isNotEmpty()) c.primaryDim else c.surface2)
                    .border(1.5.dp, if (catatan.isNotEmpty()) c.primary else c.border, shape10).clickableNoRipple { catatanDialog = true },
                contentAlignment = Alignment.Center,
            ) { Text("✎", color = if (catatan.isNotEmpty()) c.primary else c.text3, fontSize = 17.sp) }
        }
        Text("Default: " + fmt(defaultH) + (if (pelH != null) " · Khusus: " + fmt(pelH) else ""), color = c.text2, fontSize = 13.sp, modifier = Modifier.padding(bottom = 12.dp))
        if (app.ubahHarga) {
            Column(Modifier.padding(bottom = 12.dp)) {
                Text(if (isEcer) "Harga Eceran (Rp)" else "Harga (Rp)", color = c.text3, fontSize = 11.sp, fontWeight = FontWeight.Bold, modifier = Modifier.padding(bottom = 6.dp))
                AngkaBesar(if (harga == 0L) "" else fmtNum(harga.toDouble()), { harga = it.filter { ch -> ch.isDigit() }.take(12).toLongOrNull() ?: 0L }, 20)
            }
        }
        Text("Jumlah", color = c.text3, fontSize = 11.sp, fontWeight = FontWeight.Bold, modifier = Modifier.padding(bottom = 6.dp))
        Row(Modifier.fillMaxWidth().padding(bottom = 14.dp), horizontalArrangement = Arrangement.spacedBy(12.dp), verticalAlignment = Alignment.CenterVertically) {
            val shape12 = RoundedCornerShape(12.dp)
            Box(Modifier.size(52.dp).clip(shape12).border(1.5.dp, KvPrimary, shape12).clickableNoRipple { qtyText = maxOf(1, (parseIntJs(qtyText) ?: 1) - 1).toString() }, contentAlignment = Alignment.Center) {
                Text("−", color = KvPrimary, fontSize = 26.sp, fontWeight = FontWeight.Bold)
            }
            AngkaBesar(qtyText, { qtyText = it.filter { ch -> ch.isDigit() }.take(6) }, 24, Modifier.weight(1f))
            Box(Modifier.size(52.dp).clip(shape12).border(1.5.dp, KvPrimary, shape12).clickableNoRipple { qtyText = ((parseIntJs(qtyText) ?: 0) + 1).toString() }, contentAlignment = Alignment.Center) {
                Text("+", color = KvPrimary, fontSize = 26.sp, fontWeight = FontWeight.Bold)
            }
        }
        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            KkButton("✕ Hapus", {
                val h = hapusItemRiwayat(repo.transaksi.value, repo.produk.value, txnId, idx)
                if (h != null) {
                    repo.transaksi.value = h.first; repo.produk.value = h.second
                    repo.saveDirty("transaksi", "produk")
                    onClose(); nav.ui.showToast("Item dihapus.")
                }
            }, Modifier.weight(1f), style = BtnStyle.Red)
            KkButton("Batal", onClose, Modifier.weight(1f))
            KkButton("✓ Simpan", {
                val h = simpanEditItemRiwayat(repo.transaksi.value, repo.produk.value, repo.pelanggan.value, txnId, idx, qtyText, harga.toDouble(), catatan, repo.appSett.value)
                if (h != null) {
                    repo.transaksi.value = h.transaksi; repo.produk.value = h.produk; repo.pelanggan.value = h.pelanggan
                    repo.saveDirty("transaksi", "produk", "pelanggan")
                    if (h.hargaKhususDihapus) nav.ui.showToast("Harga khusus dihapus, memakai harga default")
                    onClose(); nav.ui.showToast("✓ Item diperbarui!")
                }
            }, Modifier.weight(2f), style = BtnStyle.Primary)
        }
    }
    if (catatanDialog) CatatanItemDialog(nav, catatan, onClose = { catatanDialog = false }, onSimpan = { catatan = it; catatanDialog = false })
}

// ── Bayar hutang dari riwayat ────────────────────────────────

@Composable
fun BayarHutangRiwayatDialog(nav: AppNav, repo: KasirRepository, txnId: Long, onClose: () -> Unit) {
    val c = KasirTheme.colors
    val trx by repo.transaksi.collectAsState()
    val app by repo.appSett.collectAsState()
    val t = trx.firstOrNull { it.id == txnId }
    if (t == null) { onClose(); return }
    var bayar by remember(txnId) { mutableStateOf(t.sisa.toLong().toString()) }
    var diskon by remember(txnId) { mutableStateOf(0L) }
    var metode by remember(txnId) { mutableStateOf("Tunai") }
    var subDialog by remember { mutableStateOf<String?>(null) }
    val bayarNilai = bayar.toLongOrNull()?.toDouble() ?: 0.0
    val prev = previewBayarRiwayat(t.sisa, diskon.toDouble(), bayarNilai)
    val shape = RoundedCornerShape(10.dp)

    KkModal(nav.ui, onDismiss = onClose, center = true, maxWidth = 420.dp) {
        Text("Bayar · " + t.pelNama, color = c.text, fontSize = 19.sp, fontWeight = FontWeight.ExtraBold, modifier = Modifier.padding(bottom = 4.dp))
        Text("Sisa Hutang: " + fmt(t.sisa), color = c.text2, fontSize = 13.sp, modifier = Modifier.padding(bottom = 16.dp))
        Row(Modifier.fillMaxWidth().padding(bottom = 12.dp), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            Text(
                if (diskon > 0) "- " + fmt(diskon.toDouble()) else "Potongan", color = if (diskon > 0) KvPrimary else c.text, fontSize = 13.sp, fontWeight = FontWeight.SemiBold,
                textAlign = TextAlign.Center, maxLines = 1, overflow = TextOverflow.Ellipsis,
                modifier = Modifier.weight(1f).clip(shape).background(c.surface2).border(1.5.dp, if (diskon > 0) KvPrimary else c.border, shape).clickableNoRipple { subDialog = "potongan" }.padding(horizontal = 8.dp, vertical = 10.dp),
            )
            Text(
                metode, color = KvPrimary, fontSize = 13.sp, fontWeight = FontWeight.Bold, textAlign = TextAlign.Center, maxLines = 1, overflow = TextOverflow.Ellipsis,
                modifier = Modifier.weight(1f).clip(shape).border(2.dp, KvPrimary, shape).clickableNoRipple { subDialog = "metode" }.padding(horizontal = 8.dp, vertical = 10.dp),
            )
        }
        Text("Jumlah Dibayar (Rp)", color = c.text3, fontSize = 11.sp, fontWeight = FontWeight.Bold, modifier = Modifier.padding(bottom = 6.dp))
        AngkaBesar(if (bayar.isEmpty()) "" else fmtNum(bayarNilai), { bayar = it.filter { ch -> ch.isDigit() }.trimStart('0').take(13) }, 22)
        val (bg, fg) = when (prev.jenis) {
            SisaJenis.KURANG -> Color(0x1FEF4444) to Color(0xFFEF4444)
            SisaJenis.KEMBALI -> Color(0x21EAB308) to Color(0xFFB45309)
            SisaJenis.PAS -> Color(0x2610B981) to Color(0xFF059669)
        }
        Text(prev.teks, color = fg, fontSize = 12.sp, fontWeight = FontWeight.Bold, textAlign = TextAlign.Center, modifier = Modifier.fillMaxWidth().padding(top = 8.dp, bottom = 14.dp).clip(RoundedCornerShape(8.dp)).background(bg).padding(horizontal = 10.dp, vertical = 5.dp))
        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            KkButton("Batal", onClose, Modifier.weight(1f))
            KkButton("✓ Konfirmasi", {
                repo.transaksi.value = bayarHutangRiwayat(repo.transaksi.value, txnId, diskon.toDouble(), bayarNilai, metode)
                repo.saveDirty("transaksi")
                onClose(); nav.ui.showToast("✓ Pembayaran dicatat!")
            }, Modifier.weight(2f), style = BtnStyle.Primary)
        }
    }
    when (subDialog) {
        "potongan" -> {
            var teks by remember { mutableStateOf(if (diskon > 0) diskon.toString() else "") }
            KkModal(nav.ui, onDismiss = { subDialog = null }, center = true, maxWidth = 380.dp) {
                Text("🏷️ Potongan / Diskon", color = c.text, fontSize = 19.sp, fontWeight = FontWeight.ExtraBold, modifier = Modifier.padding(bottom = 4.dp))
                Text("Masukkan jumlah potongan", color = c.text2, fontSize = 13.sp, modifier = Modifier.padding(bottom = 14.dp))
                AngkaBesar(if (teks.isEmpty()) "" else fmtNum(teks.toLong().toDouble()), { teks = it.filter { ch -> ch.isDigit() }.trimStart('0').take(12) }, 20, placeholder = "0")
                Row(Modifier.fillMaxWidth().padding(top = 16.dp), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    KkButton("Batal", { subDialog = null }, Modifier.weight(1f))
                    KkButton("✓ Terapkan", { diskon = teks.toLongOrNull() ?: 0L; subDialog = null }, Modifier.weight(2f), style = BtnStyle.Primary)
                }
            }
        }
        "metode" -> KkModal(nav.ui, onDismiss = { subDialog = null }, center = true, maxWidth = 380.dp) {
            Text("💳 Metode Pembayaran", color = c.text, fontSize = 19.sp, fontWeight = FontWeight.ExtraBold, modifier = Modifier.padding(bottom = 4.dp))
            Text("Pilih metode bayar", color = c.text2, fontSize = 13.sp, modifier = Modifier.padding(bottom = 16.dp))
            metodeRiwayat(app).chunked(3).forEach { baris ->
                Row(Modifier.fillMaxWidth().padding(bottom = 8.dp), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    baris.forEach { m ->
                        val on = m == metode
                        Column(
                            Modifier.weight(1f).clip(RoundedCornerShape(12.dp)).background(if (on) c.primary else c.surface2).border(2.dp, if (on) c.primary else c.border, RoundedCornerShape(12.dp))
                                .clickableNoRipple { metode = m; subDialog = null }.padding(horizontal = 8.dp, vertical = 12.dp),
                            horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(3.dp),
                        ) {
                            Text(ikonMetode(m), fontSize = 18.sp)
                            Text(m, color = if (on) Color.White else c.text, fontSize = 13.sp, fontWeight = FontWeight.Bold, textAlign = TextAlign.Center)
                            if (on) Text("✓ Dipilih", color = Color.White.copy(alpha = 0.8f), fontSize = 10.sp)
                        }
                    }
                    repeat(3 - baris.size) { Box(Modifier.weight(1f)) }
                }
            }
            KkButton("Tutup", { subDialog = null }, Modifier.fillMaxWidth().padding(top = 8.dp))
        }
    }
}

// ── Ganti pelanggan ──────────────────────────────────────────

/** `onSelesai` menutup dialog ini beserta modal pengaturan di belakangnya (JS menutup modal-ganti-pel-txn dan modal-txn-sett). */
@Composable
fun GantiPelangganDialog(nav: AppNav, repo: KasirRepository, txnId: Long, onBatal: () -> Unit, onSelesai: () -> Unit) {
    val c = KasirTheme.colors
    val pelanggan by repo.pelanggan.collectAsState()
    var q by remember { mutableStateOf("") }
    var manual by remember { mutableStateOf(false) }
    val fil = pelanggan.filter { q.isEmpty() || it.nama.lowercase().contains(q.lowercase()) }
    fun simpan(pelId: Long?, nama: String, pesan: String) {
        repo.transaksi.value = gantiPelangganTxn(repo.transaksi.value, txnId, pelId, nama)
        repo.saveDirty("transaksi")
        onSelesai(); nav.ui.showToast(pesan)
    }
    KkModal(nav.ui, onDismiss = onBatal, center = true, maxWidth = 400.dp, radius = 20.dp, contentPadding = 0.dp) {
        Column(Modifier.fillMaxWidth().padding(start = 20.dp, end = 20.dp, top = 18.dp, bottom = 12.dp)) {
            Text("👤 Ganti Pelanggan", color = c.text, fontSize = 16.sp, fontWeight = FontWeight.Bold, modifier = Modifier.padding(bottom = 12.dp))
            FInput(q, { q = it }, Modifier.fillMaxWidth(), placeholder = "Cari nama pelanggan...")
        }
        Box(Modifier.fillMaxWidth().height(1.dp).background(c.border))
        if (fil.isEmpty()) Text("Tidak ditemukan", color = c.text3, fontSize = 14.sp, textAlign = TextAlign.Center, modifier = Modifier.fillMaxWidth().padding(16.dp))
        fil.forEach { pl ->
            Row(Modifier.fillMaxWidth().clickableNoRipple { simpan(pl.id, pl.nama, "Pelanggan diubah ke " + pl.nama + "!") }.padding(horizontal = 18.dp, vertical = 14.dp), verticalAlignment = Alignment.CenterVertically) {
                Column(Modifier.weight(1f)) {
                    Text(pl.nama, color = c.text, fontSize = 15.sp, fontWeight = FontWeight.SemiBold)
                    if (pl.telp.isNotEmpty()) Text(pl.telp, color = c.text2, fontSize = 13.sp)
                }
                Text("›", color = c.text3, fontSize = 16.sp)
            }
        }
        Box(Modifier.fillMaxWidth().height(1.dp).background(c.border))
        Row(Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 12.dp), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            KkButton("👤 Umum", { simpan(null, "Umum", "Pelanggan dikosongkan.") }, Modifier.weight(1f), small = true)
            KkButton("✏️ Manual", { manual = true }, Modifier.weight(1f), small = true)
            KkButton("Batal", onBatal, Modifier.weight(1f), style = BtnStyle.Red, small = true)
        }
    }
    if (manual) {
        var nama by remember { mutableStateOf("") }
        KkModal(nav.ui, onDismiss = { manual = false }, center = true, maxWidth = 360.dp) {
            Text("✏️ Nama Pelanggan Manual", color = c.text, fontSize = 19.sp, fontWeight = FontWeight.ExtraBold, modifier = Modifier.padding(bottom = 12.dp))
            FInput(nama, { nama = it }, Modifier.fillMaxWidth(), placeholder = "Nama pelanggan sementara...")
            Row(Modifier.fillMaxWidth().padding(top = 12.dp), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                KkButton("Batal", { manual = false }, Modifier.weight(1f))
                KkButton("✓ Simpan", {
                    val n = nama.trim()
                    if (n.isEmpty()) nav.ui.showToast("Nama tidak boleh kosong") else simpan(null, n, "Pelanggan diubah ke $n!")
                }, Modifier.weight(2f), style = BtnStyle.Primary)
            }
        }
    }
}
