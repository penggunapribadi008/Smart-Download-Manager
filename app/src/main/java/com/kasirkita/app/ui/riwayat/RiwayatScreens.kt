package com.kasirkita.app.ui.riwayat

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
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
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.PathEffect
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.kasirkita.app.data.KasirRepository
import com.kasirkita.app.data.Pegawai
import com.kasirkita.app.data.Transaksi
import com.kasirkita.app.logic.BadgeKind
import com.kasirkita.app.logic.DayStat
import com.kasirkita.app.logic.RiwayatFilter
import com.kasirkita.app.logic.batalkanTransaksi
import com.kasirkita.app.logic.dayOf
import com.kasirkita.app.logic.dpFmtDisplay
import com.kasirkita.app.logic.dpFmtRaw
import com.kasirkita.app.logic.filterRiwayat
import com.kasirkita.app.logic.fmt
import com.kasirkita.app.logic.gantiCatatan
import com.kasirkita.app.logic.gantiCatatanInternal
import com.kasirkita.app.logic.gantiTanggalTransaksi
import com.kasirkita.app.logic.hitungDayStats
import com.kasirkita.app.logic.jsNumberToString
import com.kasirkita.app.logic.parseTanggal
import com.kasirkita.app.logic.persenBayar
import com.kasirkita.app.logic.ringkasItem
import com.kasirkita.app.logic.rwAvatar
import com.kasirkita.app.logic.rwBadge
import com.kasirkita.app.logic.sortKategori
import com.kasirkita.app.nav.AppNav
import com.kasirkita.app.ui.clickableNoRipple
import com.kasirkita.app.ui.components.BtnStyle
import com.kasirkita.app.ui.components.DatePickerDialog
import com.kasirkita.app.ui.components.FTextArea
import com.kasirkita.app.ui.components.KkButton
import com.kasirkita.app.ui.components.KkModal
import com.kasirkita.app.ui.components.SearchField
import com.kasirkita.app.ui.icons.KkIcons
import com.kasirkita.app.ui.icons.SvgIcon
import com.kasirkita.app.ui.theme.KasirTheme

// ============================================================
// RIWAYAT TRANSAKSI + DETAIL — port dari riwayat.js + CSS rw2-*, rwf-*
// Halaman: 'riwayat' (daftar; >=640dp = daftar kiri + detail kanan) dan 'txn-detail'.
// Tahap ini: daftar, filter, ringkasan, detail, catatan, ganti tanggal, batalkan.
// 3c-2 (edit item, bayar hutang, ganti pelanggan, tambah produk) ada di RiwayatEditDialogs.kt / RiwayatActions.kt.
// ============================================================

private val Mono = FontFamily.Monospace

private fun Pegawai.canSeeKasir() = isOwner

// ── Daftar ───────────────────────────────────────────────────

private sealed interface Row2 {
    data class Day(val stat: DayStat) : Row2
    data class Card(val t: Transaksi) : Row2
    data class More(val sisa: Int) : Row2
}

@Composable
fun RiwayatScreen(nav: AppNav, repo: KasirRepository) {
    val c = KasirTheme.colors
    val trx by repo.transaksi.collectAsState()
    val app by repo.appSett.collectAsState()
    val pegawai by repo.pegawai.collectAsState()
    val pAktif = remember(pegawai, app.loggedInPegawaiId) { repo.getPegawaiAktif() }
    val wide = LocalConfiguration.current.screenWidthDp >= 640
    nav.riwayatWide = wide
    val f = nav.riwayatFilter
    var showFilter by remember { mutableStateOf(false) }

    val fil = remember(trx, f, pAktif, pegawai, app) { filterRiwayat(trx, f, pAktif, pegawai, app) }
    val stats = remember(fil, app) { hitungDayStats(fil, app) }
    val limit = nav.riwayatLimit
    val rows = remember(fil, stats, limit) {
        val out = ArrayList<Row2>()
        var last: java.time.LocalDate? = null
        for (t in fil.take(limit)) {
            val d = dayOf(t)
            if (d != last) { last = d; out += Row2.Day(stats.getValue(d)) }
            out += Row2.Card(t)
        }
        if (fil.size > limit) out += Row2.More(fil.size - limit)
        out
    }
    val listState = rememberLazyListState()
    val activeKey = run {
        val idx = listState.firstVisibleItemIndex.coerceIn(0, maxOf(0, rows.lastIndex))
        when (val r = rows.getOrNull(idx)) {
            is Row2.Day -> r.stat.key
            is Row2.Card -> dayOf(r.t)
            else -> stats.keys.firstOrNull()
        } ?: stats.keys.firstOrNull()
    }

    // Layar lebar: pilih transaksi pertama otomatis bila belum ada / sudah tidak ada
    LaunchedEffect(wide, fil) {
        if (wide) {
            val sel = nav.txnDetailId
            if ((sel == null || trx.none { it.id == sel }) && fil.isNotEmpty()) nav.txnDetailId = fil.first().id
        }
    }

    val master: @Composable (Modifier) -> Unit = { m ->
        Column(m.background(c.bg)) {
            RwHeader(activeKey?.let { stats[it] }, f, repo, pegawai, { showFilter = true })
            if (fil.isEmpty()) {
                Column(Modifier.fillMaxWidth().padding(horizontal = 24.dp, vertical = 50.dp), horizontalAlignment = Alignment.CenterHorizontally) {
                    Box(Modifier.padding(bottom = 12.dp)) { SvgIcon(KkIcons.rwReceipt, 40.dp, c.text3, 2f) }
                    Text("Belum ada transaksi", color = c.text3, fontSize = 14.sp)
                }
            } else {
                LazyColumn(Modifier.fillMaxSize(), state = listState, contentPadding = androidx.compose.foundation.layout.PaddingValues(bottom = if (wide) 90.dp else 12.dp)) {
                    itemsIndexed(rows) { _, r ->
                        when (r) {
                            is Row2.Day -> DayHeader(r.stat)
                            is Row2.Card -> TxnCard(nav, r.t, pAktif, selected = wide && nav.txnDetailId == r.t.id)
                            is Row2.More -> Box(
                                Modifier.fillMaxWidth().padding(start = 12.dp, end = 12.dp, top = 8.dp, bottom = 16.dp).clip(RoundedCornerShape(10.dp))
                                    .border(1.5.dp, c.border2, RoundedCornerShape(10.dp)).clickableNoRipple { nav.riwayatLimit = limit + 50 }.padding(vertical = 11.dp),
                                contentAlignment = Alignment.Center,
                            ) { Text("Muat Lebih Banyak (${r.sisa} lagi)", color = c.text2, fontSize = 13.sp, fontWeight = FontWeight.SemiBold) }
                        }
                    }
                }
            }
        }
    }

    Box(Modifier.fillMaxSize()) {
        if (wide) {
            Row(Modifier.fillMaxSize()) {
                master(Modifier.weight(1f).fillMaxHeight().drawBehind { drawLine(c.border, Offset(size.width, 0f), Offset(size.width, size.height), strokeWidth = 1.dp.toPx()) })
                Box(Modifier.weight(1f).fillMaxHeight().verticalScroll(rememberScrollState())) {
                    val sel = nav.txnDetailId?.let { id -> trx.firstOrNull { it.id == id } }
                    if (sel == null) {
                        Box(Modifier.fillMaxWidth().heightIn240().padding(24.dp), contentAlignment = Alignment.Center) {
                            Text("Pilih transaksi untuk melihat detail", color = c.text3, fontSize = 13.sp, textAlign = TextAlign.Center)
                        }
                    } else TxnDetailContent(nav, repo, sel, pAktif)
                }
            }
        } else master(Modifier.fillMaxSize())
        if (showFilter) FilterModal(nav, repo, f, pegawai, pAktif) { showFilter = false }
        TxnModals(nav, repo)
    }
}

