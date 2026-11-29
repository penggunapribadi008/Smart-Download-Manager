//! Engine unduhan: probe URL, unduhan bersegmen (multi-koneksi), resume, penyimpanan status.
//! Tidak bergantung pada UI selain mengirim event lewat trait `Host`.

use serde::{de::DeserializeOwned, Deserialize, Serialize};
use std::collections::HashMap;
use std::io::SeekFrom;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use crate::host::Host;
use tokio::io::{AsyncSeekExt, AsyncWriteExt};

pub const RUN: u8 = 0;
pub const PAUSE: u8 = 1;
pub const CANCEL: u8 = 2;

// ---------- tipe data ----------

#[derive(Clone, Serialize, Deserialize)]
pub struct Seg {
    pub start: u64,
    pub end: u64, // inklusif
    pub done: u64,
}

/// Unduhan video/audio lewat yt-dlp (kind: mp4 | mp3; quality: tinggi px untuk mp4 atau kbps untuk mp3, 0 = terbaik).
#[derive(Clone, Serialize, Deserialize)]
pub struct MediaSpec {
    pub kind: String,
    pub quality: u32,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Download {
    pub id: String,
    pub url: String,
    pub filename: String,
    pub dir: String,
    pub category: String,
    pub size: u64,
    pub downloaded: u64,
    /// queued | running | paused | done | error
    pub status: String,
    pub resumable: bool,
    pub segments: Vec<Seg>,
    pub referer: Option<String>,
    pub cookies: Option<String>,
    pub created_at: u64,
    pub finished_at: Option<u64>,
    pub error: Option<String>,
    #[serde(default)]
    pub speed: f64,
    /// Berkas kerja di folder sementara (jika diatur); dipindah ke folder tujuan saat selesai.
    #[serde(default)]
    pub tmp: Option<String>,
    #[serde(default)]
    pub media: Option<MediaSpec>,
    /// Pengguna memilih "Timpa" saat nama file sudah ada: nama tidak diganti dengan (1), (2), dst.
    #[serde(default)]
    pub overwrite: bool,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Settings {
    pub connections: u32,
    pub close_to_tray: bool,
    pub show_done_window: bool,
    pub port: u16,
    #[serde(default)]
    pub speed_limit: bool,
    #[serde(default = "default_kbps")]
    pub speed_kbps: u64,
    #[serde(default)]
    pub temp_dir: String,
    /// Kategori buatan pengguna (dulu disimpan di localStorage jendela web).
    #[serde(default)]
    pub cats: Vec<CustomCat>,
    /// "" = ikut tema sistem, "light" atau "dark".
    #[serde(default)]
    pub theme: String,
    /// Periksa pembaruan aplikasi otomatis (GitHub Releases).
    #[serde(default = "default_true")]
    pub auto_update: bool,
    /// Tag rilis yang dipilih "Abaikan" di dialog pembaruan (tidak ditawarkan lagi otomatis).
    #[serde(default)]
    pub skip_version: String,
}

/// Kategori buatan pengguna: `n` nama, `d` folder (kosong = otomatis), `e` daftar ekstensi.
#[derive(Clone, Serialize, Deserialize, Default)]
pub struct CustomCat {
    pub n: String,
    #[serde(default)]
    pub d: String,
    #[serde(default)]
    pub e: Vec<String>,
}

/// Folder sementara bawaan: %APPDATA%\Smart Download Manager\Temp
pub fn default_temp_dir() -> PathBuf {
    dirs::data_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("Smart Download Manager")
        .join("Temp")
}

fn default_kbps() -> u64 {
    1024
}

fn default_true() -> bool {
    true
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            connections: 8,
            close_to_tray: true,
            show_done_window: true,
            port: 38597,
            speed_limit: false,
            speed_kbps: 1024,
            temp_dir: String::new(),
            cats: Vec::new(),
            theme: String::new(),
            auto_update: true,
            skip_version: String::new(),
        }
    }
}

#[derive(Clone, Serialize, Deserialize, Default)]
pub struct NewReq {
    pub url: String,
    pub filename: Option<String>,
    pub referer: Option<String>,
    pub cookies: Option<String>,
    /// mp4 | mp3 bila permintaan berasal dari tombol video di browser
    #[serde(default)]
    pub media: Option<String>,
    /// judul halaman dari browser; dipakai sebagai nama file sementara sebelum info video selesai dibaca
    #[serde(default)]
    pub title: Option<String>,
    /// tautan media langsung yang terdeteksi di halaman (cadangan bila yt-dlp tidak mengenali situsnya)
    #[serde(default)]
    pub candidates: Vec<String>,
    /// alamat iframe tempat pemutar video berada (bila video ada di dalam iframe)
    #[serde(default)]
    pub frame: Option<String>,
    /// User-Agent browser; dipakai yt-dlp supaya CDN yang mengikat tautan ke browser tetap mau melayani
    #[serde(default)]
    pub ua: Option<String>,
}

/// Nama file yang sudah ada (di folder tujuan atau di daftar unduhan) saat unduhan baru ditambahkan.
#[derive(Clone, Debug)]
pub struct Conflict {
    pub on_disk: bool,
    pub in_list: bool,
    /// nama pengganti bila pengguna memilih "Buat nama lain"
    pub alt: String,
}

#[derive(Clone, Serialize)]
pub struct ProbeInfo {
    pub filename: String,
    pub size: u64,
    pub resumable: bool,
    pub category: String,
    pub https: bool,
    /// Server menjawab dengan halaman web (text/html), bukan berkas.
    pub html: bool,
}

