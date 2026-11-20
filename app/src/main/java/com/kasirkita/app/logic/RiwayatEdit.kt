package com.kasirkita.app.logic

import com.kasirkita.app.data.AppSett
import com.kasirkita.app.data.CartState
import com.kasirkita.app.data.Pelanggan
import com.kasirkita.app.data.Produk
import com.kasirkita.app.data.Transaksi
import com.kasirkita.app.data.TxnItem
import kotlin.math.abs
import kotlin.math.max

// ============================================================
// RIWAYAT — EDIT TRANSAKSI (Fase 3c-2), port riwayat.js:
// editItemRiwayat, gantiPelangganTxn, bayarHutangDariRiwayat (+previewBayarRiwayat, konfirmasiBayarRiwayat),
// tambahItemRiwayat/konfirmasiTambahItem, recalcTxn. Fungsi murni: pemanggil menyimpan hasilnya ke repo.
// ============================================================

/** recalcTxn(): total = jumlah harga × qty (diskon/pajak lama TIDAK ikut, seperti JS); sisa = total − bayar (min 0). */
fun hitungUlangTxn(t: Transaksi): Transaksi {
    val total = t.items.sumOf { it.harga * it.qty }
    return t.copy(total = total, sisa = max(0.0, total - t.bayar))
}

private fun ubahStok(produk: List<Produk>, prodId: Long, varIdx: Int?, op: (Double) -> Double): List<Produk> = produk.map { p ->
    when {
        p.id != prodId || !p.stokAktif -> p
        varIdx != null && p.varianAktif && p.varian.getOrNull(varIdx) != null ->
            p.copy(varian = p.varian.mapIndexed { i, v -> if (i == varIdx) v.copy(stok = op(v.stok)) else v })
        !p.varianAktif -> p.copy(stok = op(p.stok ?: 0.0))
        else -> p
    }
}

/** Stok kembali +n (item dihapus/dikurangi): varian bila ada, selain itu produk tanpa varian; tanpa pembulatan ke 0. */
fun stokTambah(produk: List<Produk>, prodId: Long, varIdx: Int?, n: Double): List<Produk> = ubahStok(produk, prodId, varIdx) { it + n }

/** Stok berkurang n (min 0); n negatif berarti stok bertambah. */
fun stokKurang(produk: List<Produk>, prodId: Long, varIdx: Int?, n: Double): List<Produk> = ubahStok(produk, prodId, varIdx) { max(0.0, it - n) }

class EditItemHasil(val transaksi: List<Transaksi>, val produk: List<Produk>, val pelanggan: List<Pelanggan>, val hargaKhususDihapus: Boolean)

/**
 * Tombol Simpan di dialog ubah item (editItemRiwayat). Jumlah kosong/0 → 1; harga 0 (kosong) → harga lama; bila `ubahHarga` mati harga tidak berubah.
 * Stok mengikuti selisih jumlah; harga khusus pelanggan diperbarui hanya untuk item kemasan pada transaksi bernama pelanggan.
 */
fun simpanEditItemRiwayat(
    trx: List<Transaksi>, produk: List<Produk>, pelanggan: List<Pelanggan>, txnId: Long, idx: Int,
    qtyText: String, hargaBaru: Double, catatan: String, app: AppSett,
): EditItemHasil? {
    val txn = trx.firstOrNull { it.id == txnId } ?: return null
    val k = txn.items.getOrNull(idx) ?: return null
    val q = parseIntJs(qtyText)
    val newQty = if (q == null || q == 0) 1 else q
    val newH = if (app.ubahHarga) (hargaBaru.takeIf { it != 0.0 } ?: k.harga) else k.harga
    val pr = produk.firstOrNull { it.id == k.prodId }
    val diff = newQty - k.qty
    var prod2 = produk
    if (pr != null && pr.stokAktif && diff != 0.0) prod2 = stokKurang(produk, k.prodId, k.varIdx, diff)
    val item = k.copy(qty = newQty.toDouble(), harga = newH, catatan = catatan.trim())
    var pel2 = pelanggan
    var dihapus = false
    val isEcer = k.isEcer || k.isSatuanLain
    if (app.ubahHarga && txn.pelId != null && !isEcer) {
        val pel = pelanggan.firstOrNull { it.id == txn.pelId }
        if (pel != null && k.prodId != 0L) {
            val (np, res) = setHargaKhususPelanggan(pel, k.prodId.toString(), newH, prod = pr)
            pel2 = pelanggan.map { if (it.id == np.id) np else it }
            dihapus = res == HargaKhususResult.DELETED
        }
    }
    val baru = hitungUlangTxn(txn.copy(items = txn.items.mapIndexed { i, x -> if (i == idx) item else x }))
    return EditItemHasil(trx.map { if (it.id == txnId) baru else it }, prod2, pel2, dihapus)
}