private fun Modifier.heightIn240(): Modifier = this.then(Modifier.height(240.dp))

@Composable
fun TxnDetailScreen(nav: AppNav, repo: KasirRepository) {
    val c = KasirTheme.colors
    val trx by repo.transaksi.collectAsState()
    val pegawai by repo.pegawai.collectAsState()
    val app by repo.appSett.collectAsState()
    val pAktif = remember(pegawai, app.loggedInPegawaiId) { repo.getPegawaiAktif() }
    val t = nav.txnDetailId?.let { id -> trx.firstOrNull { it.id == id } }
    Box(Modifier.fillMaxSize().background(c.bg)) {
        if (t != null) Column(Modifier.fillMaxSize().verticalScroll(rememberScrollState())) { TxnDetailContent(nav, repo, t, pAktif) }
        TxnModals(nav, repo)
    }
}

// ── Header: ringkasan + tombol Filter ────────────────────────

@Composable
private fun RwHeader(s: DayStat?, f: RiwayatFilter, repo: KasirRepository, pegawai: List<Pegawai>, onFilter: () -> Unit) {
    val c = KasirTheme.colors
    val pel by repo.pelanggan.collectAsState()
    val shape = RoundedCornerShape(20.dp)
    val brush = Brush.linearGradient(listOf(c.primaryDark, c.primary))
    Column(Modifier.fillMaxWidth().background(c.bg).padding(start = 12.dp, end = 12.dp, top = 12.dp, bottom = 8.dp)) {
        Box(Modifier.fillMaxWidth()) {
            Column(Modifier.fillMaxWidth().clip(shape).background(brush).drawBehind {
                drawCircle(Color.White.copy(alpha = 0.07f), radius = 61.dp.toPx(), center = Offset(size.width - 24.dp.toPx(), 24.dp.toPx()), style = Stroke(18.dp.toPx()))
            }.padding(horizontal = 16.dp, vertical = 14.dp)) {
                Text(
                    if (s != null) "Ringkasan · " + s.lbl else "Ringkasan", color = Color.White.copy(alpha = 0.85f), fontSize = 11.sp,
                    maxLines = 1, overflow = TextOverflow.Ellipsis, modifier = Modifier.padding(end = 92.dp).height(30.dp).offset(y = (-8).dp),
                    lineHeight = 30.sp,
                )
                Text(fmt(s?.omset ?: 0.0), color = Color.White, fontSize = 26.sp, fontWeight = FontWeight.ExtraBold, letterSpacing = (-0.26).sp, maxLines = 1, modifier = Modifier.offset(y = (-5).dp).padding(bottom = 5.dp))
                Row(Modifier.fillMaxWidth().drawBehind { drawLine(Color.White.copy(alpha = 0.18f), Offset(0f, 0f), Offset(size.width, 0f), strokeWidth = 1.dp.toPx()) }.padding(top = 9.dp), horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                    SumCell((s?.n ?: 0).toString(), "Transaksi", false, Modifier.weight(1f))
                    SumCell(fmt(s?.terbayar ?: 0.0), "Terbayar", false, Modifier.weight(1f))
                    SumCell(fmt(s?.hutang ?: 0.0), "Hutang", true, Modifier.weight(1f))
                }
            }
            // Tombol Filter melayang di kanan atas
            Row(
                Modifier.align(Alignment.TopEnd).padding(top = 6.dp, end = 10.dp).height(32.dp).clip(RoundedCornerShape(16.dp))
                    .background(Color.White.copy(alpha = 0.2f)).border(1.dp, Color.White.copy(alpha = 0.32f), RoundedCornerShape(16.dp))
                    .clickableNoRipple(onFilter).padding(start = 11.dp, end = 13.dp),
                verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(6.dp),
            ) {
                SvgIcon(KkIcons.rwFilter, 16.dp, Color.White, 2.2f)
                Text("Filter", color = Color.White, fontSize = 12.5.sp, fontWeight = FontWeight.Bold)
            }
            if (f.adaFilter) Box(Modifier.align(Alignment.TopEnd).padding(top = 3.dp, end = 7.dp).size(10.dp).background(c.primaryDark, CircleShape).padding(2.dp).background(Color(0xFFFDE047), CircleShape))
        }
        // Info filter: pill periode | pelanggan | kasir
        val pills = buildList {
            if (f.waktu == "semua" && (f.dari.isNotEmpty() || f.sampai.isNotEmpty())) {
                add((parseTanggal(f.dari)?.let { dpFmtDisplay(it) } ?: "?") + " – " + (parseTanggal(f.sampai)?.let { dpFmtDisplay(it) } ?: "?") to true)
            }
            if (f.pelId.isNotEmpty()) add((pel.firstOrNull { it.id.toString() == f.pelId }?.nama ?: "") to false)
            if (f.kasId.isNotEmpty()) add((pegawai.firstOrNull { it.id.toString() == f.kasId }?.nama ?: "") to false)
        }
        if (pills.isNotEmpty()) {
            Row(Modifier.fillMaxWidth().padding(top = 8.dp).horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                for ((txt, primary) in pills) {
                    Text(
                        txt, color = if (primary) c.primary else c.text2, fontSize = 11.sp, fontWeight = FontWeight.SemiBold, maxLines = 1,
                        modifier = Modifier.clip(RoundedCornerShape(20.dp)).background(c.surface2).border(1.dp, c.border, RoundedCornerShape(20.dp)).padding(horizontal = 10.dp, vertical = 2.dp),
                    )
                }
            }
        }
    }
}

