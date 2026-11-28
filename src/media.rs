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
/// Alasan deno gagal dipasang (kosong bila baik-baik saja); ditampilkan bila YouTube menolak.
static DENO_ERR: Mutex<String> = Mutex::new(String::new());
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
    c.env("PYTHONUTF8", "1");
    c.env("PYTHONIOENCODING", "utf-8");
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

/// Situs yang yt-dlp tangani sendiri dengan baik tanpa cookie browser (YouTube). Mengirim cookie sesi
/// browser lewat header ke YouTube justru sering membuat YouTube menolak ("not available on this app",
/// "Requested format is not available"), jadi cookie hanya dipakai sebagai percobaan kedua.
fn is_plain_site(url: &str) -> bool {
    let host = reqwest::Url::parse(url)
        .ok()
        .and_then(|u| u.host_str().map(|h| h.to_ascii_lowercase()))
        .unwrap_or_default();
    host.ends_with("youtube.com") || host.ends_with("youtu.be") || host.ends_with("youtube-nocookie.com")
}

/// Tautan yang baru berhasil dibaca setelah cookie browser disertakan (video umur/anggota/pribadi).
fn needs_cookies() -> &'static Mutex<std::collections::HashSet<String>> {
    static S: OnceLock<Mutex<std::collections::HashSet<String>>> = OnceLock::new();
    S.get_or_init(|| Mutex::new(std::collections::HashSet::new()))
}

/// Simpan pesan lengkap kegagalan terakhir ke `yt-dlp-log.txt` di folder data aplikasi (untuk diagnosa).
fn log_failure(core: &Core, what: &str, url: &str, stderr: &str) {
    let deno = bin_dir(core).join(exe("deno")).exists();
    let text = format!(
        "[{}] {}\nURL: {}\ndeno terpasang: {}\n\n{}\n\n",
        engine::now(),
        what,
        url,
        deno,
        stderr
    );
    append_log(core, &text);
}

/// Tambahkan teks ke `yt-dlp-log.txt` (dipangkas bila sudah lebih dari ±200 KB).
fn append_log(core: &Core, text: &str) {
    use std::io::Write;
    let path = core.data_dir.join("yt-dlp-log.txt");
    let big = std::fs::metadata(&path).map(|m| m.len() > 200_000).unwrap_or(false);
    let mut o = std::fs::OpenOptions::new();
    o.create(true).write(true);
    if big {
        o.truncate(true);
    } else {
        o.append(true);
    }
    if let Ok(mut f) = o.open(&path) {
        let _ = f.write_all(text.as_bytes());
    }
}

/// Catatan diagnosa bebas (mis. daftar tautan video yang dicoba) ke `yt-dlp-log.txt`.
pub fn log_note(core: &Core, text: &str) {
    append_log(core, &format!("[{}] {}\n\n", engine::now(), text));
}

/// User-Agent browser terakhir yang dikirim ekstensi (dipakai bersama referer/cookie bila situsnya bukan YouTube).
fn ua_cell() -> &'static Mutex<String> {
    static S: OnceLock<Mutex<String>> = OnceLock::new();
    S.get_or_init(|| Mutex::new(String::new()))
}

pub fn set_ua(ua: &str) {
    let ua = ua.trim();
    if !ua.is_empty() && ua.len() < 400 && !ua.contains(['\r', '\n']) {
        *ua_cell().lock().unwrap() = ua.to_string();
    }
}

