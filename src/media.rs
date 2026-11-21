//! Unduhan video/audio (YouTube dll.) lewat yt-dlp.
//! Alat (yt-dlp, ffmpeg, deno) diunduh sekali ke %LOCALAPPDATA%\Smart Download Manager\tools\bin.

use crate::engine::{self, Core, RUN};
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::collections::HashMap;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::process::Command;

const YTDLP_URL: &str = "https://github.com/yt-dlp/yt-dlp/releases/latest/download/yt-dlp.exe";
const FFMPEG_URLS: [&str; 2] = [
    "https://github.com/yt-dlp/FFmpeg-Builds/releases/download/latest/ffmpeg-master-latest-win64-gpl.zip",
    "https://github.com/BtbN/FFmpeg-Builds/releases/download/latest/ffmpeg-master-latest-win64-gpl.zip",
];
const DENO_URL: &str = "https://github.com/denoland/deno/releases/latest/download/deno-x86_64-pc-windows-msvc.zip";

#[derive(Serialize, Clone)]
pub struct MediaInfo {
    pub title: String,
    pub thumbnail: String,
    pub duration: u64,
    pub uploader: String,
    /// metadata musik dari yt-dlp (YouTube Music dll.), kosong bila tidak ada
    pub artist: String,
    pub track: String,
    pub album: String,
    /// tinggi video yang tersedia (px), terbesar dulu
    pub heights: Vec<u32>,
    pub live: bool,
}

fn bin_dir(core: &Core) -> PathBuf {
    core.data_dir.join("tools").join("bin")
}

fn exe(name: &str) -> String {
    if cfg!(windows) {
        format!("{}.exe", name)
    } else {
        name.to_string()
    }
}

fn say(core: &Core, text: &str) {
    core.host.tools_progress(text.to_string());
}

/// Perintah anak proses tanpa jendela konsol.
fn base_cmd(path: &Path) -> Command {
    let mut c = std::process::Command::new(path);
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000);
    }
    let mut t = Command::from(c);
    t.kill_on_drop(true);
    t
}

/// PATH untuk yt-dlp: folder alat di depan agar deno/ffmpeg ditemukan.
fn tool_env(bin: &Path) -> std::ffi::OsString {
    let mut paths = vec![bin.to_path_buf()];
    if let Some(old) = std::env::var_os("PATH") {
        paths.extend(std::env::split_paths(&old));
    }
    std::env::join_paths(paths).unwrap_or_default()
}

fn net_args(cmd: &mut Command, referer: &Option<String>, cookies: &Option<String>) {
    if let Some(r) = referer {
        if !r.is_empty() {
            cmd.arg("--referer").arg(r);
        }
    }
    if let Some(c) = cookies {
        if !c.is_empty() {
            cmd.arg("--add-header").arg(format!("Cookie:{}", c));
        }
    }
}

async fn download_file(core: &Core, url: &str, dest: &Path, label: &str) -> Result<(), String> {
    let client = reqwest::Client::builder()
        .user_agent("SmartDownloadManager")
        .connect_timeout(Duration::from_secs(20))
        .build()
        .map_err(|e| e.to_string())?;
    let mut resp = client
        .get(url)
        .send()
        .await
        .map_err(|e| format!("Gagal mengunduh {}: {}", label, e))?;
    if !resp.status().is_success() {
        return Err(format!("Gagal mengunduh {}: HTTP {}", label, resp.status().as_u16()));
    }
    let total = resp.content_length().unwrap_or(0);
    let part = PathBuf::from(format!("{}.part", dest.to_string_lossy()));
    let mut f = tokio::fs::File::create(&part)
        .await
        .map_err(|e| format!("Tidak bisa menulis {}: {}", label, e))?;
    let mut got: u64 = 0;
    let mut last_pct: u64 = 101;
    while let Some(chunk) = resp
        .chunk()
        .await
        .map_err(|e| format!("Koneksi terputus saat mengunduh {}: {}", label, e))?
    {
        f.write_all(&chunk).await.map_err(|e| e.to_string())?;
        got += chunk.len() as u64;
        if total > 0 {
            let pct = got * 100 / total;
            if pct != last_pct {
                last_pct = pct;
                say(core, &format!("Mengunduh {}… {}%", label, pct));
            }
        }
    }
    f.flush().await.map_err(|e| e.to_string())?;
    drop(f);
    let _ = tokio::fs::remove_file(dest).await;
    tokio::fs::rename(&part, dest).await.map_err(|e| e.to_string())
}