@Composable
private fun SumCell(value: String, label: String, hutang: Boolean, modifier: Modifier) {
    Column(modifier) {
        Text(value, color = if (hutang) Color(0xFFFECACA) else Color.White, fontSize = 13.sp, fontWeight = FontWeight.Bold, maxLines = 1, overflow = TextOverflow.Ellipsis)
        Text(label, color = Color.White.copy(alpha = 0.8f), fontSize = 11.sp)
    }
}

// ── Pembatas hari & kartu transaksi ──────────────────────────

@Composable
private fun DayHeader(s: DayStat) {
    val shape = RoundedCornerShape(16.dp)
    Column(
        Modifier.fillMaxWidth().padding(start = 12.dp, end = 12.dp, top = 14.dp, bottom = 8.dp).clip(shape)
            .background(Brush.linearGradient(listOf(Color(0xFF115E59), Color(0xFF0F766E)))).padding(10.dp),
    ) {
        Row(Modifier.fillMaxWidth().padding(horizontal = 4.dp), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
            Column(Modifier.weight(1f)) {
                Text(s.label, color = Color.White, fontSize = 14.sp, fontWeight = FontWeight.ExtraBold, maxLines = 1, overflow = TextOverflow.Ellipsis)
                if (s.isShort) Text(s.dateStr, color = Color.White.copy(alpha = 0.75f), fontSize = 11.sp)
            }
            Column(horizontalAlignment = Alignment.End, modifier = Modifier.padding(start = 12.dp)) {
                Text("Omzet", color = Color.White.copy(alpha = 0.75f), fontSize = 10.5.sp, fontWeight = FontWeight.SemiBold)
                Text(fmt(s.omset), color = Color.White, fontSize = 15.sp, fontWeight = FontWeight.ExtraBold, fontFamily = Mono, maxLines = 1)
            }
        }
        Row(Modifier.fillMaxWidth().padding(top = 9.dp), horizontalArrangement = Arrangement.spacedBy(6.dp)) {
            DhBox(s.n.toString(), "Transaksi", false, Modifier.weight(1f))
            DhBox(fmt(s.terbayar), "Terbayar", false, Modifier.weight(1f))
            DhBox(fmt(s.hutang), "Hutang", s.hutang > 0, Modifier.weight(1f))
        }
    }
}

@Composable
private fun DhBox(value: String, label: String, hutang: Boolean, modifier: Modifier) {
    val shape = RoundedCornerShape(10.dp)
    Column(
        modifier.clip(shape).background(if (hutang) Color(0x42EF4444) else Color.White.copy(alpha = 0.14f))
            .border(1.dp, if (hutang) Color(0x66FECACA) else Color.White.copy(alpha = 0.2f), shape).padding(horizontal = 9.dp, vertical = 6.dp),
    ) {
        Text(value, color = if (hutang) Color(0xFFFECACA) else Color.White, fontSize = 12.5.sp, fontWeight = FontWeight.ExtraBold, maxLines = 1, overflow = TextOverflow.Ellipsis)
        Text(label, color = if (hutang) Color(0xD9FECACA) else Color.White.copy(alpha = 0.75f), fontSize = 10.5.sp, fontWeight = FontWeight.SemiBold)
    }
}

@Composable
private fun Avatar(nama: String, batal: Boolean, size: Dp = 42.dp) {
    val c = KasirTheme.colors
    val av = rwAvatar(nama, batal)
    Box(Modifier.size(size).clip(RoundedCornerShape(13.dp)).background(av.bg?.let { Color(it) } ?: c.surface2), contentAlignment = Alignment.Center) {
        Text(av.ini, color = Color(0xFF5B4A3B), fontSize = 13.sp, fontWeight = FontWeight.Bold)
    }
}

@Composable
private fun Badge(t: Transaksi) {
    val c = KasirTheme.colors
    val compact = LocalConfiguration.current.screenWidthDp <= 540
    val b = rwBadge(t)
    val (bg, fg) = when (b.kind) { BadgeKind.GREEN -> c.greenDim to c.green; BadgeKind.RED -> c.redDim to c.red; BadgeKind.YELLOW -> c.yellowDim to c.yellow }
    Text(
        b.text, color = fg, fontSize = if (compact) 10.sp else 11.sp, fontWeight = FontWeight.Bold, maxLines = 1,
        modifier = Modifier.clip(RoundedCornerShape(100.dp)).background(bg).padding(horizontal = if (compact) 6.dp else 10.dp, vertical = if (compact) 2.dp else 4.dp),
    )
}

@Composable
private fun DotsIcon(color: Color) {
    Canvas(Modifier.size(18.dp)) {
        val k = size.width / 24f
        for (x in listOf(5f, 12f, 19f)) drawCircle(color, radius = 1.7f * k, center = Offset(x * k, 12f * k))
    }
}

