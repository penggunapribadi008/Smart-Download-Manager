//! Ikon aplikasi (.exe) dibaca langsung dari server lewat HTTP Range: hanya header PE,
//! pohon resource, dan satu ikon yang diambil, bukan seluruh berkas (yang bisa ratusan MB).

use std::time::Duration;

#[derive(Clone)]
pub struct Rgba {
    pub w: u32,
    pub h: u32,
    pub px: Vec<u8>,
}

struct Src<'a> {
    client: Option<&'a reqwest::Client>,
    url: &'a str,
    referer: Option<&'a str>,
    cookies: Option<&'a str>,
    /// bila diisi, baca dari berkas lokal (unduhan yang sudah selesai), bukan dari jaringan
    file: Option<&'a std::path::Path>,
}

impl Src<'_> {
    /// Ambil `len` byte mulai `off`. Server harus menjawab 206 (mendukung Range).
    async fn range(&self, off: u64, len: u64) -> Option<Vec<u8>> {
        if len == 0 || len > 4 * 1024 * 1024 {
            return None;
        }
        if let Some(p) = self.file {
            use tokio::io::{AsyncReadExt, AsyncSeekExt};
            let mut f = tokio::fs::File::open(p).await.ok()?;
            f.seek(std::io::SeekFrom::Start(off)).await.ok()?;
            let mut b = Vec::new();
            f.take(len).read_to_end(&mut b).await.ok()?;
            return if b.is_empty() { None } else { Some(b) };
        }
        let mut req = self
            .client?
            .get(self.url)
            .header("Range", format!("bytes={}-{}", off, off + len - 1))
            .header("Accept-Encoding", "identity");
        if let Some(r) = self.referer {
            req = req.header("Referer", r);
        }
        if let Some(c) = self.cookies {
            req = req.header("Cookie", c);
        }
        let resp = tokio::time::timeout(Duration::from_secs(12), req.send()).await.ok()?.ok()?;
        if resp.status().as_u16() != 206 {
            return None;
        }
        let bytes = tokio::time::timeout(Duration::from_secs(15), resp.bytes()).await.ok()?.ok()?;
        Some(bytes.to_vec())
    }
}

fn u16le(b: &[u8], o: usize) -> Option<usize> {
    Some(u16::from_le_bytes([*b.get(o)?, *b.get(o + 1)?]) as usize)
}

fn u32le(b: &[u8], o: usize) -> Option<u32> {
    Some(u32::from_le_bytes([*b.get(o)?, *b.get(o + 1)?, *b.get(o + 2)?, *b.get(o + 3)?]))
}

const HI: u32 = 0x8000_0000;

fn dir_entries(t: &[u8], dir: usize) -> Option<Vec<(u32, u32)>> {
    let n = u16le(t, dir + 12)? + u16le(t, dir + 14)?;
    let mut v = Vec::new();
    for i in 0..n.min(512) {
        let e = dir + 16 + i * 8;
        v.push((u32le(t, e)?, u32le(t, e + 4)?));
    }
    Some(v)
}

/// Subdirektori resource bertipe `ty` (mis. 3 = RT_ICON, 14 = RT_GROUP_ICON) di tingkat pertama.
fn type_dir(t: &[u8], ty: u32) -> Option<usize> {
    let es = dir_entries(t, 0)?;
    let e = es.iter().find(|(n, _)| n & HI == 0 && *n == ty)?;
    if e.1 & HI != 0 {
        Some((e.1 & !HI) as usize)
    } else {
        None
    }
}

/// Turun dari `dir` sampai ke daun (pada tingkat pertama pilih entri ber-id `id`, selanjutnya entri pertama).
/// Hasil: (RVA data, ukuran data).
fn leaf(t: &[u8], mut dir: usize, id: Option<u32>) -> Option<(u32, u32)> {
    let mut first = true;
    for _ in 0..4 {
        let es = dir_entries(t, dir)?;
        let pick = if first {
            match id {
                Some(w) => es.iter().find(|(n, _)| n & HI == 0 && *n == w)?,
                None => es.first()?,
            }
        } else {
            es.first()?
        };
        first = false;
        let off = pick.1;
        if off & HI != 0 {
            dir = (off & !HI) as usize;
        } else {
            let d = off as usize;
            return Some((u32le(t, d)?, u32le(t, d + 4)?));
        }
    }
    None
}