/// Ambil hanya berkas yang dibutuhkan dari zip (mis. ffmpeg.exe) ke folder alat.
fn extract_zip(zip_path: &Path, out: &Path, wanted: &[&str]) -> Result<(), String> {
    let f = std::fs::File::open(zip_path).map_err(|e| e.to_string())?;
    let mut ar = zip::ZipArchive::new(f).map_err(|e| format!("Arsip alat rusak: {}", e))?;
    std::fs::create_dir_all(out).map_err(|e| e.to_string())?;
    for i in 0..ar.len() {
        let mut file = ar.by_index(i).map_err(|e| e.to_string())?;
        let name = file.name().replace('\\', "/");
        let base = name.rsplit('/').next().unwrap_or("").to_string();
        if wanted.iter().any(|w| *w == base) {
            let mut o = std::fs::File::create(out.join(&base)).map_err(|e| e.to_string())?;
            std::io::copy(&mut file, &mut o).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

async fn install_zip(core: &Core, urls: &[&str], label: &str, bin: &Path, wanted: &[&str]) -> Result<(), String> {
    let zip_path = bin.join(format!("{}.zip", label));
    let mut last_err = String::new();
    let mut ok = false;
    for u in urls {
        match download_file(core, u, &zip_path, label).await {
            Ok(()) => {
                ok = true;
                break;
            }
            Err(e) => last_err = e,
        }
    }
    if !ok {
        return Err(last_err);
    }
    say(core, &format!("Memasang {}…", label));
    let (z, b) = (zip_path.clone(), bin.to_path_buf());
    let w: Vec<String> = wanted.iter().map(|s| s.to_string()).collect();
    let r = crate::host::spawn_blocking(move || {
        let refs: Vec<&str> = w.iter().map(|s| s.as_str()).collect();
        extract_zip(&z, &b, &refs)
    })
    .await
    .map_err(|e| e.to_string())?;
    let _ = tokio::fs::remove_file(&zip_path).await;
    r
}

/// Pastikan yt-dlp, ffmpeg, dan deno ada (diunduh sekali saja). Mengembalikan (yt-dlp, folder alat).
pub async fn ensure_tools(core: &Arc<Core>) -> Result<(PathBuf, PathBuf), String> {
    let _guard = core.tools_lock.lock().await;
    let bin = bin_dir(core);
    tokio::fs::create_dir_all(&bin).await.map_err(|e| e.to_string())?;
    let yt = bin.join(exe("yt-dlp"));
    if !yt.exists() {
        say(core, "Menyiapkan alat unduh video (sekali saja)…");
        download_file(core, YTDLP_URL, &yt, "yt-dlp").await?;
    } else {
        maybe_update(core, &yt, &bin).await;
    }
    if !bin.join(exe("ffmpeg")).exists() {
        say(core, "Menyiapkan ffmpeg (sekali saja, ±100 MB)…");
        install_zip(core, &FFMPEG_URLS, "ffmpeg", &bin, &[&exe("ffmpeg"), &exe("ffprobe")]).await?;
    }
    if !bin.join(exe("deno")).exists() {
        say(core, "Menyiapkan deno (sekali saja)…");
        // deno dibutuhkan yt-dlp untuk YouTube; jika gagal, situs lain tetap bisa dipakai
        let _ = install_zip(core, &[DENO_URL], "deno", &bin, &[&exe("deno")]).await;
    }
    say(core, "");
    Ok((yt, bin))
}

/// yt-dlp cepat usang karena situs berubah: perbarui paling sering tiap 3 hari.
async fn maybe_update(core: &Arc<Core>, yt: &Path, bin: &Path) {
    let marker = bin.join("last_update.txt");
    let now = engine::now();
    let last: u64 = std::fs::read_to_string(&marker)
        .ok()
        .and_then(|s| s.trim().parse().ok())
        .unwrap_or(0);
    if now.saturating_sub(last) < 3 * 24 * 3600 {
        return;
    }
    let _ = std::fs::write(&marker, now.to_string());
    say(core, "Memeriksa pembaruan yt-dlp…");
    let mut cmd = base_cmd(yt);
    cmd.arg("-U").stdout(Stdio::null()).stderr(Stdio::null());
    let _ = tokio::time::timeout(Duration::from_secs(60), cmd.status()).await;
}

fn friendly(stderr: &str) -> String {
    let line = stderr
        .lines()
        .rev()
        .find(|l| l.contains("ERROR"))
        .unwrap_or_else(|| stderr.lines().last().unwrap_or(""))
        .trim()
        .to_string();
    let l = line.to_lowercase();
    if l.contains("unsupported url") {
        "Situs atau tautan ini belum didukung.".to_string()
    } else if l.contains("sign in") || l.contains("login") || l.contains("confirm you") {
        "Video ini meminta login atau verifikasi, jadi tidak bisa diunduh.".to_string()
    } else if l.contains("private video") || l.contains("not available") || l.contains("unavailable") {
        "Video tidak tersedia atau bersifat pribadi.".to_string()
    } else if l.contains("ffmpeg") || l.contains("ffprobe") {
        "ffmpeg bermasalah. Hapus folder tools di data aplikasi agar dipasang ulang.".to_string()
    } else if line.is_empty() {
        "yt-dlp gagal tanpa pesan.".to_string()
    } else {
        line.trim_start_matches("ERROR:").trim().to_string()
    }
}

/// Baca info video (judul, thumbnail, kualitas yang tersedia).
pub async fn probe(
    core: &Arc<Core>,
    url: &str,
    referer: Option<String>,
    cookies: Option<String>,
) -> Result<MediaInfo, String> {
    let (yt, bin) = ensure_tools(core).await?;
    let mut cmd = base_cmd(&yt);
    cmd.args(["-J", "--no-playlist", "--no-warnings", "--no-colors"]);
    cmd.env("PATH", tool_env(&bin));
    net_args(&mut cmd, &referer, &cookies);
    cmd.arg(url);
    cmd.stdin(Stdio::null());
    let out = tokio::time::timeout(Duration::from_secs(90), cmd.output())
        .await
        .map_err(|_| "Waktu habis saat membaca info video.".to_string())?
        .map_err(|e| format!("yt-dlp tidak bisa dijalankan: {}", e))?;
    if !out.status.success() {
        return Err(friendly(&String::from_utf8_lossy(&out.stderr)));
    }
    let v: serde_json::Value =
        serde_json::from_slice(&out.stdout).map_err(|e| format!("Info video tidak terbaca: {}", e))?;
    let text = |k: &str| v.get(k).and_then(|x| x.as_str()).unwrap_or("").to_string();
    let mut heights: Vec<u32> = v
        .get("formats")
        .and_then(|f| f.as_array())
        .map(|a| {
            a.iter()
                .filter(|f| f.get("vcodec").and_then(|c| c.as_str()).map(|c| c != "none").unwrap_or(false))
                .filter_map(|f| f.get("height").and_then(|h| h.as_u64()))
                .map(|h| h as u32)
                .collect()
        })
        .unwrap_or_default();
    heights.sort_unstable_by(|a, b| b.cmp(a));
    heights.dedup();
    Ok(MediaInfo {
        title: text("title"),
        thumbnail: text("thumbnail"),
        duration: v.get("duration").and_then(|d| d.as_f64()).unwrap_or(0.0) as u64,
        uploader: {
            let u = text("uploader");
            if u.is_empty() {
                text("channel")
            } else {
                u
            }
        },
        artist: {
            let a = text("artist");
            if a.is_empty() {
                text("creator")
            } else {
                a
            }
        },
        track: text("track"),
        album: text("album"),
        heights,
        live: v.get("is_live").and_then(|b| b.as_bool()).unwrap_or(false),
    })
}

type InfoCell = Arc<tokio::sync::OnceCell<Result<MediaInfo, String>>>;
static INFO_CACHE: OnceLock<Mutex<HashMap<String, (Instant, InfoCell)>>> = OnceLock::new();

/// Baca info video lewat cache. Permintaan yang sama (mis. dari prefetch yang sedang berjalan)
/// menunggu hasil yang sama, jadi yt-dlp tidak dijalankan dua kali.
pub async fn probe_cached(
    core: &Arc<Core>,
    url: &str,
    referer: Option<String>,
    cookies: Option<String>,
) -> Result<MediaInfo, String> {
    let cell: InfoCell = {
        let mut m = INFO_CACHE.get_or_init(|| Mutex::new(HashMap::new())).lock().unwrap();
        m.retain(|_, v| v.0.elapsed() < Duration::from_secs(600));
        if m.len() >= 24 {
            let oldest = m.iter().min_by_key(|(_, v)| v.0).map(|(k, _)| k.clone());
            if let Some(k) = oldest {
                m.remove(&k);
            }
        }
        m.entry(url.to_string())
            .or_insert_with(|| (Instant::now(), Arc::new(tokio::sync::OnceCell::new())))
            .1
            .clone()
    };
    let r = cell.get_or_init(|| probe(core, url, referer, cookies)).await.clone();
    if r.is_err() {
        // kegagalan tidak disimpan: coba lagi saat diminta berikutnya
        if let Some(m) = INFO_CACHE.get() {
            m.lock().unwrap().remove(url);
        }
    }
    r
}

/// Dipanggil ekstensi saat pengguna mengarahkan kursor ke tombol video: baca info di latar belakang
/// supaya dialog Unduh video langsung siap. Dilewati bila alat (yt-dlp/ffmpeg) belum terpasang,
/// agar tidak mengunduh ±100 MB hanya karena kursor lewat.
pub async fn prefetch(core: Arc<Core>, url: String, referer: Option<String>, cookies: Option<String>) {
    let bin = bin_dir(&core);
    if !bin.join(exe("yt-dlp")).exists() || !bin.join(exe("ffmpeg")).exists() {
        return;
    }
    let _ = probe_cached(&core, &url, referer, cookies).await;
}

/// Hapus sisa berkas sementara milik unduhan ini (<id>.*).
pub fn cleanup(temp: &Path, id: &str) {
    let prefix = format!("{}.", id);
    if let Ok(rd) = std::fs::read_dir(temp) {
        for e in rd.flatten() {
            if e.file_name().to_string_lossy().starts_with(&prefix) {
                let _ = std::fs::remove_file(e.path());
            }
        }
    }
}

/// Berkas hasil akhir: <id>.<ext> (tanpa titik lain, bukan .part / fragmen format).
fn find_output(temp: &Path, id: &str) -> Option<PathBuf> {
    let prefix = format!("{}.", id);
    let mut best: Option<(u64, PathBuf)> = None;
    for e in std::fs::read_dir(temp).ok()?.flatten() {
        let name = e.file_name().to_string_lossy().to_string();
        if let Some(rest) = name.strip_prefix(&prefix) {
            if !rest.is_empty() && !rest.contains('.') {
                let len = e.metadata().map(|m| m.len()).unwrap_or(0);
                if best.as_ref().map(|b| len > b.0).unwrap_or(true) {
                    best = Some((len, e.path()));
                }
            }
        }
    }
    best.map(|b| b.1)
}

fn num(s: &str) -> Option<u64> {
    s.trim().parse::<f64>().ok().filter(|v| *v > 0.0).map(|v| v as u64)
}

/// Jalankan yt-dlp untuk satu unduhan dan perbarui progresnya.
pub async fn run(core: Arc<Core>, id: String, ctrl: Arc<AtomicU8>) {
    let dl = match core.get(&id) {
        Some(d) => d,
        None => return,
    };
    let spec = match &dl.media {
        Some(m) => m.clone(),
        None => return,
    };
    let (yt, bin) = match ensure_tools(&core).await {
        Ok(v) => v,
        Err(e) => {
            engine::mark_error(&core, &id, &ctrl, e);
            return;
        }
    };
    if ctrl.load(Ordering::SeqCst) != RUN {
        return;
    }
    let temp = core.temp_dir();
    if let Err(e) = tokio::fs::create_dir_all(&temp).await {
        engine::mark_error(&core, &id, &ctrl, format!("Folder sementara tidak bisa dibuat: {}", e));
        return;
    }

    let mut cmd = base_cmd(&yt);
    cmd.args(["--no-playlist", "--newline", "--no-colors", "--no-warnings", "-c", "--retries", "10"]);
    cmd.arg("--ffmpeg-location").arg(&bin);
    cmd.args([
        "--progress-template",
        "download:SDMP|%(progress.downloaded_bytes)s|%(progress.total_bytes)s|%(progress.total_bytes_estimate)s",
    ]);
    cmd.arg("-o").arg(temp.join(format!("{}.%(ext)s", id)));
    if spec.kind == "mp3" {
        cmd.args(["-f", "ba/b", "-x", "--audio-format", "mp3"]);
        let q = if spec.quality > 0 { format!("{}K", spec.quality) } else { "0".to_string() };
        cmd.arg("--audio-quality").arg(q);
    } else {
        let f = if spec.quality > 0 {
            format!("bv*[height<={h}]+ba/b[height<={h}]/b", h = spec.quality)
        } else {
            "bv*+ba/b".to_string()
        };
        cmd.arg("-f").arg(f);
        cmd.args(["-S", "vcodec:h264,res,acodec:m4a", "--merge-output-format", "mp4"]);
    }
    {
        let s = core.settings.lock().unwrap();
        if s.speed_limit && s.speed_kbps > 0 {
            cmd.arg("--limit-rate").arg(format!("{}K", s.speed_kbps));
        }
    }
    net_args(&mut cmd, &dl.referer, &dl.cookies);
    cmd.arg(&dl.url);
    cmd.env("PATH", tool_env(&bin));
    cmd.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());

    let mut child = match cmd.spawn() {
        Ok(c) => c,
        Err(e) => {
            engine::mark_error(&core, &id, &ctrl, format!("yt-dlp tidak bisa dijalankan: {}", e));
            return;
        }
    };
    let stdout = child.stdout.take();
    let stderr = child.stderr.take();

    // progres dari stdout
    let (c2, id2) = (core.clone(), id.clone());
    let out_task = crate::host::spawn(async move {
        let stdout = match stdout {
            Some(s) => s,
            None => return,
        };
        let mut lines = BufReader::new(stdout).lines();
        let (mut base, mut last_total, mut last_dl) = (0u64, 0u64, 0u64);
        while let Ok(Some(line)) = lines.next_line().await {
            if let Some(rest) = line.strip_prefix("SDMP|") {
                let p: Vec<&str> = rest.split('|').collect();
                if p.len() < 3 {
                    continue;
                }
                let got = num(p[0]).unwrap_or(0);
                let tot = num(p[1]).or_else(|| num(p[2])).unwrap_or(0);
                // aliran berikutnya (mis. audio setelah video) dimulai dari nol
                if got + 4096 < last_dl {
                    base += last_total;
                }
                last_dl = got;
                if tot > 0 {
                    last_total = tot;
                }
                let size = base + last_total.max(got);
                let mut m = c2.map.lock().unwrap();
                if let Some(e) = m.get_mut(&id2) {
                    e.dl.size = size;
                    e.dl.downloaded = (base + got).min(size);
                }
            }
        }
    });

    // pesan kesalahan dari stderr
    let errbuf: Arc<Mutex<String>> = Arc::new(Mutex::new(String::new()));
    let eb = errbuf.clone();
    let err_task = crate::host::spawn(async move {
        let stderr = match stderr {
            Some(s) => s,
            None => return,
        };
        let mut lines = BufReader::new(stderr).lines();
        while let Ok(Some(line)) = lines.next_line().await {
            let mut b = eb.lock().unwrap();
            if b.len() < 4000 {
                b.push_str(&line);
                b.push('\n');
            }
        }
    });

    let status = loop {
        if ctrl.load(Ordering::SeqCst) != RUN {
            // dijeda atau dibatalkan: hentikan yt-dlp (lanjut memakai berkas .part)
            let _ = child.kill().await;
            let _ = child.wait().await;
            out_task.abort();
            err_task.abort();
            return;
        }
        match child.try_wait() {
            Ok(Some(st)) => break st,
            Ok(None) => tokio::time::sleep(Duration::from_millis(300)).await,
            Err(e) => {
                engine::mark_error(&core, &id, &ctrl, e.to_string());
                return;
            }
        }
    };
    let _ = out_task.await;
    let _ = err_task.await;

    if ctrl.load(Ordering::SeqCst) != RUN {
        return;
    }
    if !status.success() {
        let msg = friendly(&errbuf.lock().unwrap());
        engine::mark_error(&core, &id, &ctrl, msg);
        return;
    }
    let out = match find_output(&temp, &id) {
        Some(p) => p,
        None => {
            engine::mark_error(&core, &id, &ctrl, "Hasil unduhan tidak ditemukan.".to_string());
            return;
        }
    };
    // audio: cari artis, judul, album, dan sampul album, lalu tanamkan ke MP3 (gagal = tetap berhasil tanpa tag)
    if spec.kind == "mp3" && out.extension().and_then(|e| e.to_str()) == Some("mp3") {
        if let Ok(info) = probe_cached(&core, &dl.url, dl.referer.clone(), dl.cookies.clone()).await {
            if let Some(t) = crate::tags::lookup(&core.client, &info).await {
                let ffmpeg = bin.join(exe("ffmpeg"));
                let _ = crate::tags::embed(&core.client, &ffmpeg, &temp, &id, &out, &t).await;
            }
        }
    }
    let len = std::fs::metadata(&out).map(|m| m.len()).unwrap_or(0);
    let ext = out.extension().and_then(|e| e.to_str()).unwrap_or("mp4").to_string();
    // nama akhir: judul yang dipilih + ekstensi hasil
    let stem = match dl.filename.rfind('.') {
        Some(i) if i > 0 => dl.filename[..i].to_string(),
        _ => dl.filename.clone(),
    };
    let final_name = core.unique_name(&dl.dir, &format!("{}.{}", stem, ext));
    {
        let mut m = core.map.lock().unwrap();
        if let Some(e) = m.get_mut(&id) {
            e.dl.tmp = Some(out.to_string_lossy().to_string());
            e.dl.filename = final_name;
            e.dl.size = len;
            e.dl.downloaded = len;
        }
    }
    if let Err(e) = engine::finalize(&core, &id).await {
        engine::mark_error(&core, &id, &ctrl, e);
        return;
    }
    engine::mark_done(&core, &id, &ctrl);
}