@Composable
private fun TxnCard(nav: AppNav, t: Transaksi, pAktif: Pegawai, selected: Boolean) {
    val c = KasirTheme.colors
    val shape = RoundedCornerShape(16.dp)
    Column(
        Modifier.fillMaxWidth().padding(start = 12.dp, end = 12.dp, bottom = 8.dp).then(if (t.dibatalkan) Modifier.alpha(0.62f) else Modifier)
            .clip(shape).background(if (selected) c.primaryDim else c.surface).border(1.dp, if (selected) c.primary else c.border, shape)
            .clickableNoRipple { nav.openTxnDetail(t.id) }.padding(horizontal = 12.dp, vertical = 11.dp),
    ) {
        Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(11.dp)) {
            Avatar(t.pelNama, t.dibatalkan)
            Column(Modifier.weight(1f)) {
                Text(t.pelNama, color = c.text, fontSize = 14.sp, fontWeight = FontWeight.ExtraBold, maxLines = 1, overflow = TextOverflow.Ellipsis)
                Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(4.dp)) {
                    Text(t.tgl + " · " + t.jam, color = c.text3, fontSize = 11.5.sp, maxLines = 1)
                    if (pAktif.isOwner) Text("· " + t.kasirNama.ifEmpty { "Owner" }, color = c.text3, fontSize = 11.5.sp, maxLines = 1)
                    if (t.dicetak) SvgIcon(KkIcons.rwPrinter, 13.dp, c.greenDark, 2f)
                }
            }
            Text(
                fmt(t.total), color = if (t.dibatalkan) c.text3 else c.text, fontSize = 14.sp, fontWeight = FontWeight.ExtraBold, fontFamily = Mono, maxLines = 1,
                textDecoration = if (t.dibatalkan) TextDecoration.LineThrough else null,
            )
        }
        if (t.catatan.isNotEmpty()) {
            Row(Modifier.padding(start = 53.dp, top = 7.dp), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(5.dp)) {
                SvgIcon(KkIcons.rwNote, 13.dp, c.text3, 2f)
                Text(t.catatan, color = c.text3, fontSize = 11.5.sp, fontStyle = FontStyle.Italic, maxLines = 1, overflow = TextOverflow.Ellipsis)
            }
        }
        Text(ringkasItem(t), color = c.text2, fontSize = 11.5.sp, maxLines = 1, overflow = TextOverflow.Ellipsis, modifier = Modifier.padding(start = 53.dp, top = if (t.catatan.isNotEmpty()) 3.dp else 7.dp))
        Row(Modifier.fillMaxWidth().padding(start = 53.dp, top = 8.dp).height(32.dp), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            Badge(t)
            if (t.sisa > 0) Text("sisa " + fmt(t.sisa), color = c.red, fontSize = 11.5.sp, fontWeight = FontWeight.Bold)
            Box(Modifier.weight(1f))
            Box(Modifier.size(32.dp).background(c.surface2, CircleShape).clickableNoRipple { nav.rwSettingsId = t.id }, contentAlignment = Alignment.Center) { DotsIcon(c.text2) }
        }
    }
}

// ── Detail transaksi ─────────────────────────────────────────

@Composable
fun TxnDetailContent(nav: AppNav, repo: KasirRepository, t: Transaksi, pAktif: Pegawai) {
    val c = KasirTheme.colors
    val shape = RoundedCornerShape(18.dp)
    val dashed = Modifier.drawBehind {
        drawLine(c.border, Offset(0f, size.height), Offset(size.width, size.height), strokeWidth = 1.dp.toPx(), pathEffect = PathEffect.dashPathEffect(floatArrayOf(4.dp.toPx(), 3.dp.toPx())))
    }
    Column(Modifier.fillMaxWidth().padding(start = 12.dp, end = 12.dp, top = 12.dp, bottom = 90.dp)) {
        // Kartu identitas
        Column(Modifier.fillMaxWidth().padding(bottom = 10.dp).clip(shape).background(c.surface).border(1.dp, c.border, shape).padding(14.dp)) {
            Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(12.dp)) {
                Avatar(t.pelNama, t.dibatalkan, 46.dp)
                Column(Modifier.weight(1f)) {
                    Text(t.pelNama, color = c.text, fontSize = 16.sp, fontWeight = FontWeight.ExtraBold, maxLines = 1, overflow = TextOverflow.Ellipsis)
                    Text(t.tgl + " · " + t.jam, color = c.text3, fontSize = 11.5.sp)
                }
                Badge(t)
            }
            val hasMeta = pAktif.isOwner || t.catatan.isNotEmpty() || t.catatanInternal.isNotEmpty()
            if (hasMeta) {
                Column(
                    Modifier.fillMaxWidth().padding(top = 12.dp).drawBehind { drawLine(c.border, Offset(0f, 0f), Offset(size.width, 0f), strokeWidth = 1.dp.toPx()) }.padding(top = 10.dp),
                    verticalArrangement = Arrangement.spacedBy(6.dp),
                ) {
                    if (pAktif.isOwner) MetaRow(KkIcons.rwUser, "Kasir: " + t.kasirNama.ifEmpty { "Owner" }, false)
                    if (t.catatan.isNotEmpty()) MetaRow(KkIcons.rwNote, t.catatan, true)
                    if (t.catatanInternal.isNotEmpty()) MetaRow(KkIcons.rwLock, t.catatanInternal, true)
                }
            }
        }
        // Kartu nota
        Column(Modifier.fillMaxWidth().padding(bottom = 10.dp).clip(shape).background(c.surface).border(1.dp, c.border, shape).padding(14.dp)) {
            Text("NOTA · ${t.items.size} MACAM BARANG", color = c.text3, fontSize = 11.sp, fontWeight = FontWeight.Bold, letterSpacing = 0.55.sp, modifier = Modifier.padding(bottom = 4.dp))
            t.items.forEachIndexed { i, k ->
                val ed = !t.dibatalkan
                Row(
                    Modifier.fillMaxWidth().then(dashed).then(if (ed) Modifier.clickableNoRipple { nav.rwEditItem = t.id to i } else Modifier).padding(vertical = 9.dp),
                    verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    Column(Modifier.weight(1f)) {
                        Text(k.nama, color = c.text, fontSize = 13.sp, fontWeight = FontWeight.Bold)
                        if (k.catatan.isNotEmpty()) Text(k.catatan, color = c.text3, fontSize = 11.sp, fontStyle = FontStyle.Italic)
                        Text(jsNumberToString(k.qty) + " × " + fmt(k.harga), color = c.text3, fontSize = 11.sp, fontFamily = Mono)
                    }
                    Text(fmt(k.harga * k.qty), color = c.text, fontSize = 13.sp, fontWeight = FontWeight.Bold, fontFamily = Mono, maxLines = 1)
                    if (ed) SvgIcon(KkIcons.rwChev, 16.dp, c.text3, 2f)
                }
            }
            Column(Modifier.padding(top = 8.dp)) {
                SumRow("Total", fmt(t.total), big = true)
                if (t.bayar > 0) SumRow("Dibayar (${t.metode.ifEmpty { "Tunai" }})", fmt(t.bayar))
                if (t.sisa > 0) SumRow("Sisa tagihan", fmt(t.sisa), hutang = true)
                if (t.sisa > 0 && t.bayar > 0) {
                    Box(Modifier.fillMaxWidth().padding(top = 8.dp).height(6.dp).clip(RoundedCornerShape(4.dp)).background(c.border)) {
                        Box(Modifier.fillMaxWidth(persenBayar(t) / 100f).fillMaxHeight().background(c.primary))
                    }
                    Text("Sudah dibayar ${fmt(t.bayar)} dari ${fmt(t.total)}", color = c.text3, fontSize = 11.sp, modifier = Modifier.padding(top = 4.dp))
                }
            }
        }
        // Aksi
        Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
            if (t.sisa > 0) PayButton(t) { nav.rwBayarId = t.id }
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                ActButton("Struk", KkIcons.rwReceipt, Color(0x212563EB), Color(0xFF2563EB), Modifier.weight(1f)) {
                    val h = nav.openStrukPreviewHook
                    if (h != null) h(t) else nav.ui.showToast("Pratinjau struk dibuat di fase Checkout/Struk")
                }
                ActButton("Tambah produk", KkIcons.rwPlus, Color(0x29F59E0B), Color(0xFFD97706), Modifier.weight(1f)) { tambahItemRiwayat(nav, repo, t) }
                ActButton("Pengaturan", KkIcons.rwSliders, c.surface2, c.text2, Modifier.weight(1f), border = true) { nav.rwSettingsId = t.id }
            }
        }
    }
}