pub struct Entry {
    pub dl: Download,
    pub ctrl: Arc<AtomicU8>,
    pub last: u64,
}

pub struct Core {
    pub map: Mutex<HashMap<String, Entry>>,
    pub client: reqwest::Client,
    pub settings: Mutex<Settings>,
    pub data_dir: PathBuf,
    pub pending: Mutex<Option<NewReq>>,
    pub token: String,
    pub host: Arc<dyn Host>,
    /// Slot waktu berikutnya untuk pembatas kecepatan global.
    pub slot: Mutex<std::time::Instant>,
    /// Permintaan terakhir dari ekstensi (untuk membuang permintaan ganda).
    pub last_req: Mutex<Option<(String, std::time::Instant)>>,
    /// Mencegah dua pemasangan alat (yt-dlp/ffmpeg) berjalan bersamaan.
    pub tools_lock: tokio::sync::Mutex<()>,
}

// ---------- util ----------

pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn read_json<T: DeserializeOwned>(p: &Path) -> Option<T> {
    let bytes = std::fs::read(p).ok()?;
    serde_json::from_slice(&bytes).ok()
}

pub fn category_of(name: &str) -> &'static str {
    let ext = name.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
    match ext.as_str() {
        "zip" | "rar" | "7z" | "gz" | "tgz" | "tar" | "bz2" | "xz" | "iso" => "compressed",
        "exe" | "msi" | "dmg" | "pkg" | "deb" | "rpm" | "apk" | "appimage" | "msix" => "program",
        "mp4" | "mkv" | "webm" | "avi" | "mov" | "flv" | "wmv" | "ts" | "m3u8" | "mpg" | "mpeg" | "3gp" => "video",
        "mp3" | "flac" | "aac" | "wav" | "ogg" | "m4a" | "wma" | "opus" => "music",
        _ => "document",
    }
}

pub fn default_dir(category: &str) -> String {
    let base = dirs::download_dir().unwrap_or_else(|| PathBuf::from("."));
    if let Some(name) = category.strip_prefix("c:") {
        let clean = sanitize(name);
        let clean = if clean.trim().is_empty() { "Lainnya".to_string() } else { clean };
        return base.join(clean).to_string_lossy().to_string();
    }
    let sub = match category {
        "compressed" => "Compressed",
        "program" => "Program",
        "video" => "Video",
        "music" => "Music",
        _ => "Document",
    };
    base.join(sub).to_string_lossy().to_string()
}

pub fn sanitize(n: &str) -> String {
    let s: String = n
        .chars()
        .map(|c| {
            if "<>:\"/\\|?*".contains(c) || c.is_control() {
                '_'
            } else {
                c
            }
        })
        .collect();
    s.trim().trim_matches('.').to_string()
}

fn filename_from_cd(v: &str) -> Option<String> {
    let lower = v.to_ascii_lowercase();
    if let Some(i) = lower.find("filename*=") {
        let rest = v[i + 10..].split(';').next()?.trim();
        let val = rest.splitn(3, '\'').last()?;
        let dec = percent_encoding::percent_decode_str(val)
            .decode_utf8_lossy()
            .to_string();
        if !dec.is_empty() {
            return Some(dec);
        }
    }
    if let Some(i) = lower.find("filename=") {
        let rest = v[i + 9..].split(';').next()?.trim().trim_matches('"');
        if !rest.is_empty() {
            return Some(rest.to_string());
        }
    }
    None
}

fn filename_from_url(url: &str) -> Option<String> {
    let u = reqwest::Url::parse(url).ok()?;
    let last = u.path_segments()?.last()?.to_string();
    let dec = percent_encoding::percent_decode_str(&last)
        .decode_utf8_lossy()
        .to_string();
    if dec.is_empty() {
        None
    } else {
        Some(dec)
    }
}

fn make_segments(size: u64, resumable: bool, conns: u32) -> Vec<Seg> {
    if !resumable || size == 0 {
        return vec![Seg {
            start: 0,
            end: if size > 0 { size - 1 } else { 0 },
            done: 0,
        }];
    }
    let n = std::cmp::max(1, std::cmp::min(conns as u64, size / (1024 * 1024)));
    let part = size / n;
    (0..n)
        .map(|i| {
            let start = i * part;
            let end = if i == n - 1 { size - 1 } else { start + part - 1 };
            Seg { start, end, done: 0 }
        })
        .collect()
}

// ---------- probe ----------

async fn probe_req(
    client: &reqwest::Client,
    url: &str,
    referer: Option<&str>,
    cookies: Option<&str>,
    range: bool,
) -> Result<reqwest::Response, String> {
    let mut req = client.get(url).header("Accept-Encoding", "identity");
    if range {
        req = req.header("Range", "bytes=0-0");
    }
    if let Some(r) = referer {
        req = req.header("Referer", r);
    }
    if let Some(c) = cookies {
        req = req.header("Cookie", c);
    }
    tokio::time::timeout(Duration::from_secs(25), req.send())
        .await
        .map_err(|_| "Server tidak merespons".to_string())?
        .map_err(|e| format!("Gagal terhubung: {}", e))
}

