package com.kasirkita.app

import com.kasirkita.app.data.AppSett
import com.kasirkita.app.data.CartState
import com.kasirkita.app.data.KeranjangItem
import com.kasirkita.app.data.Pelanggan
import com.kasirkita.app.data.Produk
import com.kasirkita.app.data.Transaksi
import com.kasirkita.app.data.TxnItem
import com.kasirkita.app.data.Varian
import com.kasirkita.app.logic.SisaJenis
import com.kasirkita.app.logic.bayarHutangRiwayat
import com.kasirkita.app.logic.gantiPelangganTxn
import com.kasirkita.app.logic.hapusItemRiwayat
import com.kasirkita.app.logic.hitungUlangTxn
import com.kasirkita.app.logic.metodeRiwayat
import com.kasirkita.app.logic.previewBayarRiwayat
import com.kasirkita.app.logic.simpanEditItemRiwayat
import com.kasirkita.app.logic.stokKurang
import com.kasirkita.app.logic.stokTambah
import com.kasirkita.app.logic.tambahItemKeTransaksi
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class RiwayatEditTest {
    private val kopi = Produk(id = 1, nama = "Kopi", harga = 10000.0, stokAktif = true, stok = 20.0)
    private val teh = Produk(id = 2, nama = "Teh", harga = 5000.0, stokAktif = true, varianAktif = true, varian = listOf(Varian("Besar", 6000.0, 8.0), Varian("Kecil", 0.0, 5.0)), stok = 99.0)
    private val produk = listOf(kopi, teh)
    private val txn = Transaksi(
        id = 7, pelId = 9, pelNama = "Budi",
        items = listOf(TxnItem(prodId = 1, nama = "Kopi", harga = 10000.0, qty = 2.0), TxnItem(prodId = 2, nama = "Teh Besar", harga = 6000.0, qty = 1.0, varIdx = 0)),
        total = 30000.0, bayar = 10000.0, sisa = 20000.0, diskon = 0.0,
    )
    private val pel = Pelanggan(id = 9, nama = "Budi")

    @Test fun hitungUlangMengabaikanDiskonLama() {
        val t = hitungUlangTxn(txn.copy(diskon = 5000.0, total = 25000.0))
        assertEquals(26000.0, t.total, 0.0) // 2×10000 + 6000
        assertEquals(16000.0, t.sisa, 0.0)
        assertEquals(0.0, hitungUlangTxn(txn.copy(bayar = 99999.0)).sisa, 0.0)
    }

    @Test fun stokVarianLaluProduk() {
        // varian dipakai: hanya varian berubah
        val a = stokKurang(produk, 2, 0, 3.0)
        assertEquals(5.0, a[1].varian[0].stok, 0.0)
        assertEquals(99.0, a[1].stok!!, 0.0)
        // produk tanpa varian
        assertEquals(17.0, stokKurang(produk, 1, null, 3.0)[0].stok!!, 0.0)
        assertEquals(0.0, stokKurang(produk, 1, null, 50.0)[0].stok!!, 0.0)    // tidak negatif
        assertEquals(23.0, stokTambah(produk, 1, null, 3.0)[0].stok!!, 0.0)
        assertEquals(23.0, stokKurang(produk, 1, null, -3.0)[0].stok!!, 0.0)    // n negatif = bertambah
        // produk berstok tidak aktif / produk varian tanpa varIdx tidak berubah
        assertEquals(20.0, stokKurang(listOf(kopi.copy(stokAktif = false)), 1, null, 3.0)[0].stok!!, 0.0)
        assertEquals(99.0, stokKurang(produk, 2, null, 3.0)[1].stok!!, 0.0)
    }

    @Test fun editItemJumlahHargaStokDanHargaKhusus() {
        val app = AppSett(ubahHarga = true)
        val h = simpanEditItemRiwayat(listOf(txn), produk, listOf(pel), 7, 0, "5", 8000.0, "  tanpa gula ", app)!!
        val t = h.transaksi[0]
        assertEquals(5.0, t.items[0].qty, 0.0)
        assertEquals(8000.0, t.items[0].harga, 0.0)
        assertEquals("tanpa gula", t.items[0].catatan)
        assertEquals(46000.0, t.total, 0.0)       // 5×8000 + 6000
        assertEquals(36000.0, t.sisa, 0.0)
        assertEquals(17.0, h.produk[0].stok!!, 0.0) // qty naik 3 → stok −3
        assertEquals(8000.0, h.pelanggan[0].harga["1"]!!, 0.0)
        assertFalse(h.hargaKhususDihapus)
        // harga sama dengan default → harga khusus dihapus, ada pemberitahuan
        val sama = simpanEditItemRiwayat(listOf(txn), produk, listOf(pel.copy(harga = mapOf("1" to 7000.0))), 7, 0, "2", 10000.0, "", app)!!
        assertTrue(sama.hargaKhususDihapus)
        assertTrue(sama.pelanggan[0].harga.isEmpty())
        // jumlah turun → stok kembali: "0" dianggap 1 (qty 2 → 1), harga 0 = harga lama; stok 20 + 1
        assertEquals(21.0, simpanEditItemRiwayat(listOf(txn), produk, listOf(pel), 7, 0, "0", 0.0, "", AppSett())!!.produk[0].stok!!, 0.0)
    }

    @Test fun editItemTanpaUbahHargaDanItemEcer() {
        // ubahHarga mati: harga tidak berubah, pelanggan tidak disentuh
        val h = simpanEditItemRiwayat(listOf(txn), produk, listOf(pel), 7, 0, "3", 99999.0, "", AppSett(ubahHarga = false))!!
        assertEquals(10000.0, h.transaksi[0].items[0].harga, 0.0)
        assertTrue(h.pelanggan[0].harga.isEmpty())
        // item eceran: harga khusus pelanggan tidak diubah
        val ecer = txn.copy(items = listOf(TxnItem(prodId = 1, nama = "Batang Kopi", harga = 1000.0, qty = 1.0, isEcer = true)))
        val e = simpanEditItemRiwayat(listOf(ecer), produk, listOf(pel), 7, 0, "1", 1500.0, "", AppSett(ubahHarga = true))!!
        assertTrue(e.pelanggan[0].harga.isEmpty())
        assertEquals(1500.0, e.transaksi[0].items[0].harga, 0.0)
        // nota/item tidak ada
        assertNull(simpanEditItemRiwayat(listOf(txn), produk, listOf(pel), 99, 0, "1", 1.0, "", AppSett()))
        assertNull(simpanEditItemRiwayat(listOf(txn), produk, listOf(pel), 7, 9, "1", 1.0, "", AppSett()))
    }

    @Test fun hapusItemMengembalikanStok() {
        val (t, p) = hapusItemRiwayat(listOf(txn), produk, 7, 1)!!
        assertEquals(1, t[0].items.size)
        assertEquals(20000.0, t[0].total, 0.0)
        assertEquals(10000.0, t[0].sisa, 0.0)
        assertEquals(9.0, p[1].varian[0].stok, 0.0)   // varian Besar 8 + 1
        val (kosong, _) = hapusItemRiwayat(listOf(txn.copy(items = listOf(txn.items[0]))), produk, 7, 0)!!
        assertTrue(kosong[0].items.isEmpty())
        assertEquals(0.0, kosong[0].total, 0.0)
    }

    @Test fun bayarHutangDenganPotongan() {
        // sisa 20000: potongan 2000 lalu bayar 5000 → sisa 13000, diskon 2000, total 28000, bayar 15000, metode QRIS
        val t = bayarHutangRiwayat(listOf(txn), 7, 2000.0, 5000.0, "QRIS")[0]
        assertEquals(2000.0, t.diskon, 0.0)
        assertEquals(28000.0, t.total, 0.0)
        assertEquals(15000.0, t.bayar, 0.0)
        assertEquals(13000.0, t.sisa, 0.0)
        assertEquals("QRIS", t.metode)
        // tanpa pembayaran: metode tidak berubah
        assertEquals("Tunai", bayarHutangRiwayat(listOf(txn), 7, 1000.0, 0.0, "QRIS")[0].metode)
        // bayar lebih dari sisa: sisa berhenti di 0
        assertEquals(0.0, bayarHutangRiwayat(listOf(txn), 7, 0.0, 99999.0, "Tunai")[0].sisa, 0.0)
        // nota lain tidak tersentuh
        assertEquals(20000.0, bayarHutangRiwayat(listOf(txn, txn.copy(id = 8)), 7, 0.0, 5000.0, "Tunai")[1].sisa, 0.0)
    }

    @Test fun previewBayar() {
        assertEquals("Kurang: Rp 13.000", previewBayarRiwayat(20000.0, 2000.0, 5000.0).teks)
        assertEquals(SisaJenis.PAS, previewBayarRiwayat(20000.0, 2000.0, 18000.0).jenis)
        assertEquals("Lunas", previewBayarRiwayat(20000.0, 2000.0, 18000.0).teks)
        assertEquals("Kembali: Rp 1.000", previewBayarRiwayat(20000.0, 0.0, 21000.0).teks)
    }

    @Test fun daftarMetodeTunaiSelaluAda() {
        assertEquals(listOf("Tunai", "Transfer Bank", "QRIS", "Dana"), metodeRiwayat(AppSett(metodeList = "Transfer Bank,QRIS,Dana")))
        assertEquals(listOf("Transfer", "Tunai"), metodeRiwayat(AppSett(metodeList = "Transfer, Tunai")))
        assertEquals(listOf("Tunai"), metodeRiwayat(AppSett(metodeList = "")))
    }

    @Test fun gantiPelanggan() {
        val a = gantiPelangganTxn(listOf(txn, txn.copy(id = 8)), 7, 12, "Ani")
        assertEquals(12L, a[0].pelId); assertEquals("Ani", a[0].pelNama); assertEquals(9L, a[1].pelId)
        val u = gantiPelangganTxn(listOf(txn), 7, null, "Umum")[0]
        assertNull(u.pelId); assertEquals("Umum", u.pelNama)
    }

    @Test fun tambahItemKeTransaksi() {
        val cart = CartState(
            mapOf(
                "1" to KeranjangItem(harga = 10000.0, qty = 3.0),                       // produk yang sudah ada → qty bertambah
                "2_v1" to KeranjangItem(harga = 5000.0, qty = 2.0, prodId = 2, varIdx = 1, nama = "Teh Kecil"), // varian baru → item baru
            ),
            listOf("1", "2_v1"),
        )
        val h = tambahItemKeTransaksi(listOf(txn), produk, 7, cart)!!
        val t = h.transaksi[0]
        assertEquals(3, t.items.size)
        assertEquals(5.0, t.items[0].qty, 0.0)
        assertEquals("Teh Kecil", t.items[2].nama)
        assertEquals(1, t.items[2].varIdx)
        assertEquals(10000.0 * 5 + 6000.0 + 5000.0 * 2, t.total, 0.0)
        assertEquals(t.total - 10000.0, t.sisa, 0.0)
        assertEquals(17.0, h.produk[0].stok!!, 0.0)
        assertEquals(3.0, h.produk[1].varian[1].stok, 0.0)   // 5 − 2
        assertEquals(8.0, h.produk[1].varian[0].stok, 0.0)
        // keranjang kosong / nota tidak ada
        assertNull(tambahItemKeTransaksi(listOf(txn), produk, 7, CartState()))
        assertNull(tambahItemKeTransaksi(listOf(txn), produk, 99, cart))
    }
}