@Composable
private fun MetaRow(icon: List<String>, text: String, italic: Boolean) {
    val c = KasirTheme.colors
    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(7.dp)) {
        SvgIcon(icon, 14.dp, c.text2, 2f)
        Text(text, color = c.text2, fontSize = 12.sp, fontStyle = if (italic) FontStyle.Italic else FontStyle.Normal)
    }
}

@Composable
private fun SumRow(label: String, value: String, big: Boolean = false, hutang: Boolean = false) {
    val c = KasirTheme.colors
    Row(Modifier.fillMaxWidth().padding(top = if (big) 4.dp else 0.dp).padding(vertical = 3.dp), horizontalArrangement = Arrangement.SpaceBetween) {
        Text(label, color = if (big) c.text else if (hutang) c.red else c.text2, fontSize = if (big) 16.sp else 13.sp, fontWeight = if (big) FontWeight.ExtraBold else if (hutang) FontWeight.Bold else FontWeight.Normal)
        Text(value, color = if (big) c.primary else if (hutang) c.red else c.text2, fontSize = if (big) 16.sp else 13.sp, fontWeight = if (big) FontWeight.ExtraBold else if (hutang) FontWeight.Bold else FontWeight.Normal, fontFamily = if (big) Mono else FontFamily.Default)
    }
}

@Composable
private fun PayButton(t: Transaksi, onClick: () -> Unit) {
    val c = KasirTheme.colors
    val shape = RoundedCornerShape(18.dp)
    Row(
        Modifier.fillMaxWidth().clip(shape).background(Brush.linearGradient(listOf(c.primaryDark, c.primary, c.primaryLight)))
            .drawBehind { drawCircle(Color.White.copy(alpha = 0.08f), radius = 43.dp.toPx(), center = Offset(size.width - 20.dp.toPx(), 16.dp.toPx()), style = Stroke(14.dp.toPx())) }
            .clickableNoRipple(onClick).padding(horizontal = 14.dp, vertical = 12.dp),
        verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        Box(Modifier.size(42.dp).clip(RoundedCornerShape(14.dp)).background(Color.White.copy(alpha = 0.2f)), contentAlignment = Alignment.Center) { SvgIcon(KkIcons.rwWallet, 22.dp, Color.White, 2f) }
        Column(Modifier.weight(1f)) {
            Text("Bayar hutang", color = Color.White, fontSize = 15.sp, fontWeight = FontWeight.ExtraBold)
            Text("Sisa tagihan " + fmt(t.sisa), color = Color.White.copy(alpha = 0.9f), fontSize = 12.sp, fontFamily = Mono)
        }
        Box(Modifier.size(30.dp).background(Color.White.copy(alpha = 0.22f), CircleShape), contentAlignment = Alignment.Center) { SvgIcon(KkIcons.rwChev, 16.dp, Color.White, 2f) }
    }
}

@Composable
private fun ActButton(label: String, icon: List<String>, iconBg: Color, iconFg: Color, modifier: Modifier, border: Boolean = false, onClick: () -> Unit) {
    val c = KasirTheme.colors
    val shape = RoundedCornerShape(18.dp)
    Column(
        modifier.clip(shape).background(c.surface).border(1.dp, c.border, shape).clickableNoRipple(onClick).padding(start = 4.dp, end = 4.dp, top = 12.dp, bottom = 11.dp),
        horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        Box(Modifier.size(42.dp).clip(RoundedCornerShape(14.dp)).background(iconBg).then(if (border) Modifier.border(1.dp, c.border, RoundedCornerShape(14.dp)) else Modifier), contentAlignment = Alignment.Center) {
            SvgIcon(icon, 20.dp, iconFg, 2f)
        }
        Text(label, color = c.text, fontSize = 12.sp, fontWeight = FontWeight.Bold, textAlign = TextAlign.Center, lineHeight = 15.sp)
    }
}