pub async fn probe(
    client: &reqwest::Client,
    url: &str,
    referer: Option<&str>,
    cookies: Option<&str>,
) -> Result<ProbeInfo, String> {
    let parsed = reqwest::Url::parse(url).map_err(|_| "Tautan tidak valid".to_string())?;
    if parsed.scheme() != "http" && parsed.scheme() != "https" {
        return Err("Hanya mendukung tautan http dan https".into());
    }
    let mut resp = probe_req(client, url, referer, cookies, true).await?;
    if !(200..300).contains(&resp.status().as_u16()) {
        // sebagian server menolak permintaan Range: coba sekali lagi tanpa Range
        resp = probe_req(client, url, referer, cookies, false).await?;
    }
    let st = resp.status().as_u16();
    if !(200..300).contains(&st) {
        return Err(format!("Server menjawab HTTP {}", st));
    }
    let hdr = |k: &str| -> Option<String> {
        resp.headers()
            .get(k)
            .and_then(|v| v.to_str().ok())
            .map(|s| s.to_string())
    };
    let (size, resumable) = if st == 206 {
        let total = hdr("content-range")
            .and_then(|v| v.rsplit('/').next().map(|s| s.trim().to_string()))
            .and_then(|s| s.parse::<u64>().ok())
            .unwrap_or(0);
        (total, total > 0)
    } else {
        (resp.content_length().unwrap_or(0), false)
    };
    let raw = hdr("content-disposition")
        .and_then(|v| filename_from_cd(&v))
        .or_else(|| filename_from_url(url))
        .unwrap_or_else(|| "unduhan".to_string());
    let mut filename = sanitize(&raw);
    if filename.is_empty() {
        filename = "unduhan".into();
    }
    let category = category_of(&filename).to_string();
    let html = hdr("content-type")
        .map(|c| c.to_ascii_lowercase().contains("text/html"))
        .unwrap_or(false);
    Ok(ProbeInfo {
        filename,
        size,
        resumable,
        category,
        https: parsed.scheme() == "https",
        html,
    })
}

// ---------- Core ----------