/** Tombol ✕ Hapus di dialog ubah item: stok dikembalikan sebanyak qty, total dihitung ulang (nota boleh jadi kosong, seperti JS). */
fun hapusItemRiwayat(trx: List<Transaksi>, produk: List<Produk>, txnId: Long, idx: Int): Pair<List<Transaksi>, List<Produk>>? {
    val txn = trx.firstOrNull { it.id == txnId } ?: return null
    val k = txn.items.getOrNull(idx) ?: return null
    val prod2 = stokTambah(produk, k.prodId, k.varIdx, k.qty)
    val baru = hitungUlangTxn(txn.copy(items = txn.items.filterIndexed { i, _ -> i != idx }))
    return trx.map { if (it.id == txnId) baru else it } to prod2
}

// ── Bayar hutang dari riwayat ────────────────────────────────

/** previewBayarRiwayat(): sisa setelah potongan dan pembayaran. */
fun previewBayarRiwayat(sisa: Double, diskon: Double, bayar: Double): SisaInfo {
    val s = sisa - diskon - bayar
    return when {
        s > 0 -> SisaInfo(SisaJenis.KURANG, "Kurang: " + fmt(s))
        s == 0.0 -> SisaInfo(SisaJenis.PAS, "Lunas")
        else -> SisaInfo(SisaJenis.KEMBALI, "Kembali: " + fmt(abs(s)))
    }
}

/**
 * konfirmasiBayarRiwayat(): potongan menambah `diskon` dan mengurangi total & sisa; pembayaran menambah `bayar`, mengurangi sisa, dan
 * mengganti `metode`. Tidak mencatat `riwayatBayar` dan tidak membatasi `bayar` ≤ sisa (seperti JS).
 */
fun bayarHutangRiwayat(trx: List<Transaksi>, txnId: Long, diskon: Double, bayar: Double, metode: String): List<Transaksi> =
    trx.map { t ->
        if (t.id != txnId) t else {
            var x = t
            if (diskon > 0) x = x.copy(diskon = x.diskon + diskon, total = max(0.0, x.total - diskon), sisa = max(0.0, x.sisa - diskon))
            if (bayar > 0) x = x.copy(bayar = x.bayar + bayar, sisa = max(0.0, x.sisa - bayar), metode = metode)
            x
        }
    }

/** Daftar metode di dialog bayar riwayat: metodeList (default "Tunai"), "Tunai" dipastikan paling depan. */
fun metodeRiwayat(app: AppSett): List<String> {
    val m = app.metodeList.ifEmpty { "Tunai" }.split(",").map { it.trim() }.filter { it.isNotEmpty() }.toMutableList()
    if ("Tunai" !in m) m.add(0, "Tunai")
    return m
}

fun ikonMetode(m: String): String = when (m) { "Tunai" -> "💵"; "Transfer" -> "🏦"; "QRIS" -> "📱"; else -> "💳" }

// ── Ganti pelanggan ──────────────────────────────────────────

/** Pelanggan terdaftar (pelId) atau Umum/manual (pelId null, nama bebas). Alamat tidak ikut berubah (seperti JS). */
fun gantiPelangganTxn(trx: List<Transaksi>, txnId: Long, pelId: Long?, nama: String): List<Transaksi> =
    trx.map { if (it.id == txnId) it.copy(pelId = pelId, pelNama = nama) else it }

// ── Tambah item ke transaksi lama ────────────────────────────

class TambahItemHasil(val transaksi: List<Transaksi>, val produk: List<Produk>)

/**
 * konfirmasiTambahItem(): setiap item keranjang digabung ke item nota dengan produk+varian yang sama (qty ditambah), atau ditambahkan
 * sebagai item baru (hanya prodId, nama, harga, qty, varIdx — seperti JS). Stok produk dikurangi. null bila nota tidak ada / keranjang kosong.
 * Catatan: item eceran (key "id_ec") ikut digabung ke item kemasan produk yang sama — perilaku JS yang tidak diubah.
 */
fun tambahItemKeTransaksi(trx: List<Transaksi>, produk: List<Produk>, txnId: Long, cart: CartState): TambahItemHasil? {
    val txn = trx.firstOrNull { it.id == txnId } ?: return null
    if (cart.keranjang.isEmpty()) return null
    var items = txn.items
    var prod2 = produk
    for (key in jsKeyOrder(cart.keranjang.keys)) {
        val v = cart.keranjang.getValue(key)
        val pid = v.prodId ?: key.takeWhile { it.isDigit() }.toLongOrNull() ?: 0L
        val p = produk.firstOrNull { it.id == pid }
        val ex = items.indexOfFirst { it.prodId == pid && it.varIdx == v.varIdx }
        items = if (ex >= 0) items.mapIndexed { i, x -> if (i == ex) x.copy(qty = x.qty + v.qty) else x }
        else items + TxnItem(prodId = pid, nama = v.nama ?: p?.nama ?: "Item", harga = v.harga, qty = v.qty, varIdx = v.varIdx)
        if (p != null && p.stokAktif) prod2 = stokKurang(prod2, pid, v.varIdx, v.qty)
    }
    val baru = hitungUlangTxn(txn.copy(items = items))
    return TambahItemHasil(trx.map { if (it.id == txnId) baru else it }, prod2)
}
