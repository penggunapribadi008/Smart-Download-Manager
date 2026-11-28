//! Pembaruan otomatis: cek rilis di GitHub, unduh installer, lalu jalankan secara senyap.
//! Rilis dibaca dari `https://api.github.com/repos/<REPO>/releases` (termasuk pra-rilis) dan harus
//! punya aset `SmartDownloadManager-Setup.exe`. Repositori harus publik agar bisa dibaca aplikasi.

use crate::engine::Core;
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use tokio::io::AsyncWriteExt;

pub const REPO: &str = "penggunapribadi008/Smart-Download-Manager";
pub const ASSET: &str = "SmartDownloadManager-Setup.exe";

#[derive(Clone, Debug)]
pub struct Update {
    pub tag: String,
    /// teks versi untuk ditampilkan, mis. "1.5.1" atau "1.5.0 (build 13)"
    pub label: String,
    pub notes: String,
    pub url: String,
    pub size: u64,
    pub sha256: Option<String>,
}

/// (major, minor, patch, build). Build = angka dari tag `v1.5.0-build13`, 0 bila tidak ada.
type Ver = (u64, u64, u64, u64);

fn parse_ver(s: &str) -> Option<Ver> {
    let s = s.trim().trim_start_matches(|c: char| c == 'v' || c == 'V');
    let (main, rest) = match s.split_once('-') {
        Some((a, b)) => (a, b),
        None => (s, ""),
    };
    let mut it = main.split('.');
    let major = it.next()?.trim().parse::<u64>().ok()?;
    let minor = it.next().and_then(|x| x.trim().parse::<u64>().ok()).unwrap_or(0);
    let patch = it.next().and_then(|x| x.trim().parse::<u64>().ok()).unwrap_or(0);
    let build = rest
        .strip_prefix("build")
        .map(|b| b.chars().take_while(|c| c.is_ascii_digit()).collect::<String>())
        .and_then(|b| b.parse::<u64>().ok())
        .unwrap_or(0);
    Some((major, minor, patch, build))
}

/// Versi aplikasi yang sedang berjalan. Nomor build diisi GitHub Actions lewat env `SDM_BUILD` saat kompilasi.
pub fn current() -> Ver {
    let mut v = parse_ver(env!("CARGO_PKG_VERSION")).unwrap_or((0, 0, 0, 0));
    if let Some(b) = option_env!("SDM_BUILD").and_then(|b| b.trim().parse::<u64>().ok()) {
        v.3 = b;
    }
    v
}

fn label_of(v: Ver) -> String {
    if v.3 > 0 {
        format!("{}.{}.{} (build {})", v.0, v.1, v.2, v.3)
    } else {
        format!("{}.{}.{}", v.0, v.1, v.2)
    }
}

/// Ringkas catatan rilis (markdown) jadi beberapa baris teks biasa.
fn clean_notes(body: &str) -> String {
    let mut lines: Vec<String> = Vec::new();
    for l in body.lines() {
        let t = l.trim();
        if t.is_empty() || t.to_lowercase().contains("full changelog") {
            continue;
        }
        let t = t
            .trim_start_matches(|c: char| c == '#' || c == '*' || c == '-' || c == ' ')
            .replace("**", "")
            .replace('`', "");
        let t = t.trim().to_string();
        if t.is_empty() {
            continue;
        }
        lines.push(t);
        if lines.len() >= 6 {
            break;
        }
    }
    let mut out = lines.join("\n");
    if out.chars().count() > 420 {
        out = out.chars().take(420).collect::<String>() + "…";
    }
    out
}

