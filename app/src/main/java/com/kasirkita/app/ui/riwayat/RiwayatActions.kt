package com.kasirkita.app.ui.riwayat

import com.kasirkita.app.data.KasirRepository
import com.kasirkita.app.data.Transaksi
import com.kasirkita.app.logic.tambahItemKeTransaksi
import com.kasirkita.app.nav.AppNav

// ============================================================
// RIWAYAT — tambah produk ke transaksi lama (Fase 3c-2): tambahItemRiwayat + konfirmasiTambahItem (riwayat.js)
// ============================================================

/** "Tambah produk" di detail transaksi: buka Kasir dengan pelanggan nota; tombol Bayar berubah menjadi "Tambah ke Transaksi". */
fun tambahItemRiwayat(nav: AppNav, repo: KasirRepository, t: Transaksi) {
    repo.cart.value = repo.cart.value.copy(selPelId = t.pelId) // keranjang yang sudah terisi tidak dikosongkan (seperti JS)
    repo.saveCartToSession()
    nav.addToTxnId = t.id
    nav.go("kasir")
    nav.ui.showToast("Tambah item, lalu tap \"Tambah ke Transaksi\"")
}

/** Tombol "Tambah ke Transaksi" (menggantikan Bayar/openCheckout saat `nav.addToTxnId` terisi). */
fun konfirmasiTambahItem(nav: AppNav, repo: KasirRepository) {
    val tid = nav.addToTxnId ?: return
    val cart = repo.cart.value
    val h = tambahItemKeTransaksi(repo.transaksi.value, repo.produk.value, tid, cart) ?: return
    repo.transaksi.value = h.transaksi
    repo.produk.value = h.produk
    repo.cart.value = com.kasirkita.app.data.CartState(selPelId = cart.selPelId) // keranjang kosong; pelanggan tetap (seperti JS)
    nav.addToTxnId = null
    repo.saveDirty("transaksi", "produk")
    repo.saveCartToSession()
    nav.ui.showToast("✓ Item ditambahkan ke transaksi!")
    nav.openTxnDetail(tid)
}
