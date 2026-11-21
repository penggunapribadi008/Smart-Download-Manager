//! Tag lagu untuk unduhan audio (MP3): cari artis, judul, album, dan sampul album,
//! lalu tanamkan ke berkas dengan ffmpeg. Sumber data: iTunes Search API (tanpa kunci).

use crate::media::MediaInfo;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;

#[derive(Default, Clone)]
pub struct Track {
    pub title: String,
    pub artist: String,
    pub album: String,
    pub year: String,
    pub genre: String,
    pub track_no: u32,
    pub cover_url: String,
    /// true bila cocok dengan katalog (sampul album asli); false bila hanya tebakan dari judul video
    pub matched: bool,
}

/// Hapus isi kurung ( ) [ ] 【 】 「 」 beserta kurungnya.
fn strip_brackets(s: &str) -> String {
    let mut out = String::new();
    let mut depth = 0i32;
    for ch in s.chars() {
        match ch {
            '(' | '[' | '{' | '【' | '「' | '（' => depth += 1,
            ')' | ']' | '}' | '】' | '」' | '）' => depth = (depth - 1).max(0),
            _ if depth == 0 => out.push(ch),
            _ => {}
        }
    }
    out
}

/// Potong judul pada kata-kata "sampah" khas judul video (official, lyrics, ft., dst).
fn cut_noise(s: &str) -> String {
    let lower = s.to_lowercase();
    let marks = [
        " official", " lyric", " mv", " m/v", " video", " audio", " visualizer", " ft.", " feat.", " ft ", " feat ",
        " | ", " hd", " 4k", " full ",
    ];
    let mut cut = s.len();
    for m in marks {
        if let Some(i) = lower.find(m) {
            if i > 0 && i < cut && s.is_char_boundary(i) {
                cut = i;
            }
        }
    }
    s[..cut].trim().trim_matches(|c: char| c == '-' || c == '–' || c == '—' || c == '"' || c == '\'').trim().to_string()
}

fn clean(s: &str) -> String {
    cut_noise(&strip_brackets(s))
}

fn norm(s: &str) -> String {
    s.chars().filter(|c| c.is_alphanumeric()).flat_map(|c| c.to_lowercase()).collect()
}

fn tokens(s: &str) -> Vec<String> {
    s.split(|c: char| !c.is_alphanumeric())
        .filter(|t| !t.is_empty())
        .map(|t| t.to_lowercase())
        .collect()
}

fn overlap(a: &str, b: &str) -> f32 {
    let (ta, tb) = (tokens(a), tokens(b));
    if ta.is_empty() || tb.is_empty() {
        return 0.0;
    }
    let common = ta.iter().filter(|t| tb.contains(t)).count() as f32;
    common / ta.len().max(tb.len()) as f32
}

/// Tebak (artis, judul) dari info video.
fn guess(info: &MediaInfo) -> (String, String) {
    if !info.artist.trim().is_empty() && !info.track.trim().is_empty() {
        return (info.artist.trim().to_string(), clean(&info.track));
    }
    let title = strip_brackets(&info.title);
    for sep in [" - ", " – ", " — ", " ~ "] {
        if let Some((a, b)) = title.split_once(sep) {
            let (a, b) = (a.trim(), cut_noise(b));
            if !a.is_empty() && !b.is_empty() {
                return (a.to_string(), b);
            }
        }
    }
    let mut up = info.uploader.trim().to_string();
    for suf in [" - Topic", "VEVO", "Official", " Official"] {
        if let Some(s) = up.strip_suffix(suf) {
            up = s.trim().to_string();
        }
    }
    (up, cut_noise(&title))
}

/// Cari lagu di katalog iTunes; hanya mengembalikan hasil yang cukup yakin cocok.
async fn search(client: &reqwest::Client, info: &MediaInfo, artist: &str, title: &str) -> Option<Track> {
    if title.is_empty() {
        return None;
    }
    let term = format!("{} {}", artist, title);
    let url = reqwest::Url::parse_with_params(
        "https://itunes.apple.com/search",
        &[("term", term.as_str()), ("media", "music"), ("entity", "song"), ("limit", "10")],
    )
    .ok()?;
    let resp = tokio::time::timeout(Duration::from_secs(10), client.get(url).send()).await.ok()?.ok()?;
    if !resp.status().is_success() {
        return None;
    }
    let body = tokio::time::timeout(Duration::from_secs(10), resp.bytes()).await.ok()?.ok()?;
    let v: serde_json::Value = serde_json::from_slice(&body).ok()?;
    let results = v.get("results")?.as_array()?;
    let whole = norm(&format!("{} {}", info.title, info.uploader));
    let s = |r: &serde_json::Value, k: &str| r.get(k).and_then(|x| x.as_str()).unwrap_or("").to_string();

    let mut best: Option<(f32, &serde_json::Value)> = None;
    for r in results {
        let (name, art) = (s(r, "trackName"), s(r, "artistName"));
        if name.is_empty() {
            continue;
        }
        let name_clean = clean(&name);
        let s_title = if !norm(&name_clean).is_empty() && norm(title).contains(&norm(&name_clean)) {
            1.0
        } else {
            overlap(title, &name_clean)
        };
        let s_artist = if !norm(&art).is_empty() && whole.contains(&norm(&art)) {
            1.0
        } else {
            overlap(artist, &art)
        };
        let mut score = 0.6 * s_title + 0.4 * s_artist;
        let ms = r.get("trackTimeMillis").and_then(|x| x.as_u64()).unwrap_or(0);
        if info.duration > 0 && ms > 0 && (info.duration as i64 - (ms / 1000) as i64).abs() > 25 {
            score *= 0.6;
        }
        if s_title >= 0.5 && score >= 0.6 && best.map(|b| score > b.0).unwrap_or(true) {
            best = Some((score, r));
        }
    }
    let (_, r) = best?;
    Some(Track {
        title: s(r, "trackName"),
        artist: s(r, "artistName"),
        album: s(r, "collectionName"),
        year: s(r, "releaseDate").chars().take(4).collect(),
        genre: s(r, "primaryGenreName"),
        track_no: r.get("trackNumber").and_then(|x| x.as_u64()).unwrap_or(0) as u32,
        cover_url: s(r, "artworkUrl100").replace("100x100bb", "1000x1000bb"),
        matched: true,
    })
}