// ── Modal filter ─────────────────────────────────────────────

@Composable
private fun FilterModal(nav: AppNav, repo: KasirRepository, current: RiwayatFilter, pegawai: List<Pegawai>, pAktif: Pegawai, onClose: () -> Unit) {
    val c = KasirTheme.colors
    val pels by repo.pelanggan.collectAsState()
    var p by remember { mutableStateOf(current) }
    var picker by remember { mutableStateOf<String?>(null) }   // "pel" | "kas"
    var datePick by remember { mutableStateOf<String?>(null) }  // "dari" | "sampai"
    val showKasir = pAktif.isOwner && pegawai.isNotEmpty()
    val pelNama = pels.firstOrNull { it.id.toString() == p.pelId }?.nama.orEmpty()
    val kasNama = pegawai.firstOrNull { it.id.toString() == p.kasId }?.nama.orEmpty()
    val adaTanggal = p.dari.isNotEmpty() || p.sampai.isNotEmpty()

    KkModal(nav.ui, onDismiss = onClose, center = true, maxWidth = 400.dp, radius = 26.dp, contentPadding = 0.dp) {
        Row(Modifier.fillMaxWidth().padding(start = 18.dp, end = 18.dp, top = 18.dp, bottom = 14.dp), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(12.dp)) {
            Box(Modifier.size(42.dp).clip(RoundedCornerShape(14.dp)).background(Brush.linearGradient(listOf(c.primaryDark, c.primaryLight))), contentAlignment = Alignment.Center) {
                SvgIcon(KkIcons.rwFilter, 20.dp, Color.White, 2f)
            }
            Column(Modifier.weight(1f)) {
                Text("Filter Transaksi", color = c.text, fontSize = 17.sp, fontWeight = FontWeight.ExtraBold)
                Text("Atur periode, pelanggan, dan kasir", color = c.text3, fontSize = 12.sp)
            }
            Box(Modifier.size(34.dp).background(c.surface2, CircleShape).clickableNoRipple(onClose), contentAlignment = Alignment.Center) { Text("×", color = c.text2, fontSize = 20.sp) }
        }
        Column(Modifier.fillMaxWidth().padding(start = 18.dp, end = 18.dp, top = 2.dp, bottom = 8.dp)) {
            // Periode
            FSec("Periode", showClear = p.waktu != "semua" || adaTanggal, onClear = { p = p.copy(waktu = "semua", dari = "", sampai = "") }) {
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    for ((id, lbl) in listOf("hari" to "Hari Ini", "minggu" to "Minggu Ini", "bulan" to "Bulan Ini")) {
                        val on = p.waktu == id
                        Box(
                            Modifier.weight(1f).then(if (on) Modifier.shadow(6.dp, RoundedCornerShape(14.dp), ambientColor = Color(0x420F766E), spotColor = Color(0x420F766E)) else Modifier)
                                .clip(RoundedCornerShape(14.dp)).background(if (on) c.primary else c.surface)
                                .border(1.5.dp, if (on) c.primary else c.border, RoundedCornerShape(14.dp))
                                .clickableNoRipple { p = p.copy(waktu = id, dari = "", sampai = "") }.padding(vertical = 11.dp, horizontal = 4.dp),
                            contentAlignment = Alignment.Center,
                        ) { Text(lbl, color = if (on) Color.White else c.text, fontSize = 13.sp, fontWeight = FontWeight.Bold, maxLines = 1) }
                    }
                }
                Row(Modifier.fillMaxWidth().padding(top = 14.dp, bottom = 10.dp), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                    Box(Modifier.weight(1f).height(1.dp).background(c.border))
                    Text("atau pilih tanggal", color = c.text3, fontSize = 11.sp, fontWeight = FontWeight.SemiBold)
                    Box(Modifier.weight(1f).height(1.dp).background(c.border))
                }
                Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.Bottom, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                    DateField("Dari", p.dari, Modifier.weight(1f)) { datePick = "dari" }
                    Box(Modifier.height(42.dp), contentAlignment = Alignment.Center) { SvgIcon(KkIcons.rwChev, 16.dp, c.text3, 2f) }
                    DateField("Sampai", p.sampai, Modifier.weight(1f)) { datePick = "sampai" }
                }
            }
            // Pelanggan
            FSec("Pelanggan", showClear = pelNama.isNotEmpty(), onClear = { p = p.copy(pelId = "") }) {
                PickRow(pelNama.ifEmpty { "Semua pelanggan" }, pelNama.isNotEmpty()) { picker = "pel" }
            }
            // Kasir (khusus owner)
            if (showKasir) FSec("Kasir", showClear = kasNama.isNotEmpty(), onClear = { p = p.copy(kasId = "") }) {
                PickRow(kasNama.ifEmpty { "Semua kasir" }, kasNama.isNotEmpty()) { picker = "kas" }
            }
        }
        Row(
            Modifier.fillMaxWidth().background(c.surface).drawBehind { drawLine(c.border, Offset(0f, 0f), Offset(size.width, 0f), strokeWidth = 1.dp.toPx()) }
                .padding(start = 18.dp, end = 18.dp, top = 12.dp, bottom = 16.dp),
            horizontalArrangement = Arrangement.spacedBy(10.dp),
        ) {
            Box(
                Modifier.weight(1f).clip(RoundedCornerShape(16.dp)).border(1.5.dp, c.border, RoundedCornerShape(16.dp)).background(c.surface)
                    .clickableNoRipple { p = RiwayatFilter() }.padding(13.dp),
                contentAlignment = Alignment.Center,
            ) { Text("Reset", color = c.text, fontSize = 14.sp, fontWeight = FontWeight.ExtraBold) }
            Box(
                Modifier.weight(2f).clip(RoundedCornerShape(16.dp)).background(c.gradientPrimary)
                    .clickableNoRipple { nav.riwayatFilter = p; nav.riwayatLimit = 50; onClose() }.padding(13.dp),
                contentAlignment = Alignment.Center,
            ) { Text("Terapkan", color = Color.White, fontSize = 14.sp, fontWeight = FontWeight.ExtraBold) }
        }
    }

    when (picker) {
        "pel" -> ListPicker(nav, "Pilih Pelanggan", true, pels.sortedWith { a, b -> com.kasirkita.app.logic.idCollator.compare(a.nama, b.nama) }.map { it.id.toString() to it.nama }, p.pelId, { picker = null }) { p = p.copy(pelId = it); picker = null }
        "kas" -> {
            val opts = pegawai.filter { it.isOwner } + pegawai.filter { !it.isOwner }.sortedWith { a, b -> com.kasirkita.app.logic.idCollator.compare(a.nama, b.nama) }
            ListPicker(nav, "Pilih Akun Kasir", false, opts.map { it.id.toString() to it.nama }, p.kasId, { picker = null }) { p = p.copy(kasId = it); picker = null }
        }
    }
    datePick?.let { which ->
        val cur = if (which == "dari") p.dari else p.sampai
        DatePickerDialog(nav.ui, cur.ifEmpty { null }, onDismiss = { datePick = null }) { d ->
            // Memilih tanggal mematikan chip periode (_rwOnDateInput)
            p = if (which == "dari") p.copy(dari = dpFmtRaw(d), waktu = "semua") else p.copy(sampai = dpFmtRaw(d), waktu = "semua")
            datePick = null
        }
    }
}