/// Perkecil/perbesar ikon ke sisi terpanjang `target` dengan Lanczos3. Alpha di-premultiply dulu
/// supaya tepi transparan tidak berpinggiran gelap/kotor, lalu dikembalikan ke alpha lurus.
pub fn resize_rgba(src: &Rgba, target: u32) -> Rgba {
    let m = src.w.max(src.h);
    if m == 0 || m == target || target == 0 {
        return src.clone();
    }
    let nw = ((src.w as u64 * target as u64 + m as u64 / 2) / m as u64).max(1) as u32;
    let nh = ((src.h as u64 * target as u64 + m as u64 / 2) / m as u64).max(1) as u32;
    let mut pm = src.px.clone();
    for p in pm.chunks_exact_mut(4) {
        let a = p[3] as u32;
        for c in 0..3 {
            p[c] = ((p[c] as u32 * a + 127) / 255) as u8;
        }
    }
    let Some(img) = image::RgbaImage::from_raw(src.w, src.h, pm) else { return src.clone() };
    let out = image::imageops::resize(&img, nw, nh, image::imageops::FilterType::Lanczos3);
    let mut px = out.into_raw();
    for p in px.chunks_exact_mut(4) {
        let a = p[3] as u32;
        if a == 0 {
            p[0] = 0;
            p[1] = 0;
            p[2] = 0;
        } else {
            for c in 0..3 {
                p[c] = (((p[c] as u32).min(a) * 255 + a / 2) / a).min(255) as u8;
            }
        }
    }
    Rgba { w: nw, h: nh, px }
}

fn decode_icon(d: &[u8]) -> Option<Rgba> {
    if d.starts_with(&[0x89, b'P', b'N', b'G']) {
        let img = image::load_from_memory(d).ok()?.to_rgba8();
        let (w, h) = img.dimensions();
        return Some(Rgba { w, h, px: img.into_raw() });
    }
    // DIB (BITMAPINFOHEADER): tinggi disimpan dua kali lipat (XOR bitmap + AND mask)
    let hs = u32le(d, 0)? as usize;
    if hs < 40 {
        return None;
    }
    let w = u32le(d, 4)?;
    let h = u32le(d, 8)? / 2;
    let bits = u16le(d, 14)?;
    if w == 0 || h == 0 || w > 512 || h > 512 || !matches!(bits, 4 | 8 | 24 | 32) {
        return None;
    }
    let (wu, hu) = (w as usize, h as usize);
    let clr_used = u32le(d, 32)? as usize;
    let pal_n = if bits <= 8 {
        if clr_used == 0 { 1usize << bits } else { clr_used.min(1usize << bits) }
    } else {
        0
    };
    let pal_off = hs;
    let xor_off = hs + pal_n * 4;
    let stride = (wu * bits + 31) / 32 * 4;
    let xor_len = stride * hu;
    if d.len() < xor_off + xor_len {
        return None;
    }
    let mask_off = xor_off + xor_len;
    let mstride = (wu + 31) / 32 * 4;
    let has_mask = d.len() >= mask_off + mstride * hu;
    let masked = |x: usize, sy: usize| -> bool {
        has_mask && (d[mask_off + sy * mstride + x / 8] >> (7 - (x % 8))) & 1 == 1
    };
    let pal = |i: usize| -> (u8, u8, u8) {
        if i < pal_n {
            let p = pal_off + i * 4;
            (d[p + 2], d[p + 1], d[p])
        } else {
            (0, 0, 0)
        }
    };
    let mut px = vec![0u8; wu * hu * 4];
    let mut any_alpha = false;
    for y in 0..hu {
        let sy = hu - 1 - y; // baris disimpan dari bawah ke atas
        let row = xor_off + sy * stride;
        for x in 0..wu {
            let o = (y * wu + x) * 4;
            let (r, g, b, a) = match bits {
                32 => {
                    let s = row + x * 4;
                    (d[s + 2], d[s + 1], d[s], d[s + 3])
                }
                24 => {
                    let s = row + x * 3;
                    (d[s + 2], d[s + 1], d[s], 255)
                }
                8 => {
                    let (r, g, b) = pal(d[row + x] as usize);
                    (r, g, b, 255)
                }
                _ => {
                    let byte = d[row + x / 2];
                    let i = (if x % 2 == 0 { byte >> 4 } else { byte & 0x0f }) as usize;
                    let (r, g, b) = pal(i);
                    (r, g, b, 255)
                }
            };
            any_alpha |= a != 0;
            px[o] = r;
            px[o + 1] = g;
            px[o + 2] = b;
            px[o + 3] = a;
        }
    }
    // tanpa kanal alpha sungguhan (24/8/4-bit, atau 32-bit yang alpha-nya nol semua): pakai AND mask
    if !(bits == 32 && any_alpha) {
        for y in 0..hu {
            for x in 0..wu {
                px[(y * wu + x) * 4 + 3] = if masked(x, hu - 1 - y) { 0 } else { 255 };
            }
        }
    }
    Some(Rgba { w, h, px })
}