/// Cari artis, judul, album, dan sampul untuk video ini.
pub async fn lookup(client: &reqwest::Client, info: &MediaInfo) -> Option<Track> {
    let (artist, title) = guess(info);
    if let Some(t) = search(client, info, &artist, &title).await {
        return Some(t);
    }
    // cadangan: pakai tebakan dari judul video + thumbnail (dipotong persegi)
    if title.is_empty() {
        return None;
    }
    Some(Track {
        title,
        artist,
        album: info.album.trim().to_string(),
        cover_url: info.thumbnail.clone(),
        ..Default::default()
    })
}

async fn fetch(client: &reqwest::Client, url: &str) -> Option<Vec<u8>> {
    if !(url.starts_with("http://") || url.starts_with("https://")) {
        return None;
    }
    let resp = tokio::time::timeout(Duration::from_secs(15), client.get(url).send()).await.ok()?.ok()?;
    if !resp.status().is_success() {
        return None;
    }
    let b = tokio::time::timeout(Duration::from_secs(20), resp.bytes()).await.ok()?.ok()?;
    if b.len() < 500 || b.len() > 12 * 1024 * 1024 {
        return None;
    }
    Some(b.to_vec())
}

/// Tanamkan tag dan sampul ke `audio` (MP3). Berkas asli diganti hanya bila ffmpeg berhasil.
pub async fn embed(
    client: &reqwest::Client,
    ffmpeg: &Path,
    temp: &Path,
    id: &str,
    audio: &Path,
    t: &Track,
) -> bool {
    let cover: Option<PathBuf> = match fetch(client, &t.cover_url).await {
        Some(bytes) => {
            let p = temp.join(format!("{}-cover.img", id));
            std::fs::write(&p, bytes).ok().map(|_| p)
        }
        None => None,
    };
    let out = temp.join(format!("{}-tag.mp3", id));
    let _ = std::fs::remove_file(&out);

    let mut cmd = tokio::process::Command::new(ffmpeg);
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    cmd.kill_on_drop(true);
    cmd.args(["-hide_banner", "-loglevel", "error", "-y", "-i"]).arg(audio);
    if let Some(c) = &cover {
        cmd.arg("-i").arg(c);
        cmd.args(["-map", "0:a", "-map", "1:v", "-c:a", "copy"]);
        if t.matched {
            cmd.args(["-c:v", "copy"]);
        } else {
            // sampul cadangan (thumbnail video 16:9): potong persegi di tengah
            cmd.args(["-vf", "crop='min(iw,ih)':'min(iw,ih)',scale=600:600", "-c:v", "mjpeg", "-q:v", "3"]);
        }
        cmd.args(["-metadata:s:v", "title=Album cover", "-metadata:s:v", "comment=Cover (front)"]);
    } else {
        cmd.args(["-map", "0:a", "-c:a", "copy"]);
    }
    cmd.args(["-id3v2_version", "3", "-write_id3v1", "1"]);
    let mut meta = |k: &str, v: &str| {
        if !v.trim().is_empty() {
            cmd.arg("-metadata").arg(format!("{}={}", k, v.trim()));
        }
    };
    meta("title", &t.title);
    meta("artist", &t.artist);
    meta("album_artist", &t.artist);
    meta("album", &t.album);
    meta("date", &t.year);
    meta("genre", &t.genre);
    if t.track_no > 0 {
        meta("track", &t.track_no.to_string());
    }
    cmd.arg(&out);
    cmd.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());

    let ok = match tokio::time::timeout(Duration::from_secs(60), cmd.status()).await {
        Ok(Ok(st)) => st.success(),
        _ => false,
    };
    let big_enough = std::fs::metadata(&out).map(|m| m.len() > 1024).unwrap_or(false);
    let done = ok && big_enough && std::fs::rename(&out, audio).is_ok();
    let _ = std::fs::remove_file(&out);
    if let Some(c) = cover {
        let _ = std::fs::remove_file(c);
    }
    done
}