@Composable
private fun FSec(label: String, showClear: Boolean, onClear: () -> Unit, content: @Composable () -> Unit) {
    val c = KasirTheme.colors
    Column(Modifier.fillMaxWidth().padding(bottom = 18.dp)) {
        Row(Modifier.fillMaxWidth().heightIn22().padding(bottom = 8.dp), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
            Text(label, color = c.text2, fontSize = 12.sp, fontWeight = FontWeight.ExtraBold, letterSpacing = 0.24.sp)
            if (showClear) Text("Hapus", color = c.redDark, fontSize = 11.sp, fontWeight = FontWeight.Bold, modifier = Modifier.clip(RoundedCornerShape(12.dp)).background(c.redDim).clickableNoRipple(onClear).padding(horizontal = 10.dp, vertical = 3.dp))
        }
        content()
    }
}

private fun Modifier.heightIn22(): Modifier = this.then(Modifier.height(30.dp))

@Composable
private fun DateField(label: String, raw: String, modifier: Modifier, onClick: () -> Unit) {
    val c = KasirTheme.colors
    val shape = RoundedCornerShape(14.dp)
    Column(modifier) {
        Text(label, color = c.text3, fontSize = 11.sp, fontWeight = FontWeight.Bold, modifier = Modifier.padding(start = 2.dp, bottom = 4.dp))
        val txt = parseTanggal(raw)?.let { dpFmtDisplay(it) } ?: ""
        Box(Modifier.fillMaxWidth().clip(shape).background(c.surface2).border(1.5.dp, c.border2, shape).clickableNoRipple(onClick).padding(horizontal = 12.dp, vertical = 11.dp)) {
            if (txt.isEmpty()) Text("Pilih tanggal", color = c.text3, fontSize = 13.sp, fontWeight = FontWeight.SemiBold) else Text(txt, color = c.text, fontSize = 13.sp, fontWeight = FontWeight.SemiBold)
        }
    }
}

@Composable
private fun PickRow(text: String, has: Boolean, onClick: () -> Unit) {
    val c = KasirTheme.colors
    val shape = RoundedCornerShape(16.dp)
    Row(
        Modifier.fillMaxWidth().clip(shape).background(if (has) c.primaryDim else c.surface).border(1.5.dp, if (has) c.primary else c.border, shape)
            .clickableNoRipple(onClick).padding(horizontal = 12.dp, vertical = 10.dp),
        verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        Box(Modifier.size(34.dp).clip(RoundedCornerShape(11.dp)).background(if (has) c.primary else c.surface2), contentAlignment = Alignment.Center) {
            SvgIcon(KkIcons.rwUser, 18.dp, if (has) Color.White else c.text3, 2f)
        }
        Text(text, color = if (has) c.text else c.text3, fontSize = 14.sp, fontWeight = if (has) FontWeight.Bold else FontWeight.SemiBold, maxLines = 1, overflow = TextOverflow.Ellipsis, modifier = Modifier.weight(1f))
        SvgIcon(KkIcons.rwChev, 16.dp, c.text3, 2f)
    }
}

/** Daftar pilihan dengan kolom cari (modal-filter-list). */
@Composable
private fun ListPicker(nav: AppNav, title: String, searchable: Boolean, options: List<Pair<String, String>>, selected: String, onClose: () -> Unit, onPick: (String) -> Unit) {
    val c = KasirTheme.colors
    var q by remember { mutableStateOf("") }
    val shown = options.filter { q.isEmpty() || it.second.lowercase().contains(q.lowercase()) }
    KkModal(nav.ui, onDismiss = onClose, center = true, maxWidth = 400.dp) {
        Text(title, color = c.text, fontSize = 19.sp, fontWeight = FontWeight.ExtraBold, modifier = Modifier.padding(bottom = 10.dp))
        if (searchable) Box(Modifier.padding(bottom = 10.dp)) { SearchField(q, { q = it }, "Cari...") }
        shown.forEachIndexed { i, (id, nama) ->
            com.kasirkita.app.ui.components.CsOpt(nama, id == selected, i == shown.lastIndex) { onPick(id) }
        }
    }
}

// ── Menu pengaturan transaksi & dialognya ────────────────────