impl Core {
    pub fn new(host: Arc<dyn Host>) -> Arc<Core> {
        // Data aplikasi: %LOCALAPPDATA%\Smart Download Manager (bukan folder bernama identifier)
        let data_dir = dirs::data_local_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("Smart Download Manager");
        let _ = std::fs::create_dir_all(&data_dir);
        // Migrasi dari lokasi lama (versi sebelumnya) jika data baru belum ada
        if let Some(old) = dirs::data_dir().map(|d| d.join("com.rama.smartdownloadmanager")) {
            if old.exists() && old != data_dir {
                let mut all_ok = true;
                for f in ["settings.json", "downloads.json", "token.txt"] {
                    let (o, n) = (old.join(f), data_dir.join(f));
                    if o.exists() && !n.exists() && std::fs::copy(&o, &n).is_err() {
                        all_ok = false;
                    }
                }
                // folder lama (bernama identifier) dibersihkan setelah semua data tersalin
                if all_ok {
                    let _ = std::fs::remove_dir_all(&old);
                }
            }
        }
        let settings: Settings = read_json(&data_dir.join("settings.json")).unwrap_or_default();
        let token = std::fs::read_to_string(data_dir.join("token.txt"))
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| {
                let t = uuid::Uuid::new_v4().to_string();
                let _ = std::fs::write(data_dir.join("token.txt"), &t);
                t
            });
        let list: Vec<Download> = read_json(&data_dir.join("downloads.json")).unwrap_or_default();
        let mut map = HashMap::new();
        for mut d in list {
            if d.status == "running" {
                d.status = "paused".into();
            }
            d.speed = 0.0;
            let last = d.downloaded;
            map.insert(
                d.id.clone(),
                Entry {
                    dl: d,
                    ctrl: Arc::new(AtomicU8::new(PAUSE)),
                    last,
                },
            );
        }
        let client = reqwest::Client::builder()
            .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) SmartDownloadManager/0.1")
            .redirect(reqwest::redirect::Policy::limited(10))
            .connect_timeout(Duration::from_secs(20))
            // HTTP/1.1: tiap segmen memakai koneksi TCP sendiri. Dengan HTTP/2 semua segmen berbagi satu
            // koneksi, sehingga satu aliran yang macet bisa menahan unduhan (mis. berhenti di 7 dari 8 segmen).
            .http1_only()
            .tcp_keepalive(Some(Duration::from_secs(30)))
            .build()
            .expect("gagal membuat HTTP client");
        Arc::new(Core {
            map: Mutex::new(map),
            client,
            settings: Mutex::new(settings),
            data_dir,
            pending: Mutex::new(None),
            token,
            host,
            slot: Mutex::new(std::time::Instant::now()),
            last_req: Mutex::new(None),
            tools_lock: tokio::sync::Mutex::new(()),
        })
    }

    /// Pembatas kecepatan global (semua unduhan berbagi satu jatah). Mengembalikan jeda sebelum menulis n byte.
    /// Folder sementara yang dipakai (pengaturan, atau bawaan jika kosong).
    pub fn temp_dir(&self) -> PathBuf {
        let t = self.settings.lock().unwrap().temp_dir.trim().to_string();
        if t.is_empty() {
            default_temp_dir()
        } else {
            PathBuf::from(t)
        }
    }

    /// Tambah unduhan video/audio (diproses yt-dlp). Nama berkas = judul + ekstensi.
    pub fn add_media(
        &self,
        url: String,
        title: String,
        dir: String,
        category: String,
        kind: String,
        quality: u32,
        referer: Option<String>,
        cookies: Option<String>,
        overwrite: bool,
    ) -> String {
        let wanted = Self::media_name(&title, &kind);
        let name = if overwrite {
            self.drop_same(&dir, &wanted);
            wanted
        } else {
            self.unique_name(&dir, &wanted)
        };
        let id = uuid::Uuid::new_v4().to_string();
        let dl = Download {
            id: id.clone(),
            url,
            filename: name,
            dir,
            category,
            size: 0,
            downloaded: 0,
            status: "queued".into(),
            resumable: true,
            segments: Vec::new(),
            referer,
            cookies,
            created_at: now(),
            finished_at: None,
            error: None,
            speed: 0.0,
            tmp: None,
            media: Some(MediaSpec { kind, quality }),
            overwrite,
        };
        self.map.lock().unwrap().insert(
            id.clone(),
            Entry {
                dl,
                ctrl: Arc::new(AtomicU8::new(PAUSE)),
                last: 0,
            },
        );
        self.persist();
        self.emit_list();
        id
    }

    pub fn throttle_delay(&self, n: usize) -> Duration {
        let (on, kbps) = {
            let s = self.settings.lock().unwrap();
            (s.speed_limit, s.speed_kbps)
        };
        if !on || kbps == 0 {
            return Duration::ZERO;
        }
        let rate = (kbps * 1024) as f64;
        let cost = Duration::from_secs_f64(n as f64 / rate);
        let now = std::time::Instant::now();
        let mut slot = self.slot.lock().unwrap();
        let start = if *slot > now { *slot } else { now };
        *slot = start + cost;
        start.saturating_duration_since(now)
    }

    pub fn list(&self) -> Vec<Download> {
        let m = self.map.lock().unwrap();
        let mut v: Vec<Download> = m.values().map(|e| e.dl.clone()).collect();
        v.sort_by(|a, b| b.created_at.cmp(&a.created_at));
        v
    }

    pub fn get(&self, id: &str) -> Option<Download> {
        self.map.lock().unwrap().get(id).map(|e| e.dl.clone())
    }

    pub fn persist(&self) {
        let list = self.list();
        if let Ok(bytes) = serde_json::to_vec_pretty(&list) {
            let tmp = self.data_dir.join("downloads.json.tmp");
            if std::fs::write(&tmp, bytes).is_ok() {
                let _ = std::fs::rename(&tmp, self.data_dir.join("downloads.json"));
            }
        }
    }

    pub fn save_settings(&self, s: Settings) {
        if let Ok(bytes) = serde_json::to_vec_pretty(&s) {
            let _ = std::fs::write(self.data_dir.join("settings.json"), bytes);
        }
        *self.settings.lock().unwrap() = s;
    }

    pub fn emit_list(&self) {
        self.host.downloads_changed(self.list());
    }

    /// Nama file untuk unduhan biasa: nama yang diketik pengguna, atau nama dari server bila kosong.
    pub fn file_name_for(filename: &str, info: &ProbeInfo) -> String {
        let name = sanitize(filename);
        if name.is_empty() {
            info.filename.clone()
        } else {
            name
        }
    }

    /// Nama file unduhan video/audio: judul + ekstensi (mp4 | mp3).
    pub fn media_name(title: &str, kind: &str) -> String {
        let mut base = sanitize(title);
        if base.is_empty() {
            base = "video".to_string();
        }
        format!("{}.{}", base, if kind == "mp3" { "mp3" } else { "mp4" })
    }

    /// Cek apakah `name` di `dir` sudah ada (di disk atau di daftar unduhan). `None` = aman dipakai.
    pub fn check_conflict(&self, dir: &str, name: &str) -> Option<Conflict> {
        let on_disk = Path::new(dir).join(name).exists();
        let in_list = {
            let m = self.map.lock().unwrap();
            m.values()
                .any(|e| e.dl.dir.eq_ignore_ascii_case(dir) && e.dl.filename.eq_ignore_ascii_case(name))
        };
        if !on_disk && !in_list {
            return None;
        }
        Some(Conflict { on_disk, in_list, alt: self.unique_name(dir, name) })
    }

    /// Mode "Timpa": buang entri lama dengan nama + folder yang sama dari daftar (file di disk tidak
    /// dihapus di sini; ia ditimpa saat unduhan baru berjalan/selesai).
    fn drop_same(&self, dir: &str, name: &str) {
        let removed: Vec<Entry> = {
            let mut m = self.map.lock().unwrap();
            let ids: Vec<String> = m
                .values()
                .filter(|e| e.dl.dir.eq_ignore_ascii_case(dir) && e.dl.filename.eq_ignore_ascii_case(name))
                .map(|e| e.dl.id.clone())
                .collect();
            ids.iter().filter_map(|i| m.remove(i)).collect()
        };
        for e in removed {
            e.ctrl.store(CANCEL, Ordering::SeqCst);
            if let Some(t) = &e.dl.tmp {
                let _ = std::fs::remove_file(t);
            }
            if e.dl.media.is_some() {
                crate::media::cleanup(&self.temp_dir(), &e.dl.id);
            }
        }
    }

    pub(crate) fn unique_name(&self, dir: &str, name: &str) -> String {
        let (stem, ext) = match name.rfind('.') {
            Some(i) if i > 0 => (&name[..i], &name[i..]),
            _ => (name, ""),
        };
        let m = self.map.lock().unwrap();
        let mut cand = name.to_string();
        let mut n = 1;
        loop {
            let taken = Path::new(dir).join(&cand).exists()
                || m.values()
                    .any(|e| e.dl.dir == dir && e.dl.filename == cand);
            if !taken {
                return cand;
            }
            cand = format!("{} ({}){}", stem, n, ext);
            n += 1;
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn add(
        &self,
        url: String,
        filename: String,
        dir: String,
        category: String,
        info: &ProbeInfo,
        referer: Option<String>,
        cookies: Option<String>,
        overwrite: bool,
    ) -> String {
        let name = Self::file_name_for(&filename, info);
        let name = if overwrite {
            self.drop_same(&dir, &name);
            name
        } else {
            self.unique_name(&dir, &name)
        };
        let id = uuid::Uuid::new_v4().to_string();
        let conns = self.settings.lock().unwrap().connections;
        let dl = Download {
            id: id.clone(),
            url,
            filename: name,
            dir,
            category,
            size: info.size,
            downloaded: 0,
            status: "queued".into(),
            resumable: info.resumable,
            segments: make_segments(info.size, info.resumable, conns),
            referer,
            cookies,
            created_at: now(),
            finished_at: None,
            error: None,
            speed: 0.0,
            tmp: None,
            media: None,
            overwrite,
        };
        self.map.lock().unwrap().insert(
            id.clone(),
            Entry {
                dl,
                ctrl: Arc::new(AtomicU8::new(PAUSE)),
                last: 0,
            },
        );
        self.persist();
        self.emit_list();
        id
    }

    pub fn pause(&self, id: &str) {
        {
            let mut m = self.map.lock().unwrap();
            if let Some(e) = m.get_mut(id) {
                if e.dl.status == "running" {
                    e.ctrl.store(PAUSE, Ordering::SeqCst);
                    e.dl.status = "paused".into();
                    e.dl.speed = 0.0;
                }
            }
        }
        self.persist();
        self.emit_list();
    }

    pub fn pause_all(&self) {
        {
            let mut m = self.map.lock().unwrap();
            for e in m.values_mut() {
                if e.dl.status == "running" {
                    e.ctrl.store(PAUSE, Ordering::SeqCst);
                    e.dl.status = "paused".into();
                    e.dl.speed = 0.0;
                }
            }
        }
        self.persist();
        self.emit_list();
    }

    pub async fn remove(&self, id: &str, delete_file: bool) {
        let entry = {
            let mut m = self.map.lock().unwrap();
            m.remove(id)
        };
        if let Some(e) = entry {
            e.ctrl.store(CANCEL, Ordering::SeqCst);
            if delete_file || e.dl.tmp.is_some() {
                tokio::time::sleep(Duration::from_millis(600)).await;
            }
            if delete_file {
                let _ = tokio::fs::remove_file(Path::new(&e.dl.dir).join(&e.dl.filename)).await;
            }
            // sisa file sementara (unduhan belum selesai) selalu dibersihkan
            if let Some(t) = &e.dl.tmp {
                let _ = tokio::fs::remove_file(t).await;
            }
            if e.dl.media.is_some() {
                crate::media::cleanup(&self.temp_dir(), id);
            }
        }
        self.persist();
        self.emit_list();
    }

    fn set_done(&self, id: &str, idx: usize, done: u64, resumable: bool) {
        let mut m = self.map.lock().unwrap();
        if let Some(e) = m.get_mut(id) {
            if let Some(s) = e.dl.segments.get_mut(idx) {
                if resumable {
                    let len = s.end - s.start + 1;
                    let v = done.min(len);
                    if v > s.done {
                        s.done = v;
                    }
                } else {
                    s.done = done;
                }
            }
            e.dl.downloaded = e.dl.segments.iter().map(|s| s.done).sum();
        }
    }
}

// ---------- kontrol unduhan ----------

pub fn start(core: &Arc<Core>, id: &str) {
    let ctrl = Arc::new(AtomicU8::new(RUN));
    {
        let mut m = core.map.lock().unwrap();
        match m.get_mut(id) {
            Some(e) => {
                if e.dl.status == "running" || e.dl.status == "done" {
                    return;
                }
                e.ctrl.store(PAUSE, Ordering::SeqCst);
                e.ctrl = ctrl.clone();
                e.dl.status = "running".into();
                e.dl.error = None;
                e.last = e.dl.downloaded;
            }
            None => return,
        }
    }
    core.emit_list();
    let c = core.clone();
    let i = id.to_string();
    crate::host::spawn(async move {
        run_download(c, i, ctrl).await;
    });
}

/// Unduh ulang dari awal (progres dibuang, file lama ditimpa saat selesai).
pub fn redownload(core: &Arc<Core>, id: &str) -> Result<(), String> {
    let conns = core.settings.lock().unwrap().connections;
    {
        let mut m = core.map.lock().unwrap();
        let e = m.get_mut(id).ok_or("Unduhan tidak ditemukan.")?;
        if e.dl.status == "running" {
            return Err("Unduhan sedang berjalan.".to_string());
        }
        if let Some(t) = &e.dl.tmp {
            let _ = std::fs::remove_file(t);
        }
        if e.dl.media.is_some() {
            crate::media::cleanup(&core.temp_dir(), id);
            e.dl.segments = Vec::new();
            e.dl.size = 0;
        } else {
            e.dl.segments = make_segments(e.dl.size, e.dl.resumable, conns);
        }
        e.dl.downloaded = 0;
        e.dl.tmp = None;
        e.dl.error = None;
        e.dl.finished_at = None;
        e.dl.speed = 0.0;
        e.dl.status = "queued".into();
        e.last = 0;
    }
    core.persist();
    start(core, id);
    Ok(())
}

pub fn resume_all(core: &Arc<Core>) {
    let ids: Vec<String> = {
        let m = core.map.lock().unwrap();
        m.values()
            .filter(|e| matches!(e.dl.status.as_str(), "paused" | "queued" | "error"))
            .map(|e| e.dl.id.clone())
            .collect()
    };
    for id in ids {
        start(core, &id);
    }
}

pub(crate) fn mark_error(core: &Arc<Core>, id: &str, ctrl: &Arc<AtomicU8>, msg: String) {
    {
        let mut m = core.map.lock().unwrap();
        if let Some(e) = m.get_mut(id) {
            if Arc::ptr_eq(&e.ctrl, ctrl) && e.dl.status == "running" {
                e.dl.status = "error".into();
                e.dl.error = Some(msg);
                e.dl.speed = 0.0;
            }
        }
    }
    core.persist();
    core.emit_list();
}

pub(crate) fn mark_done(core: &Arc<Core>, id: &str, ctrl: &Arc<AtomicU8>) {
    let ok = {
        let mut m = core.map.lock().unwrap();
        match m.get_mut(id) {
            Some(e) if Arc::ptr_eq(&e.ctrl, ctrl) && e.dl.status == "running" => {
                if e.dl.size == 0 {
                    e.dl.size = e.dl.downloaded;
                }
                e.dl.downloaded = e.dl.size;
                e.dl.status = "done".into();
                e.dl.speed = 0.0;
                e.dl.finished_at = Some(now());
                true
            }
            _ => false,
        }
    };
    if ok {
        core.persist();
        core.emit_list();
        core.host.download_done(id);
    }
}

/// Berkas tempat data ditulis: folder sementara jika dipakai, kalau tidak langsung folder tujuan.
fn work_path(d: &Download) -> PathBuf {
    match &d.tmp {
        Some(t) => PathBuf::from(t),
        None => PathBuf::from(&d.dir).join(&d.filename),
    }
}

/// Pindahkan berkas dari folder sementara ke folder tujuan setelah semua segmen selesai.
pub(crate) async fn finalize(core: &Arc<Core>, id: &str) -> Result<(), String> {
    let d = match core.get(id) {
        Some(d) => d,
        None => return Ok(()),
    };
    let tmp = match &d.tmp {
        Some(t) => PathBuf::from(t),
        None => return Ok(()),
    };
    let dest = PathBuf::from(&d.dir).join(&d.filename);
    let _ = tokio::fs::create_dir_all(&d.dir).await;
    if tokio::fs::rename(&tmp, &dest).await.is_err() {
        tokio::fs::copy(&tmp, &dest)
            .await
            .map_err(|e| format!("Gagal memindahkan berkas dari folder sementara: {}", e))?;
        let _ = tokio::fs::remove_file(&tmp).await;
    }
    let mut m = core.map.lock().unwrap();
    if let Some(e) = m.get_mut(id) {
        e.dl.tmp = None;
    }
    Ok(())
}

/// Tunggu `d` dalam potongan pendek supaya jeda/batal tetap responsif.
async fn wait_slice(ctrl: &Arc<AtomicU8>, d: Duration) {
    let mut left = d;
    while left > Duration::ZERO {
        if ctrl.load(Ordering::SeqCst) != RUN {
            return;
        }
        let step = std::cmp::min(left, Duration::from_millis(200));
        tokio::time::sleep(step).await;
        left -= step;
    }
}

async fn run_download(core: Arc<Core>, id: String, ctrl: Arc<AtomicU8>) {
    // unduhan video/audio diproses oleh yt-dlp
    if core.get(&id).map(|d| d.media.is_some()).unwrap_or(false) {
        crate::media::run(core, id, ctrl).await;
        return;
    }
    // Pilih folder sementara hanya untuk unduhan yang belum punya progres.
    let temp_dir = {
        let t = core.settings.lock().unwrap().temp_dir.trim().to_string();
        if t.is_empty() {
            default_temp_dir()
        } else {
            PathBuf::from(t)
        }
    };
    {
        let mut m = core.map.lock().unwrap();
        if let Some(e) = m.get_mut(&id) {
            if e.dl.tmp.is_none() && !e.dl.segments.iter().any(|s| s.done > 0) {
                e.dl.tmp = Some(temp_dir.join(format!("{}.part", id)).to_string_lossy().to_string());
            }
        }
    }
    let snap = match core.get(&id) {
        Some(d) => d,
        None => return,
    };
    let path = work_path(&snap);

    if let Some(parent) = path.parent() {
        if let Err(e) = tokio::fs::create_dir_all(parent).await {
            mark_error(&core, &id, &ctrl, format!("Folder sementara tidak bisa dibuat: {}", e));
            return;
        }
    }
    if let Err(e) = tokio::fs::create_dir_all(&snap.dir).await {
        mark_error(&core, &id, &ctrl, format!("Folder tujuan tidak bisa dibuat: {}", e));
        return;
    }

    // Berkas hilang tapi progres tercatat, atau server tidak bisa resume: mulai dari nol.
    let any_done = snap.segments.iter().any(|s| s.done > 0);
    if !snap.resumable || (any_done && !path.exists()) {
        let mut m = core.map.lock().unwrap();
        if let Some(e) = m.get_mut(&id) {
            for s in e.dl.segments.iter_mut() {
                s.done = 0;
            }
            e.dl.downloaded = 0;
            e.last = 0;
        }
    }

    let prep = async {
        let f = tokio::fs::OpenOptions::new()
            .write(true)
            .create(true)
            .open(&path)
            .await?;
        if snap.resumable {
            if snap.size > 0 {
                let len = f.metadata().await?.len();
                if len != snap.size {
                    f.set_len(snap.size).await?;
                }
            }
        } else {
            f.set_len(0).await?;
        }
        Ok::<(), std::io::Error>(())
    };
    if let Err(e) = prep.await {
        mark_error(&core, &id, &ctrl, format!("Tidak bisa menyiapkan berkas: {}", e));
        return;
    }

    let n = {
        let m = core.map.lock().unwrap();
        m.get(&id).map(|e| e.dl.segments.len()).unwrap_or(0)
    };
    let mut handles = Vec::new();
    for idx in 0..n {
        let c = core.clone();
        let i = id.clone();
        let t = ctrl.clone();
        handles.push(crate::host::spawn(async move {
            run_segment(c, i, idx, t).await
        }));
    }
    let mut err: Option<String> = None;
    for h in handles {
        match h.await {
            Ok(Ok(())) => {}
            Ok(Err(e)) => {
                if err.is_none() {
                    err = Some(e);
                }
            }
            Err(e) => {
                if err.is_none() {
                    err = Some(e.to_string());
                }
            }
        }
    }

    if ctrl.load(Ordering::SeqCst) == CANCEL {
        return;
    }
    if let Some(e) = err {
        mark_error(&core, &id, &ctrl, e);
        return;
    }
    if ctrl.load(Ordering::SeqCst) != RUN {
        return; // dijeda
    }
    // Jangan pernah menandai selesai bila masih ada segmen yang belum lengkap (mencegah file rusak)
    let incomplete = core
        .get(&id)
        .map(|d| d.resumable && d.segments.iter().any(|s| s.done < s.end - s.start + 1))
        .unwrap_or(false);
    if incomplete {
        mark_error(&core, &id, &ctrl, "Unduhan belum lengkap. Tekan Lanjutkan untuk mengunduh bagian yang kurang.".to_string());
        return;
    }
    if let Err(e) = finalize(&core, &id).await {
        mark_error(&core, &id, &ctrl, e);
        return;
    }
    mark_done(&core, &id, &ctrl);
}

struct SegCtx {
    size: u64,
    url: String,
    path: PathBuf,
    start: u64,
    end: u64,
    done: u64,
    resumable: bool,
    referer: Option<String>,
    cookies: Option<String>,
}

fn seg_ctx(core: &Core, id: &str, idx: usize) -> Option<SegCtx> {
    let m = core.map.lock().unwrap();
    let e = m.get(id)?;
    let s = e.dl.segments.get(idx)?;
    Some(SegCtx {
        size: e.dl.size,
        url: e.dl.url.clone(),
        path: work_path(&e.dl),
        start: s.start,
        end: s.end,
        done: s.done,
        resumable: e.dl.resumable,
        referer: e.dl.referer.clone(),
        cookies: e.dl.cookies.clone(),
    })
}

async fn run_segment(
    core: Arc<Core>,
    id: String,
    idx: usize,
    ctrl: Arc<AtomicU8>,
) -> Result<(), String> {
    let mut attempt: u32 = 0;
    loop {
        if ctrl.load(Ordering::SeqCst) != RUN {
            return Ok(());
        }
        match segment_once(&core, &id, idx, &ctrl).await {
            Ok(()) => return Ok(()),
            Err(e) => {
                // diawali "!" = kesalahan yang tidak akan sembuh dengan mengulang (mis. file di server berubah)
                if let Some(msg) = e.strip_prefix('!') {
                    let _ = ctrl.compare_exchange(RUN, PAUSE, Ordering::SeqCst, Ordering::SeqCst);
                    return Err(msg.to_string());
                }
                attempt += 1;
                if attempt > 10 {
                    // hentikan segmen lain; run_download akan menandai error
                    let _ = ctrl.compare_exchange(RUN, PAUSE, Ordering::SeqCst, Ordering::SeqCst);
                    return Err(e);
                }
                let wait = std::cmp::min(2u64.pow(attempt.min(5)), 30);
                for _ in 0..(wait * 4) {
                    if ctrl.load(Ordering::SeqCst) != RUN {
                        return Ok(());
                    }
                    tokio::time::sleep(Duration::from_millis(250)).await;
                }
            }
        }
    }
}

/// Tulis sisa data di buffer ke disk, baru catat sebagai progres. Dengan begitu progres yang tersimpan
/// tidak pernah lebih besar dari data yang benar-benar ada di file (penyebab file rusak setelah jeda/lanjut).
async fn commit(
    core: &Core,
    id: &str,
    idx: usize,
    file: &mut tokio::fs::File,
    pos: u64,
    start: u64,
    resumable: bool,
) -> Result<(), String> {
    file.flush()
        .await
        .map_err(|e| format!("Gagal menyimpan berkas: {}", e))?;
    core.set_done(id, idx, pos - start, resumable);
    Ok(())
}

async fn segment_once(
    core: &Arc<Core>,
    id: &str,
    idx: usize,
    ctrl: &Arc<AtomicU8>,
) -> Result<(), String> {
    let c = seg_ctx(core, id, idx).ok_or_else(|| "Unduhan tidak ditemukan".to_string())?;
    let total = c.end.saturating_sub(c.start) + 1;
    if c.resumable && c.done >= total {
        return Ok(());
    }
    let from = if c.resumable { c.start + c.done } else { 0 };

    let mut req = core
        .client
        .get(&c.url)
        .header("Accept-Encoding", "identity");
    if c.resumable {
        req = req.header("Range", format!("bytes={}-{}", from, c.end));
    }
    if let Some(r) = &c.referer {
        req = req.header("Referer", r.as_str());
    }
    if let Some(k) = &c.cookies {
        req = req.header("Cookie", k.as_str());
    }

    // Menunggu jawaban server dibatasi 30 detik (sebelumnya tanpa batas: server yang menahan permintaan
    // membuat unduhan macet selamanya), dan tetap responsif terhadap jeda.
    let mut send = Box::pin(req.send());
    let mut waited = Duration::ZERO;
    let mut resp = loop {
        match tokio::time::timeout(Duration::from_millis(250), &mut send).await {
            Ok(r) => break r.map_err(|e| format!("Gagal terhubung: {}", e))?,
            Err(_) => {
                if ctrl.load(Ordering::SeqCst) != RUN {
                    return Ok(());
                }
                waited += Duration::from_millis(250);
                if waited >= Duration::from_secs(30) {
                    return Err("Server tidak merespons (30 detik)".into());
                }
            }
        }
    };
    let st = resp.status().as_u16();
    if c.resumable && st != 206 {
        return Err("Server tidak mendukung unduhan bersegmen".into());
    }
    if !(200..300).contains(&st) {
        return Err(format!("Server menjawab HTTP {}", st));
    }

    // Pastikan server benar-benar mengirim bagian yang diminta dari file yang sama.
    if c.resumable {
        if let Some(cr) = resp.headers().get("content-range").and_then(|v| v.to_str().ok()) {
            let rest = cr.trim().trim_start_matches("bytes").trim();
            let (range, tot) = rest.split_once('/').unwrap_or((rest, "*"));
            let rs = range.split('-').next().and_then(|x| x.trim().parse::<u64>().ok());
            if matches!(rs, Some(x) if x != from) {
                return Err("!Server mengirim bagian file yang salah. Hapus unduhan ini lalu unduh ulang.".into());
            }
            if let Ok(t) = tot.trim().parse::<u64>() {
                if c.size > 0 && t != c.size {
                    return Err("!Ukuran file di server berubah sejak unduhan dimulai. Hapus unduhan ini lalu unduh ulang.".into());
                }
            }
        }
    }

    let mut file = tokio::fs::OpenOptions::new()
        .write(true)
        .create(true)
        .open(&c.path)
        .await
        .map_err(|e| format!("Tidak bisa membuka berkas: {}", e))?;
    file.seek(SeekFrom::Start(from))
        .await
        .map_err(|e| format!("Gagal memposisikan berkas: {}", e))?;

    let mut pos = from;
    let mut unflushed: u64 = 0;
    let mut last_commit = std::time::Instant::now();
    let mut idle = Duration::ZERO;
    loop {
        if ctrl.load(Ordering::SeqCst) != RUN {
            commit(core, id, idx, &mut file, pos, c.start, c.resumable).await?;
            return Ok(());
        }
        // tunggu data per 500 ms agar jeda langsung terasa; macet total tetap dibatasi 30 detik
        let next = tokio::time::timeout(Duration::from_millis(500), resp.chunk()).await;
        match next {
            Err(_) => {
                idle += Duration::from_millis(500);
                if idle >= Duration::from_secs(30) {
                    let _ = commit(core, id, idx, &mut file, pos, c.start, c.resumable).await;
                    return Err("Koneksi macet (tidak ada data 30 detik)".into());
                }
            }
            Ok(Err(e)) => {
                let _ = commit(core, id, idx, &mut file, pos, c.start, c.resumable).await;
                return Err(format!("Koneksi terputus: {}", e));
            }
            Ok(Ok(None)) => break,
            Ok(Ok(Some(chunk))) => {
                idle = Duration::ZERO;
                let mut data: &[u8] = &chunk;
                if c.resumable {
                    let remain = c.end + 1 - pos;
                    if (data.len() as u64) > remain {
                        data = &data[..remain as usize];
                    }
                }
                if data.is_empty() {
                    break;
                }
                let wait = core.throttle_delay(data.len());
                if !wait.is_zero() {
                    wait_slice(ctrl, wait).await;
                    if ctrl.load(Ordering::SeqCst) != RUN {
                        commit(core, id, idx, &mut file, pos, c.start, c.resumable).await?;
                        return Ok(());
                    }
                }
                file.write_all(data)
                    .await
                    .map_err(|e| format!("Gagal menulis berkas: {}", e))?;
                pos += data.len() as u64;
                unflushed += data.len() as u64;
                if unflushed >= 256 * 1024 || last_commit.elapsed() >= Duration::from_millis(500) {
                    commit(core, id, idx, &mut file, pos, c.start, c.resumable).await?;
                    unflushed = 0;
                    last_commit = std::time::Instant::now();
                }
                if c.resumable && pos > c.end {
                    break;
                }
            }
        }
    }
    commit(core, id, idx, &mut file, pos, c.start, c.resumable).await?;

    if c.resumable {
        if pos <= c.end {
            return Err("Koneksi berakhir sebelum unduhan selesai".into());
        }
    } else {
        // server tanpa resume: ukuran akhir = byte yang diterima
        let mut m = core.map.lock().unwrap();
        if let Some(e) = m.get_mut(id) {
            e.dl.size = pos;
            if let Some(s) = e.dl.segments.get_mut(idx) {
                s.end = pos.saturating_sub(1);
                s.done = pos;
            }
            e.dl.downloaded = pos;
        }
    }
    Ok(())
}

/// Hitung kecepatan, kirim event ke UI, dan simpan status secara berkala.
pub fn spawn_ticker(core: Arc<Core>) {
    crate::host::spawn(async move {
        let mut n: u64 = 0;
        loop {
            tokio::time::sleep(Duration::from_millis(500)).await;
            n += 1;
            {
                let mut m = core.map.lock().unwrap();
                for e in m.values_mut() {
                    if e.dl.status == "running" {
                        let d = e.dl.downloaded.saturating_sub(e.last);
                        let inst = d as f64 * 2.0;
                        e.dl.speed = if e.dl.speed == 0.0 {
                            inst
                        } else {
                            e.dl.speed * 0.6 + inst * 0.4
                        };
                        e.last = e.dl.downloaded;
                    } else {
                        e.dl.speed = 0.0;
                    }
                }
            }
            core.emit_list();
            if n % 4 == 0 {
                core.persist();
            }
        }
    });
}