/// Baca ikon terbesar yang bisa didekode dari berkas .exe di `url`. Mengembalikan None bila
/// bukan berkas PE, tidak punya ikon, atau server tidak mendukung Range.
pub async fn app_icon(
    client: &reqwest::Client,
    url: &str,
    referer: Option<&str>,
    cookies: Option<&str>,
) -> Option<Rgba> {
    read_icon(Src { client: Some(client), url, referer, cookies, file: None }).await
}

/// Sama seperti `app_icon`, tetapi dari berkas .exe di disk (unduhan yang sudah selesai).
pub async fn app_icon_file(path: &std::path::Path) -> Option<Rgba> {
    read_icon(Src { client: None, url: "", referer: None, cookies: None, file: Some(path) }).await
}

async fn read_icon(s: Src<'_>) -> Option<Rgba> {
    let head = s.range(0, 4096).await?;
    if !head.starts_with(b"MZ") {
        return None;
    }
    let pe = u32le(&head, 0x3c)? as usize;
    if head.get(pe..pe + 4)? != b"PE\0\0".as_slice() {
        return None;
    }
    let nsec = u16le(&head, pe + 6)?;
    let opt_size = u16le(&head, pe + 20)?;
    let opt = pe + 24;
    let dd = match u16le(&head, opt)? {
        0x10b => opt + 96,
        0x20b => opt + 112,
        _ => return None,
    };
    let res_rva = u32le(&head, dd + 16)? as u64;
    let res_size = u32le(&head, dd + 20)? as u64;
    if res_rva == 0 || res_size == 0 {
        return None;
    }
    let sec0 = opt + opt_size;
    let mut map: Option<(u64, u64)> = None; // (VirtualAddress, PointerToRawData) section resource
    for i in 0..nsec.min(96) {
        let sh = sec0 + i * 40;
        let vsize = u32le(&head, sh + 8)? as u64;
        let va = u32le(&head, sh + 12)? as u64;
        let rsize = u32le(&head, sh + 16)? as u64;
        let raw = u32le(&head, sh + 20)? as u64;
        if res_rva >= va && res_rva < va + vsize.max(rsize) {
            map = Some((va, raw));
            break;
        }
    }
    let (sec_va, sec_raw) = map?;
    let to_raw = |rva: u64| sec_raw + rva.saturating_sub(sec_va);

    // pohon resource (direktori) ada di awal bagian resource
    let tree = s.range(to_raw(res_rva), res_size.min(192 * 1024)).await?;
    let gdir = type_dir(&tree, 14)?;
    let (grva, gsize) = leaf(&tree, gdir, None)?;
    let grp = s.range(to_raw(grva as u64), gsize as u64).await?;
    let count = u16le(&grp, 4)?;
    let mut cands: Vec<(u32, u32, u32, u32)> = Vec::new(); // (lebar, bit, byte, id)
    for i in 0..count.min(32) {
        let e = 6 + i * 14;
        let w = *grp.get(e)? as u32;
        let w = if w == 0 { 256 } else { w };
        cands.push((w, u16le(&grp, e + 6)? as u32, u32le(&grp, e + 8)?, u16le(&grp, e + 12)? as u32));
    }
    cands.sort_by(|a, b| b.0.cmp(&a.0).then(b.1.cmp(&a.1)));
    let idir = type_dir(&tree, 3)?;
    for (_, _, bytes, id) in cands.into_iter().take(3) {
        if bytes > 1_000_000 {
            continue;
        }
        let Some((rva, size)) = leaf(&tree, idir, Some(id)) else { continue };
        let Some(data) = s.range(to_raw(rva as u64), size as u64).await else { continue };
        if let Some(img) = decode_icon(&data) {
            // simpan sebagai master maksimal 128 px (kualitas Lanczos); dialog/daftar memperkecil lagi sesuai ukuran tampil
            return Some(if img.w.max(img.h) > 128 { resize_rgba(&img, 128) } else { img });
        }
    }
    None
}