@Composable
private fun TxnModals(nav: AppNav, repo: KasirRepository) {
    val c = KasirTheme.colors
    val trx by repo.transaksi.collectAsState()
    val app by repo.appSett.collectAsState()
    // Dialog edit Riwayat (3c-2) berdiri sendiri dari modal Pengaturan
    nav.rwEditItem?.let { (tid, idx) -> EditItemRiwayatDialog(nav, repo, tid, idx) { nav.rwEditItem = null } }
    nav.rwBayarId?.let { bid -> BayarHutangRiwayatDialog(nav, repo, bid) { nav.rwBayarId = null } }
    val id = nav.rwSettingsId ?: return
    val t = trx.firstOrNull { it.id == id }
    if (t == null) { nav.rwSettingsId = null; return }
    var sub by remember(id) { mutableStateOf<String?>(null) }
    val close = { nav.rwSettingsId = null }

    KkModal(nav.ui, onDismiss = close, center = true, maxWidth = 440.dp) {
        Text("Pengaturan · " + t.pelNama, color = c.text, fontSize = 19.sp, fontWeight = FontWeight.ExtraBold, modifier = Modifier.padding(bottom = 6.dp))
        SettRow("📝 Catatan", t.catatan.ifEmpty { "Belum ada catatan" }, false, false) { sub = "cat" }
        SettRow("🔒 Catatan Internal", t.catatanInternal.ifEmpty { "Belum ada catatan internal" }, true, false) { sub = "int" }
        SettRow("📅 Ganti Tanggal", t.tgl + " " + t.jam, false, false) { sub = "tgl" }
        SettRow("👤 Ganti Pelanggan", t.pelNama.ifEmpty { "Umum" }, false, false) { sub = "pel" }
        SettRow("✕ Batalkan Transaksi", null, false, true) {
            nav.ui.showConfirm("Batalkan Transaksi", "Batalkan transaksi ini?", {
                val h = batalkanTransaksi(repo.transaksi.value, repo.produk.value, t.id)
                if (h != null) {
                    repo.transaksi.value = h.transaksi
                    repo.produk.value = h.produk
                    repo.saveDirty("transaksi", "produk")
                }
                close()
                nav.ui.showToast("Transaksi dibatalkan.")
            }, yesText = "Batalkan")
        }
        Box(Modifier.fillMaxWidth().padding(top = 12.dp)) { KkButton("Tutup", close, Modifier.fillMaxWidth()) }
    }

    when (sub) {
        "pel" -> GantiPelangganDialog(nav, repo, t.id, onBatal = { sub = null }, onSelesai = { sub = null; close() })
        "cat" -> NoteDialog(nav, "📝 Catatan Transaksi", null, t.catatan, "Tulis catatan...", { sub = null }) { teks ->
            repo.transaksi.value = gantiCatatan(repo.transaksi.value, t.id, teks); repo.saveDirty("transaksi")
            sub = null; close(); nav.ui.showToast("Catatan disimpan!")
        }
        "int" -> NoteDialog(nav, "🔒 Catatan Internal", "Hanya terlihat oleh Anda, tidak tampil di struk.", t.catatanInternal, "Tulis catatan internal...", { sub = null }) { teks ->
            repo.transaksi.value = gantiCatatanInternal(repo.transaksi.value, t.id, teks); repo.saveDirty("transaksi")
            sub = null; close(); nav.ui.showToast("Catatan internal disimpan!")
        }
        "tgl" -> DatePickerDialog(nav.ui, com.kasirkita.app.logic.dpFmtRaw(java.time.Instant.ofEpochMilli(t.waktu).atZone(java.time.ZoneId.systemDefault()).toLocalDate()), onDismiss = { sub = null }) { d ->
            repo.transaksi.value = gantiTanggalTransaksi(repo.transaksi.value, t.id, d, app)
            repo.saveDirty("transaksi")
            val tglBaru = com.kasirkita.app.logic.fmtTanggal(d, app.formatTanggal)
            sub = null; close(); nav.ui.showToast("Tanggal diubah! Transaksi berpindah ke $tglBaru")
        }
    }
}

@Composable
private fun SettRow(title: String, sub: String?, italic: Boolean, red: Boolean, onClick: () -> Unit) {
    val c = KasirTheme.colors
    Row(
        Modifier.fillMaxWidth().drawBehind { drawLine(c.border, Offset(0f, size.height), Offset(size.width, size.height), strokeWidth = 1.dp.toPx()) }
            .clickableNoRipple(onClick).padding(vertical = 14.dp, horizontal = 4.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Column(Modifier.weight(1f)) {
            Text(title, color = if (red) c.red else c.text, fontSize = 13.sp, fontWeight = FontWeight.SemiBold)
            if (sub != null) Text(sub, color = c.text2, fontSize = 11.sp, fontStyle = if (italic) FontStyle.Italic else FontStyle.Normal, maxLines = 1, overflow = TextOverflow.Ellipsis, modifier = Modifier.padding(top = 3.dp))
        }
        if (!red) Text("→", color = c.text3)
    }
}

@Composable
private fun NoteDialog(nav: AppNav, title: String, hint: String?, initial: String, placeholder: String, onDismiss: () -> Unit, onSave: (String) -> Unit) {
    val c = KasirTheme.colors
    var text by remember { mutableStateOf(initial) }
    KkModal(nav.ui, onDismiss = onDismiss, center = true, maxWidth = 400.dp) {
        Text(title, color = c.text, fontSize = 19.sp, fontWeight = FontWeight.ExtraBold, modifier = Modifier.padding(bottom = if (hint != null) 4.dp else 12.dp))
        if (hint != null) Text(hint, color = c.text3, fontSize = 12.sp, modifier = Modifier.padding(bottom = 12.dp))
        FTextArea(text, { text = it }, placeholder = placeholder)
        Row(Modifier.fillMaxWidth().padding(top = 12.dp), horizontalArrangement = Arrangement.spacedBy(10.dp)) {
            KkButton("Batal", onDismiss, Modifier.weight(1f))
            KkButton("✓ Simpan", { onSave(text) }, Modifier.weight(2f), style = BtnStyle.Primary)
        }
    }
}