fn net_args(cmd: &mut Command, referer: &Option<String>, cookies: &Option<String>) {
    if let Some(r) = referer {
        if !r.is_empty() {
            cmd.arg("--referer").arg(r);
            // pemutar web (hls.js dll.) mengirim Origin; sebagian CDN menolak permintaan tanpa Origin
            if let Ok(u) = reqwest::Url::parse(r) {
                let o = u.origin().ascii_serialization();
                if o != "null" {
                    cmd.arg("--add-header").arg(format!("Origin:{}", o));
                }
            }
        }
    }
    if let Some(c) = cookies {
        if !c.is_empty() {
            cmd.arg("--add-header").arg(format!("Cookie:{}", c));
        }
    }
    // Pembacaan YouTube tahap pertama tanpa referer/cookie: biarkan yt-dlp memakai UA-nya sendiri.
    if referer.is_some() || cookies.is_some() {
        let ua = ua_cell().lock().unwrap().clone();
        if !ua.is_empty() {
            cmd.arg("--user-agent").arg(ua);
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
        match install_zip(core, &[DENO_URL], "deno", &bin, &[&exe("deno")]).await {
            Ok(()) => {
                *DENO_ERR.lock().unwrap() = String::new();
            }
            Err(e) => {
                *DENO_ERR.lock().unwrap() = e;
            }
        }
    }
    say(core, "");
    Ok((yt, bin))
}

/// yt-dlp cepat usang karena situs berubah (YouTube hampir tiap minggu): perbarui paling sering tiap hari.
async fn maybe_update(core: &Arc<Core>, yt: &Path, bin: &Path) {
    let marker = bin.join("last_update.txt");
    let now = engine::now();
    let last: u64 = std::fs::read_to_string(&marker)
        .ok()
        .and_then(|s| s.trim().parse().ok())
        .unwrap_or(0);
    if now.saturating_sub(last) < 24 * 3600 {
        return;
    }
    let _ = std::fs::write(&marker, now.to_string());
    say(core, "Memeriksa pembaruan yt-dlp…");
    let mut cmd = base_cmd(yt);
    cmd.arg("-U").stdout(Stdio::null()).stderr(Stdio::null());
    let _ = tokio::time::timeout(Duration::from_secs(60), cmd.status()).await;
}

fn short(s: &str, n: usize) -> String {
    let t: String = s.chars().take(n).collect();
    if s.chars().count() > n {
        format!("{}…", t)
    } else {
        t
    }
}

/// Ubah keluaran galat yt-dlp jadi pesan yang mudah dipahami. Detail asli dari yt-dlp selalu ikut
/// ditampilkan di akhir supaya penyebab sebenarnya terlihat (jangan menebak-nebak).
fn friendly(stderr: &str, deno_ok: bool) -> String {
    let raw = stderr
        .lines()
        .rev()
        .find(|l| l.contains("ERROR"))
        .or_else(|| stderr.lines().rev().find(|l| !l.trim().is_empty()))
        .unwrap_or("")
        .trim()
        .to_string();
    let detail = raw.trim_start_matches("ERROR:").trim().to_string();
    let l = detail.to_lowercase();
    let all = stderr.to_lowercase();
    let js_problem = all.contains("javascript runtime")
        || all.contains("js runtime")
        || all.contains("challenge solving failed")
        || all.contains("n challenge")
        || all.contains("signature solving failed")
        || all.contains("only images are available");
    let msg: String = if l.contains("unsupported url") {
        "Situs atau tautan ini belum didukung.".to_string()
    } else if l.contains("sign in") || l.contains("login") || l.contains("confirm you") || l.contains("age-restricted") {
        "Video ini meminta login atau verifikasi, jadi tidak bisa diunduh.".to_string()
    } else if js_problem || l.contains("requested format is not available") {
        if !deno_ok {
            let why = DENO_ERR.lock().unwrap().clone();
            if why.is_empty() {
                "YouTube butuh deno (alat bantu) tetapi deno belum terpasang. Coba lagi; aplikasi akan memasangnya ulang.".to_string()
            } else {
                format!("YouTube butuh deno tetapi deno gagal dipasang ({}).", short(&why, 90))
            }
        } else {
            "YouTube tidak memberi format yang bisa diunduh. Coba lagi beberapa saat (yt-dlp diperbarui otomatis).".to_string()
        }
    } else if l.contains("private video") {
        "Video bersifat pribadi.".to_string()
    } else if l.contains("video unavailable")
        || l.contains("this video is not available")
        || l.contains("been removed")
        || l.contains("not available in your country")
        || l.contains("blocked it")
    {
        "Video tidak tersedia (dihapus, dibatasi wilayah, atau pribadi).".to_string()
    } else if l.contains("ffmpeg") || l.contains("ffprobe") {
        "ffmpeg bermasalah. Hapus folder tools di data aplikasi agar dipasang ulang.".to_string()
    } else if detail.is_empty() {
        "yt-dlp gagal tanpa pesan.".to_string()
    } else {
        detail.clone()
    };
    if !detail.is_empty() && msg != detail {
        format!("{} (yt-dlp: {})", msg, short(&detail, 150))
    } else {
        msg
    }
}

/// Satu kali pembacaan info video dengan yt-dlp.
async fn probe_once(
    core: &Arc<Core>,
    yt: &Path,
    bin: &Path,
    url: &str,
    referer: Option<String>,
    cookies: Option<String>,
) -> Result<MediaInfo, String> {
    let mut cmd = base_cmd(yt);
    cmd.args(["-J", "--no-playlist", "--no-colors"]);
    cmd.env("PATH", tool_env(bin));
    net_args(&mut cmd, &referer, &cookies);
    cmd.arg(url);
    cmd.stdin(Stdio::null());
    let out = tokio::time::timeout(Duration::from_secs(90), cmd.output())
        .await
        .map_err(|_| "Waktu habis saat membaca info video.".to_string())?
        .map_err(|e| format!("yt-dlp tidak bisa dijalankan: {}", e))?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr).to_string();
        log_failure(core, "probe", url, &err);
        return Err(friendly(&err, bin.join(exe("deno")).exists()));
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

/// Baca info video (judul, thumbnail, kualitas yang tersedia).
/// YouTube dibaca dulu TANPA cookie/referer browser; bila gagal dan ada cookie, dicoba sekali lagi
/// dengan cookie (untuk video yang butuh login). Situs lain langsung memakai cookie/referer.
pub async fn probe(
    core: &Arc<Core>,
    url: &str,
    referer: Option<String>,
    cookies: Option<String>,
) -> Result<MediaInfo, String> {
    let (yt, bin) = ensure_tools(core).await?;
    if !is_plain_site(url) {
        return probe_once(core, &yt, &bin, url, referer, cookies).await;
    }
    match probe_once(core, &yt, &bin, url, None, None).await {
        Ok(i) => Ok(i),
        Err(first) => {
            let has_cookies = cookies.as_deref().map(|c| !c.is_empty()).unwrap_or(false);
            if has_cookies {
                if let Ok(i) = probe_once(core, &yt, &bin, url, referer, cookies).await {
                    needs_cookies().lock().unwrap().insert(url.to_string());
                    return Ok(i);
                }
            }
            Err(first)
        }
    }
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
    cmd.args(["--no-playlist", "--newline", "--no-colors", "-c", "--retries", "10"]);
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
    // YouTube: tanpa cookie browser kecuali pembacaan info tadi memang baru berhasil dengan cookie
    if !is_plain_site(&dl.url) || needs_cookies().lock().unwrap().contains(&dl.url) {
        net_args(&mut cmd, &dl.referer, &dl.cookies);
    }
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
        let raw = errbuf.lock().unwrap().clone();
        log_failure(&core, "unduh", &dl.url, &raw);
        let msg = friendly(&raw, bin.join(exe("deno")).exists());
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
    // "Timpa" dipilih pengguna: pakai nama persis (berkas lama diganti saat dipindah); selain itu hindari tabrakan nama
    let final_name = if dl.overwrite {
        format!("{}.{}", stem, ext)
    } else {
        core.unique_name(&dl.dir, &format!("{}.{}", stem, ext))
    };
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