/// Cari rilis terbaru di GitHub. `Ok(None)` = sudah versi terbaru.
pub async fn check(core: &Core) -> Result<Option<Update>, String> {
    let url = format!("https://api.github.com/repos/{}/releases?per_page=20", REPO);
    let resp = core
        .client
        .get(&url)
        .header("Accept", "application/vnd.github+json")
        .timeout(Duration::from_secs(20))
        .send()
        .await
        .map_err(|e| format!("Tidak bisa menghubungi GitHub: {}", e))?;
    let code = resp.status().as_u16();
    if code == 404 {
        return Err("Rilis tidak ditemukan. Repositori GitHub harus publik agar pembaruan otomatis bisa jalan.".to_string());
    }
    if !(200..300).contains(&code) {
        return Err(format!("GitHub menjawab HTTP {}. Coba lagi nanti.", code));
    }
    let bytes = resp.bytes().await.map_err(|e| format!("Jawaban GitHub terputus: {}", e))?;
    let v: serde_json::Value =
        serde_json::from_slice(&bytes).map_err(|_| "Jawaban GitHub tidak terbaca.".to_string())?;
    let list = v.as_array().ok_or_else(|| "Jawaban GitHub tidak dikenali.".to_string())?;

    let prefix = format!("https://github.com/{}/releases/download/", REPO);
    let mut best: Option<(Ver, Update)> = None;
    for r in list {
        if r.get("draft").and_then(|d| d.as_bool()).unwrap_or(false) {
            continue;
        }
        let tag = r.get("tag_name").and_then(|t| t.as_str()).unwrap_or("");
        let Some(ver) = parse_ver(tag) else { continue };
        let Some(assets) = r.get("assets").and_then(|a| a.as_array()) else { continue };
        let Some(a) = assets
            .iter()
            .find(|a| a.get("name").and_then(|n| n.as_str()) == Some(ASSET))
        else {
            continue;
        };
        let dl = a.get("browser_download_url").and_then(|u| u.as_str()).unwrap_or("");
        if !dl.starts_with(&prefix) {
            continue; // hanya terima unduhan dari repositori ini
        }
        let upd = Update {
            tag: tag.to_string(),
            label: label_of(ver),
            notes: clean_notes(r.get("body").and_then(|b| b.as_str()).unwrap_or("")),
            url: dl.to_string(),
            size: a.get("size").and_then(|s| s.as_u64()).unwrap_or(0),
            sha256: a
                .get("digest")
                .and_then(|d| d.as_str())
                .and_then(|d| d.strip_prefix("sha256:"))
                .map(|h| h.trim().to_lowercase())
                .filter(|h| h.len() == 64),
        };
        if best.as_ref().map(|(bv, _)| ver > *bv).unwrap_or(true) {
            best = Some((ver, upd));
        }
    }
    match best {
        Some((v, u)) if v > current() => Ok(Some(u)),
        _ => Ok(None),
    }
}

/// Unduh installer ke folder sementara Windows. `progress(diterima, total)` dipanggil berkala.
/// Bila GitHub menyertakan SHA-256 aset, hasil unduhan diperiksa dulu sebelum boleh dipasang.
pub async fn download(
    core: &Core,
    u: &Update,
    cancel: &AtomicBool,
    mut progress: impl FnMut(u64, u64) + Send,
) -> Result<PathBuf, String> {
    let dir = std::env::temp_dir().join("SmartDownloadManager-Update");
    tokio::fs::create_dir_all(&dir)
        .await
        .map_err(|e| format!("Folder sementara tidak bisa dibuat: {}", e))?;
    let safe: String = u
        .label
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '.' { c } else { '_' })
        .collect();
    let path = dir.join(format!("SmartDownloadManager-Setup-{}.exe", safe));
    let _ = tokio::fs::remove_file(&path).await;

    let mut resp = core
        .client
        .get(&u.url)
        .timeout(Duration::from_secs(900))
        .send()
        .await
        .map_err(|e| format!("Gagal mengunduh pembaruan: {}", e))?;
    let code = resp.status().as_u16();
    if !(200..300).contains(&code) {
        return Err(format!("Gagal mengunduh pembaruan (HTTP {}).", code));
    }
    let total = resp.content_length().filter(|n| *n > 0).unwrap_or(u.size);
    let mut file = tokio::fs::File::create(&path)
        .await
        .map_err(|e| format!("Tidak bisa menulis file pembaruan: {}", e))?;
    let mut hasher = Sha256::new();
    let mut got: u64 = 0;
    loop {
        if cancel.load(Ordering::SeqCst) {
            drop(file);
            let _ = tokio::fs::remove_file(&path).await;
            return Err("Dibatalkan.".to_string());
        }
        match resp.chunk().await {
            Ok(Some(b)) => {
                hasher.update(&b);
                if let Err(e) = file.write_all(&b).await {
                    drop(file);
                    let _ = tokio::fs::remove_file(&path).await;
                    return Err(format!("Tidak bisa menulis file pembaruan: {}", e));
                }
                got += b.len() as u64;
                progress(got, total);
            }
            Ok(None) => break,
            Err(e) => {
                drop(file);
                let _ = tokio::fs::remove_file(&path).await;
                return Err(format!("Unduhan pembaruan terputus: {}", e));
            }
        }
    }
    let _ = file.flush().await;
    drop(file);
    if u.size > 0 && got != u.size {
        let _ = tokio::fs::remove_file(&path).await;
        return Err("Ukuran file pembaruan tidak sesuai, unduhan dibatalkan.".to_string());
    }
    if let Some(want) = &u.sha256 {
        let have = format!("{:x}", hasher.finalize());
        if !have.eq_ignore_ascii_case(want) {
            let _ = tokio::fs::remove_file(&path).await;
            return Err("Pemeriksaan keamanan (SHA-256) gagal, file pembaruan tidak dipasang.".to_string());
        }
    }
    Ok(path)
}

/// Jalankan installer hasil unduhan secara senyap. Windows meminta izin administrator (UAC) sekali.
pub fn install(path: &Path) -> Result<(), String> {
    crate::sys::run_installer(path)
}
