//! Dialog Unduhan baru, Progres/Selesai, Unduh video, dan Pengaturan. Semua dijalankan di thread UI.

use crate::engine::{self, Core, CustomCat, Download, NewReq, ProbeInfo};
use crate::host;
use crate::media;
use crate::sys;
use crate::update;
use crate::ui::{self, core, CatData, MediaDialog, NewDialog, ProgressDialog, SettingsDialog, ThemeCtl, CatPopup, CatNewDialog, UpdateDialog};
use slint::{ComponentHandle, ModelRc, Timer, TimerMode, VecModel};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

// =====================================================================
// Kategori (dasar + buatan pengguna, disimpan di settings.json)
// =====================================================================

pub struct Cat {
    pub key: String,
    pub label: String,
    pub icon: &'static str,
    pub custom: bool,
}

pub fn all_cats() -> Vec<Cat> {
    let mut v: Vec<Cat> = ui::BASE_CATS
        .iter()
        .map(|c| Cat { key: c.0.to_string(), label: c.1.to_string(), icon: c.2, custom: false })
        .collect();
    for c in core().settings.lock().unwrap().cats.iter() {
        v.push(Cat { key: format!("c:{}", c.n), label: c.n.clone(), icon: "folder", custom: true });
    }
    v
}

fn find_cat(key: &str) -> Cat {
    all_cats().into_iter().find(|c| c.key == key).unwrap_or_else(|| {
        if let Some(n) = key.strip_prefix("c:") {
            Cat { key: key.to_string(), label: n.to_string(), icon: "folder", custom: true }
        } else {
            Cat { key: "document".into(), label: "Document".into(), icon: "file", custom: false }
        }
    })
}

/// Kategori buatan pengguna yang cocok dengan ekstensi nama file.
fn cat_by_ext(filename: &str) -> Option<String> {
    let ext = filename.rsplit_once('.')?.1.to_lowercase();
    let g = core().settings.lock().unwrap();
    g.cats.iter().find(|c| c.e.iter().any(|e| *e == ext)).map(|c| format!("c:{}", c.n))
}

fn cat_dir(key: &str) -> Option<String> {
    let name = key.strip_prefix("c:")?;
    let g = core().settings.lock().unwrap();
    g.cats.iter().find(|c| c.n == name).map(|c| c.d.clone()).filter(|d| !d.is_empty())
}

fn norm_exts(s: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for p in s.split(|c: char| c == ',' || c == ';' || c.is_whitespace()) {
        let e: String = p.trim().trim_start_matches('.').to_lowercase();
        if !e.is_empty() && e.chars().all(|c| c.is_ascii_alphanumeric()) && !out.contains(&e) {
            out.push(e);
        }
    }
    out
}

fn add_custom_cat(name: &str, dir: &str, exts: &str) -> Option<String> {
    let name = name.trim();
    let bad = |c: char| "\\/:*?\"<>|".contains(c);
    if name.is_empty() || name.chars().count() > 24 || name.chars().any(bad) || name == "." || name == ".." {
        return None;
    }
    let lower = name.to_lowercase();
    if all_cats().iter().any(|c| c.label.to_lowercase() == lower) {
        return None;
    }
    let mut s = core().settings.lock().unwrap().clone();
    s.cats.push(CustomCat { n: name.to_string(), d: dir.trim().to_string(), e: norm_exts(exts) });
    core().save_settings(s);
    Some(format!("c:{}", name))
}

fn remove_custom_cat(key: &str) {
    let Some(name) = key.strip_prefix("c:") else { return };
    let mut s = core().settings.lock().unwrap().clone();
    s.cats.retain(|c| c.n != name);
    core().save_settings(s);
}

/// Tautan yang jelas-jelas berkas (installer, arsip, video langsung...), bukan halaman video.
fn looks_like_file(url: &str) -> bool {
    let path = reqwest::Url::parse(url).map(|u| u.path().to_string()).unwrap_or_default();
    let last = path.rsplit('/').next().unwrap_or("").to_ascii_lowercase();
    let ext = last.rsplit_once('.').map(|(_, e)| e.to_string()).unwrap_or_default();
    matches!(
        ext.as_str(),
        "exe" | "msi" | "msix" | "zip" | "rar" | "7z" | "gz" | "tgz" | "tar" | "bz2" | "xz" | "iso" | "dmg" | "pkg"
            | "deb" | "rpm" | "apk" | "appimage" | "pdf" | "mp4" | "mkv" | "webm" | "mp3" | "m4a" | "flac" | "wav"
    )
}

fn is_video_host(url: &str) -> bool {
    const HOSTS: [&str; 14] = [
        "youtube.com", "youtu.be", "vimeo.com", "dailymotion.com", "twitch.tv", "tiktok.com", "facebook.com",
        "fb.watch", "instagram.com", "twitter.com", "x.com", "soundcloud.com", "bilibili.com", "reddit.com",
    ];
    let h = ui::host_of(url).to_lowercase();
    HOSTS.iter().any(|d| h == *d || h.ends_with(&format!(".{}", d)))
}

/// Pilih folder lewat dialog native (rfd), hasilnya dikirim kembali ke thread UI.
fn pick_folder(title: &'static str, start: String, apply: impl FnOnce(String) + Send + 'static) {
    host::spawn_blocking(move || {
        let mut d = rfd::FileDialog::new().set_title(title);
        if !start.is_empty() && std::path::Path::new(&start).exists() {
            d = d.set_directory(&start);
        }
        if let Some(p) = d.pick_folder() {
            let s = p.to_string_lossy().to_string();
            let _ = slint::invoke_from_event_loop(move || apply(s));
        }
    });
}

// =====================================================================
// Ikon aplikasi: dibaca dari dalam berkas .exe (resource ikon PE), bukan dari web
// =====================================================================

type FavBuf = slint::SharedPixelBuffer<slint::Rgba8Pixel>;
type IconMap = HashMap<String, Option<Arc<crate::peicon::Rgba>>>;
static ICONS: std::sync::OnceLock<std::sync::Mutex<IconMap>> = std::sync::OnceLock::new();
static ICONS_SCALED: std::sync::OnceLock<std::sync::Mutex<HashMap<(String, u32), FavBuf>>> = std::sync::OnceLock::new();
static ICON_PENDING: std::sync::OnceLock<std::sync::Mutex<HashSet<String>>> = std::sync::OnceLock::new();

fn icons() -> &'static std::sync::Mutex<IconMap> {
    ICONS.get_or_init(|| std::sync::Mutex::new(HashMap::new()))
}

/// Ikon master (maks. 128 px) diperkecil ke `px` piksel fisik dengan Lanczos3 dan di-cache per ukuran.
/// Slint (renderer software) tidak membuat mipmap, jadi memperkecil gambar besar langsung ke 22-40 px
/// terlihat bergerigi; karena itu ikon disiapkan mendekati ukuran tampil (2x ukuran logis, aman untuk layar HiDPI).
fn icon_buf(url: &str, m: &crate::peicon::Rgba, px: u32) -> FavBuf {
    let cache = ICONS_SCALED.get_or_init(|| std::sync::Mutex::new(HashMap::new()));
    let key = (url.to_string(), px);
    if let Some(b) = cache.lock().unwrap().get(&key) {
        return b.clone();
    }
    let r = crate::peicon::resize_rgba(m, px);
    let b = FavBuf::clone_from_slice(&r.px, r.w, r.h);
    cache.lock().unwrap().insert(key, b.clone());
    b
}

fn icon_pending() -> &'static std::sync::Mutex<HashSet<String>> {
    ICON_PENDING.get_or_init(|| std::sync::Mutex::new(HashSet::new()))
}

fn is_exe(name: &str) -> bool {
    name.to_ascii_lowercase().ends_with(".exe")
}

/// Ambil ikon .exe (kunci cache = URL). Dari berkas lokal bila `local` diisi, selain itu lewat HTTP Range.
async fn icon_fetch(
    c: Arc<Core>,
    url: String,
    referer: Option<String>,
    cookies: Option<String>,
    local: Option<std::path::PathBuf>,
) -> Option<Arc<crate::peicon::Rgba>> {
    if let Some(v) = icons().lock().unwrap().get(&url) {
        return v.clone();
    }
    let r = match &local {
        Some(p) => crate::peicon::app_icon_file(p).await,
        None => crate::peicon::app_icon(&c.client, &url, referer.as_deref(), cookies.as_deref()).await,
    };
    let buf = r.map(Arc::new);
    icons().lock().unwrap().insert(url.clone(), buf.clone());
    icon_pending().lock().unwrap().remove(&url);
    buf
}

/// Ikon aplikasi default untuk ekstensi `name` (di-cache per ekstensi selama aplikasi berjalan).
pub(crate) fn assoc_image(name: &str, px: u32) -> Option<slint::Image> {
    let ext = ui::assoc_ext(name)?;
    let key = format!("assoc:{}", ext);
    let cached = icons().lock().unwrap().get(&key).cloned();
    let m = match cached {
        Some(v) => v,
        None => {
            let v = crate::sys::assoc_icon(&ext).map(Arc::new);
            icons().lock().unwrap().insert(key.clone(), v.clone());
            v
        }
    };
    m.map(|m| slint::Image::from_rgba8(icon_buf(&key, &m, px * 2)))
}

/// Ikon aplikasi dari cache; bila belum ada, diambil di latar belakang lalu daftar disegarkan.
/// `px` = ukuran tampil logis; ikon disiapkan 2x-nya agar tajam di layar HiDPI.
pub(crate) fn exe_icon(d: &Download, px: u32) -> Option<slint::Image> {
    // selain .exe: ikon aplikasi default pengguna untuk jenis itu (WinRAR, pemutar video/audio, dst);
    // bila tidak ada (default-nya Explorer / belum ada), None -> ikon bawaan berwarna
    if !is_exe(&d.filename) {
        return assoc_image(&d.filename, px);
    }
    let cached = icons().lock().unwrap().get(&d.url).cloned();
    match cached {
        Some(Some(m)) => Some(slint::Image::from_rgba8(icon_buf(&d.url, &m, px * 2))),
        Some(None) => None,
        None => {
            if icon_pending().lock().unwrap().insert(d.url.clone()) {
                let local = (d.status == "done")
                    .then(|| std::path::Path::new(&d.dir).join(&d.filename))
                    .filter(|p| p.exists());
                let (url, referer, cookies, c) = (d.url.clone(), d.referer.clone(), d.cookies.clone(), core().clone());
                host::spawn(async move {
                    if icon_fetch(c, url, referer, cookies, local).await.is_some() {
                        let _ = slint::invoke_from_event_loop(ui::refresh_main);
                    }
                });
            }
            None
        }
    }
}

// =====================================================================
// Dialog Unduhan baru
// =====================================================================

struct NewState {
    win: NewDialog,
    info: Option<ProbeInfo>,
    category: String,
    manual_cat: bool,
    manual_dir: bool,
    manual_name: bool,
    referer: Option<String>,
    cookies: Option<String>,
    gen: u64,
    timer: Timer,
    del_cat: Option<String>,
}

thread_local! {
    static NEW: RefCell<Option<NewState>> = RefCell::new(None);
    /// "Mulai unduh" (true) atau "Tambahkan ke antrian" (false) yang tertunda sambil menunggu jawaban file ganda
    static DUP_N: std::cell::Cell<bool> = std::cell::Cell::new(true);
    static DUP_M: std::cell::Cell<bool> = std::cell::Cell::new(true);
}

/// Kalimat penjelasan untuk dialog "File sudah ada".
fn dup_where(cf: &engine::Conflict) -> &'static str {
    match (cf.on_disk, cf.in_list) {
        (true, true) => "File ini sudah ada di folder tujuan dan di daftar unduhan.",
        (true, false) => "File dengan nama ini sudah ada di folder tujuan.",
        _ => "Unduhan dengan nama ini sudah ada di daftar.",
    }
}

fn nwin() -> Option<NewDialog> {
    NEW.with(|n| n.borrow().as_ref().map(|s| s.win.clone_strong()))
}

fn nst<R>(f: impl FnOnce(&mut NewState) -> R) -> Option<R> {
    NEW.with(|n| n.borrow_mut().as_mut().map(f))
}

fn hint(text: &str, bad: bool) {
    if let Some(w) = nwin() {
        w.set_hint(text.into());
        w.set_hint_bad(bad);
    }
}

fn paint_cat() {
    let (Some(win), Some(cur)) = (nwin(), nst(|s| s.category.clone())) else { return };
    let c = find_cat(&cur);
    win.set_cat_icon(c.icon.into());
    win.set_cat_label(c.label.into());
    let rows: Vec<CatData> = all_cats()
        .into_iter()
        .map(|x| CatData {
            on: x.key == cur,
            key: x.key.into(),
            label: x.label.into(),
            icon: x.icon.into(),
            custom: x.custom,
        })
        .collect();
    win.set_cats(ModelRc::new(VecModel::from(rows)));
}

fn paint_meta() {
    let Some(win) = nwin() else { return };
    // teks ukuran / "koneksi paralel" di bawah form sudah dihapus; ukuran tampil di kartu kanan
    win.set_meta("".into());
    paint_type(&win);
}

/// Kartu jenis file di kanan dialog: ikon sesuai ekstensi, "EXE" (tanpa titik), dan ukuran.
fn paint_type(win: &NewDialog) {
    let name = win.get_filename().to_string();
    let (icon, tint) = ui::file_type(&name);
    win.set_type_icon(icon.into());
    win.set_type_tint(tint);
    // bukan .exe (ikon .exe diatur dari isi berkas): pakai ikon aplikasi default untuk jenis ini
    if !is_exe(&name) {
        match assoc_image(&name, 48) {
            Some(img) => {
                win.set_fav(img);
                win.set_has_fav(true);
            }
            None => win.set_has_fav(false),
        }
    }
    let ext = name.rsplit_once('.').map(|(_, e)| e.to_uppercase()).filter(|e| !e.is_empty() && e.len() <= 8);
    win.set_ext_text(match ext {
        Some(e) => e,
        None => if name.is_empty() { String::new() } else { "FILE".to_string() },
    }
    .into());
    let size = match nst(|s| s.info.clone()).flatten() {
        Some(i) if i.size > 0 => ui::fmt_size(i.size),
        Some(_) => "Ukuran tidak diketahui".to_string(),
        None => String::new(),
    };
    win.set_size_text(size.into());
}

fn update_ready() {
    let Some(win) = nwin() else { return };
    let has_info = nst(|s| s.info.is_some()).unwrap_or(false);
    let ok = has_info && !win.get_filename().trim().is_empty() && !win.get_dir().trim().is_empty();
    win.set_ready(ok);
}

fn set_category(k: &str, auto: bool) {
    nst(|s| {
        s.category = k.to_string();
        if !auto {
            s.manual_cat = true;
        }
    });
    paint_cat();
    if nst(|s| !s.manual_dir).unwrap_or(false) {
        let dir = cat_dir(k).unwrap_or_else(|| engine::default_dir(k));
        if let Some(w) = nwin() {
            w.set_dir(dir.into());
        }
    }
    update_ready();
}

fn schedule_check() {
    nst(|s| s.timer.start(TimerMode::SingleShot, Duration::from_millis(500), check));
}

fn check() {
    let Some(win) = nwin() else { return };
    let url = win.get_url().trim().to_string();
    let gen = nst(|s| {
        s.gen += 1;
        s.gen
    })
    .unwrap_or(0);
    if !(url.starts_with("http://") || url.starts_with("https://")) {
        win.set_video_offer(false);
        win.set_has_fav(false);
        nst(|s| s.info = None);
        hint(if url.is_empty() { "" } else { "Tempel tautan http atau https" }, !url.is_empty());
        paint_meta();
        update_ready();
        return;
    }
    // situs video: tawarkan unduh video, tetapi tautan ke berkas langsung (mis. installer di tiktok.com)
    // tetap diperiksa sebagai unduhan biasa
    let vh = is_video_host(&url) && !looks_like_file(&url);
    win.set_video_offer(vh);
    hint("Memeriksa tautan…", false);
    let (referer, cookies) = nst(|s| (s.referer.clone(), s.cookies.clone())).unwrap_or_default();
    win.set_has_fav(false);
    let weak = win.as_weak();
    let c = core().clone();
    host::spawn(async move {
        let r = engine::probe(&c.client, &url, referer.as_deref(), cookies.as_deref()).await;
        let exe = matches!(&r, Ok(i) if is_exe(&i.filename));
        let _ = weak.upgrade_in_event_loop(move |_| apply_probe(gen, r, vh));
        if exe {
            // ikon aplikasi yang diunduh (dibaca dari header/resource .exe lewat Range)
            let b = icon_fetch(c, url.clone(), referer, cookies, None).await;
            let _ = weak.upgrade_in_event_loop(move |w| {
                if nst(|s| s.gen) == Some(gen) {
                    if let Some(b) = b {
                        w.set_fav(slint::Image::from_rgba8(icon_buf(&url, &b, 96)));
                        w.set_has_fav(true);
                    }
                }
            });
        }
    });
}

fn apply_probe(gen: u64, r: Result<ProbeInfo, String>, vh: bool) {
    if nst(|s| s.gen) != Some(gen) {
        return; // hasil kedaluwarsa: URL sudah berubah
    }
    let Some(win) = nwin() else { return };
    // situs video yang menjawab halaman web (atau gagal): pakai tawaran unduh video, bukan galat
    let r = match r {
        Ok(info) if vh && info.html => Err(String::new()),
        Err(_) if vh => Err(String::new()),
        other => other,
    };
    if vh && matches!(&r, Err(e) if e.is_empty()) {
        nst(|s| s.info = None);
        hint("Tautan video terdeteksi.", false);
        paint_meta();
        update_ready();
        return;
    }
    if vh {
        // ternyata berkas biasa: sembunyikan tawaran video
        win.set_video_offer(false);
    }
    match r {
        Ok(info) => {
            let (manual_name, manual_cat) = nst(|s| (s.manual_name, s.manual_cat)).unwrap_or((false, false));
            let fname = info.filename.clone();
            let cat = info.category.clone();
            nst(|s| s.info = Some(info));
            if !manual_name {
                win.set_filename(fname.clone().into());
            }
            if !manual_cat {
                let k = cat_by_ext(&win.get_filename()).unwrap_or(cat);
                set_category(&k, true);
            } else {
                paint_cat();
            }
            hint("", false);
        }
        Err(e) => {
            nst(|s| s.info = None);
            hint(&e, true);
        }
    }
    paint_meta();
    update_ready();
}

fn apply_req(r: NewReq) {
    let Some(win) = nwin() else { return };
    win.set_url(r.url.clone().into());
    let name = r.filename.clone().filter(|n| !n.trim().is_empty());
    nst(|s| {
        s.referer = r.referer.clone();
        s.cookies = r.cookies.clone();
        s.manual_name = name.is_some();
    });
    if let Some(n) = name {
        win.set_filename(n.into());
    }
    check();
}

fn close_new() {
    hide_cat_popup();
    close_cat_new();
    if let Some(w) = nwin() {
        let _ = w.hide();
    }
    let _ = slint::invoke_from_event_loop(|| NEW.with(|n| *n.borrow_mut() = None));
}

fn submit(start: bool) {
    submit_inner(start, None);
}

/// `choice`: None = belum ditanya; Some(true) = timpa; Some(false) = buat nama lain.
fn submit_inner(start: bool, choice: Option<bool>) {
    let Some(win) = nwin() else { return };
    let Some((Some(info), category, referer, cookies)) =
        nst(|s| (s.info.clone(), s.category.clone(), s.referer.clone(), s.cookies.clone()))
    else {
        return;
    };
    let url = win.get_url().trim().to_string();
    let name = win.get_filename().trim().to_string();
    let dir = win.get_dir().trim().to_string();
    if name.is_empty() || dir.is_empty() {
        return;
    }
    let overwrite = match choice {
        Some(o) => o,
        None => {
            let fname = Core::file_name_for(&name, &info);
            if let Some(cf) = core().check_conflict(&dir, &fname) {
                // file ganda: tanya dulu (Lewati / Timpa / Buat nama lain)
                DUP_N.with(|d| d.set(start));
                win.set_dup_name(fname.into());
                win.set_dup_alt(cf.alt.clone().into());
                win.set_dup_where(dup_where(&cf).into());
                win.set_dup_open(true);
                return;
            }
            false
        }
    };
    let id = core().add(url, name, dir, category, &info, referer, cookies, overwrite);
    close_new();
    if start {
        // dialog progres dibuat lebih dulu supaya unduhan yang selesai sangat cepat tidak membuka dialog "selesai" ganda
        open_progress(&id);
        engine::start(core(), &id);
    }
}

fn create_new() {
    let Ok(win) = NewDialog::new() else { return };
    win.global::<ThemeCtl>().set_mode(ui::theme_mode());
    paint_defaults(&win);

    win.on_url_edited(|_| schedule_check());
    win.on_url_submitted(|| {
        nst(|s| s.timer.stop());
        check();
    });
    win.on_name_edited(|_| {
        nst(|s| s.manual_name = true);
        paint_meta();
        update_ready();
    });
    win.on_dir_edited(|_| {
        nst(|s| s.manual_dir = true);
        update_ready();
    });
    win.on_pick_folder(|| {
        let start = nwin().map(|w| w.get_dir().to_string()).unwrap_or_default();
        pick_folder("Pilih folder penyimpanan", start, |p| {
            if let Some(w) = nwin() {
                w.set_dir(p.into());
            }
            nst(|s| s.manual_dir = true);
            update_ready();
        });
    });
    win.on_copy_url(|| {
        if let Some(w) = nwin() {
            copy_text(&w.get_url());
        }
    });
    win.on_cat_pop(open_cat_popup);
    win.on_cm_new(open_cat_new);
    win.on_dlg_confirm(|| {
        let Some(w) = nwin() else { return };
        if w.get_dlg_has_cancel() {
            if let Some(k) = nst(|s| s.del_cat.take()).flatten() {
                remove_custom_cat(&k);
                if nst(|s| s.category == k).unwrap_or(false) {
                    nst(|s| s.manual_dir = false);
                    set_category("document", false);
                } else {
                    paint_cat();
                }
            }
        }
        w.set_dlg_open(false);
    });
    win.on_dlg_cancel(|| {
        nst(|s| s.del_cat = None);
        if let Some(w) = nwin() {
            w.set_dlg_open(false);
        }
    });
    win.on_media_video(|| go_media("mp4"));
    win.on_media_audio(|| go_media("mp3"));
    win.on_dup_skip(close_new);
    win.on_dup_overwrite(|| submit_inner(DUP_N.with(|d| d.get()), Some(true)));
    win.on_dup_rename(|| submit_inner(DUP_N.with(|d| d.get()), Some(false)));
    win.on_start(submit);
    win.on_cancel(close_new);
    win.window().on_close_requested(|| {
        let _ = slint::invoke_from_event_loop(|| NEW.with(|n| *n.borrow_mut() = None));
        slint::CloseRequestResponse::HideWindow
    });

    NEW.with(|n| {
        *n.borrow_mut() = Some(NewState {
            win,
            info: None,
            category: "document".into(),
            manual_cat: false,
            manual_dir: false,
            manual_name: false,
            referer: None,
            cookies: None,
            gen: 0,
            timer: Timer::default(),
            del_cat: None,
        })
    });
    paint_cat();
    set_category("document", true);
}

// =====================================================================
// Daftar kategori dan dialog "Kategori baru": jendela terpisah di luar dialog Unduhan baru
// =====================================================================

thread_local! {
    static CPOP: RefCell<Option<CatPopup>> = RefCell::new(None);
    static CPOP_TIMER: RefCell<Option<slint::Timer>> = RefCell::new(None);
    static CPOP_HID: std::cell::Cell<Option<std::time::Instant>> = std::cell::Cell::new(None);
    static CNEW: RefCell<Option<CatNewDialog>> = RefCell::new(None);
}

const CPOP_TITLE: &str = "SDM Pilih Kategori";

fn cpop() -> Option<CatPopup> {
    CPOP.with(|c| c.borrow().as_ref().map(|p| p.clone_strong()))
}

fn cnew() -> Option<CatNewDialog> {
    CNEW.with(|c| c.borrow().as_ref().map(|p| p.clone_strong()))
}

fn hide_cat_popup() {
    CPOP_TIMER.with(|t| *t.borrow_mut() = None);
    if let Some(p) = cpop() {
        if p.window().is_visible() {
            CPOP_HID.with(|h| h.set(Some(std::time::Instant::now())));
        }
        let _ = p.hide();
    }
}

fn close_cat_new() {
    if let Some(w) = cnew() {
        let _ = w.hide();
    }
}

fn ask_delete_cat(i: usize) {
    let cats = all_cats();
    let Some(c) = cats.get(i) else { return };
    let Some(w) = nwin() else { return };
    nst(|s| s.del_cat = Some(c.key.clone()));
    w.set_dlg_title(format!("Hapus kategori \"{}\"?", c.label).into());
    w.set_dlg_text("File yang sudah diunduh tidak ikut terhapus.".into());
    w.set_dlg_ok("Hapus".into());
    w.set_dlg_danger(true);
    w.set_dlg_has_cancel(true);
    w.set_dlg_open(true);
}

/// Buka daftar kategori tepat di bawah kotak pilihan. (x, y, w) dalam piksel logis area klien dialog.
fn open_cat_popup(x: f32, y: f32, w: f32) {
    let Some(dlg) = nwin() else { return };
    if cpop().map(|p| p.window().is_visible()).unwrap_or(false) {
        hide_cat_popup();
        return;
    }
    // klik pada kotak pilihan saat daftar baru saja menutup sendiri (fokus pindah): jangan buka lagi
    if CPOP_HID.with(|h| h.get()).map(|t| t.elapsed() < std::time::Duration::from_millis(350)).unwrap_or(false) {
        return;
    }
    if cpop().is_none() {
        let Ok(p) = CatPopup::new() else { return };
        p.global::<ThemeCtl>().set_mode(ui::theme_mode());
        p.on_chosen(|i| {
            hide_cat_popup();
            if let Some(c) = all_cats().get(i as usize) {
                set_category(&c.key, false);
            }
        });
        p.on_deleted(|i| {
            hide_cat_popup();
            ask_delete_cat(i as usize);
        });
        CPOP.with(|c| *c.borrow_mut() = Some(p));
    }
    let Some(p) = cpop() else { return };
    let cur = nst(|s| s.category.clone()).unwrap_or_default();
    let rows: Vec<CatData> = all_cats()
        .into_iter()
        .map(|c| CatData { on: c.key == cur, key: c.key.into(), label: c.label.into(), icon: c.icon.into(), custom: c.custom })
        .collect();
    let ph = rows.len().min(8) as f32 * 34.0 + 16.0;
    p.set_cats(ModelRc::new(VecModel::from(rows)));
    p.set_pw(w);
    p.set_ph(ph);

    let scale = dlg.window().scale_factor();
    let (ox, oy) = sys::client_origin(sys::find_window("Unduhan baru")).unwrap_or_else(|| {
        let pos = dlg.window().position();
        (pos.x, pos.y + (31.0 * scale) as i32)
    });
    let pos = slint::PhysicalPosition::new(ox + (x * scale) as i32, oy + ((y + 2.0) * scale) as i32);
    p.window().set_position(pos);
    let _ = p.show();
    p.window().set_position(pos);

    // tutup otomatis saat fokus pindah ke jendela lain
    let started = std::time::Instant::now();
    let (mut asked, mut seen) = (false, false);
    let t = slint::Timer::default();
    t.start(slint::TimerMode::Repeated, std::time::Duration::from_millis(150), move || {
        if !cpop().map(|p| p.window().is_visible()).unwrap_or(false) {
            CPOP_TIMER.with(|t| *t.borrow_mut() = None);
            return;
        }
        let h = sys::find_window(CPOP_TITLE);
        if h == 0 {
            return;
        }
        if !asked {
            sys::set_foreground(h);
            asked = true;
            return;
        }
        if sys::foreground_window() == h {
            seen = true;
        } else if seen && started.elapsed() > std::time::Duration::from_millis(500) {
            hide_cat_popup();
        }
    });
    CPOP_TIMER.with(|c| *c.borrow_mut() = Some(t));
}

fn center_over_dialog(child: &slint::Window, parent: &slint::Window) -> bool {
    let (cs, ps, pp) = (child.size(), parent.size(), parent.position());
    if cs.width == 0 || cs.height == 0 {
        return false;
    }
    let x = pp.x + (ps.width as i32 - cs.width as i32) / 2;
    let y = pp.y + (ps.height as i32 - cs.height as i32) / 2;
    child.set_position(slint::PhysicalPosition::new(x.max(0), y.max(0)));
    true
}

/// Dialog "Kategori baru" sebagai jendela terpisah, di tengah dialog Unduhan baru.
fn open_cat_new() {
    let Some(dlg) = nwin() else { return };
    hide_cat_popup();
    if cnew().is_none() {
        let Ok(w) = CatNewDialog::new() else { return };
        w.global::<ThemeCtl>().set_mode(ui::theme_mode());
        w.on_cancel(close_cat_new);
        w.on_pick_folder(|| {
            let start = cnew().map(|w| w.get_cm_dir().to_string()).unwrap_or_default();
            pick_folder("Pilih folder untuk kategori ini", start, |p| {
                if let Some(w) = cnew() {
                    w.set_cm_dir(p.into());
                }
            });
        });
        w.on_save(|name, exts, dir| {
            let Some(w) = cnew() else { return };
            match add_custom_cat(&name, &dir, &exts) {
                Some(k) => {
                    close_cat_new();
                    nst(|s| s.manual_dir = false);
                    set_category(&k, false);
                }
                None => {
                    w.set_cm_hint("Nama kategori sudah dipakai atau tidak valid.".into());
                    w.set_cm_hint_bad(true);
                }
            }
        });
        w.window().on_close_requested(|| slint::CloseRequestResponse::HideWindow);
        CNEW.with(|c| *c.borrow_mut() = Some(w));
    }
    let Some(w) = cnew() else { return };
    w.set_cm_name("".into());
    w.set_cm_exts("".into());
    w.set_cm_dir("".into());
    w.set_cm_hint("Pisahkan jenis file dengan koma, tanpa titik. File dengan jenis ini otomatis masuk ke kategori ini.".into());
    w.set_cm_hint_bad(false);
    w.set_top_most(true);
    let _ = w.show();
    w.window().set_minimized(false);
    center_over_dialog(w.window(), dlg.window());
    let (cw, dw) = (w.as_weak(), dlg.as_weak());
    slint::Timer::single_shot(std::time::Duration::from_millis(40), move || {
        if let (Some(c), Some(p)) = (cw.upgrade(), dw.upgrade()) {
            center_over_dialog(c.window(), p.window());
        }
    });
    let cw2 = w.as_weak();
    slint::Timer::single_shot(std::time::Duration::from_millis(600), move || {
        if let Some(c) = cw2.upgrade() {
            c.set_top_most(false);
        }
    });
}

/// Dari dialog Unduhan baru: lanjutkan sebagai unduhan video/audio.
fn go_media(kind: &str) {
    let Some(w) = nwin() else { return };
    let url = w.get_url().trim().to_string();
    close_new();
    open_media(NewReq { url, media: Some(kind.to_string()), ..Default::default() });
}

fn paint_defaults(win: &NewDialog) {
    win.set_hint("".into());
    win.set_ready(false);
}

/// Buka dialog Unduhan baru. Jika sudah terbuka, isinya diganti permintaan baru (perilaku lama).
pub fn open_new(req: Option<NewReq>) {
    if NEW.with(|n| n.borrow().is_none()) {
        create_new();
    }
    if let Some(w) = nwin() {
        crate::ui::show_centered(&w, NewDialog::set_top_most);
    }
    if let Some(r) = req {
        apply_req(r);
    }
}

// =====================================================================
// Dialog Progres dan Selesai
// =====================================================================

struct Prog {
    win: ProgressDialog,
    segs: Rc<VecModel<f32>>,
    elapsed: f64,
    last: Instant,
    finished: bool,
}

thread_local! {
    static PROG: RefCell<HashMap<String, Prog>> = RefCell::new(HashMap::new());
}

fn close_progress(id: &str) {
    PROG.with(|m| {
        if let Some(p) = m.borrow().get(id) {
            let _ = p.win.hide();
        }
    });
    let id = id.to_string();
    let _ = slint::invoke_from_event_loop(move || {
        PROG.with(|m| {
            m.borrow_mut().remove(&id);
        })
    });
}

fn set_prog_icon(w: &ProgressDialog, d: &Download) {
    let (icon, tint) = ui::file_type(&d.filename);
    w.set_file_icon(icon.into());
    w.set_file_tint(tint);
    match exe_icon(d, 36) {
        Some(img) => {
            w.set_fav(img);
            w.set_has_fav(true);
        }
        None => w.set_has_fav(false),
    }
}

fn fill_done(w: &ProgressDialog, d: &Download) {
    w.set_file_name(d.filename.clone().into());
    set_prog_icon(w, d);
    w.set_size_text(format!("{}  ·  {}", ui::fmt_size(d.size), ui::fmt_datetime(d.finished_at.unwrap_or(d.created_at))).into());
    w.set_dir_text(d.dir.clone().into());
    w.set_done(true);
}

fn render(p: &mut Prog, d: &Download) {
    if p.finished {
        return;
    }
    let w = &p.win;
    if d.status == "done" {
        p.finished = true;
        fill_done(w, d);
        // unduhan selesai: dialog dimunculkan lagi di tengah dan paling depan
        // (seperti dialog unduhan), walau tadinya diminimize atau digeser
        crate::ui::show_centered_force(w, ProgressDialog::set_top_most);
        return;
    }
    let pct = if d.size > 0 { (d.downloaded as f64 / d.size as f64).min(1.0) } else { 0.0 };
    let running = d.status == "running";
    set_prog_icon(w, d);
    w.set_file_name(d.filename.clone().into());
    match &d.error {
        Some(e) => {
            w.set_sub(e.clone().into());
            w.set_sub_bad(true);
        }
        None => {
            w.set_sub(ui::host_of(&d.url).into());
            w.set_sub_bad(false);
        }
    }
    w.set_pct(pct as f32);
    w.set_pct_text(format!("{}%", (pct * 100.0).round() as u32).into());
    w.set_of_text(
        if d.size > 0 {
            format!("{} dari {}", ui::fmt_size(d.downloaded), ui::fmt_size(d.size))
        } else {
            ui::fmt_size(d.downloaded)
        }
        .into(),
    );
    let conn = if running {
        format!("{} koneksi aktif", d.segments.len())
    } else {
        ui::status_text(&d.status).to_string()
    };
    w.set_conn_text(conn.into());
    w.set_speed(if running { ui::fmt_speed(d.speed) } else { "—".to_string() }.into());
    let eta = if running && d.speed > 0.0 && d.size > 0 {
        ui::fmt_time(d.size.saturating_sub(d.downloaded) as f64 / d.speed)
    } else {
        "—".to_string()
    };
    w.set_eta(eta.into());
    w.set_date_text(ui::fmt_datetime(d.created_at).into());
    let now = Instant::now();
    if running {
        p.elapsed += now.duration_since(p.last).as_secs_f64();
    }
    p.last = now;
    w.set_elapsed(ui::fmt_time(p.elapsed).into());
    let segs: Vec<f32> = d
        .segments
        .iter()
        .map(|s| {
            let len = s.end.saturating_sub(s.start) + 1;
            if d.resumable {
                (s.done as f64 / len as f64).min(1.0) as f32
            } else {
                pct as f32
            }
        })
        .collect();
    p.segs.set_vec(segs);
    w.set_primary_text(if running { "Jeda" } else { "Lanjutkan" }.into());
    w.set_secondary_text("Batal".into());
}

fn alert(w: &ProgressDialog, title: &str, text: &str) {
    w.set_dlg_title(title.into());
    w.set_dlg_text(text.into());
    w.set_dlg_ok("OK".into());
    w.set_dlg_danger(false);
    w.set_dlg_has_cancel(false);
    w.set_dlg_open(true);
}

fn wire_progress(win: &ProgressDialog, id: &str) {
    let w = win.as_weak();
    let i = id.to_string();
    win.on_primary(move || {
        let Some(d) = core().get(&i) else { return };
        if d.status == "running" {
            core().pause(&i);
        } else {
            engine::start(core(), &i);
        }
    });

    let w2 = w.clone();
    win.on_secondary(move || {
        let Some(w) = w2.upgrade() else { return };
        w.set_dlg_title("Batalkan unduhan?".into());
        w.set_dlg_text("Unduhan dihentikan dan file sementaranya dihapus.".into());
        w.set_dlg_ok("Batalkan unduhan".into());
        w.set_dlg_danger(true);
        w.set_dlg_has_cancel(true);
        w.set_dlg_open(true);
    });

    let (w3, i3) = (w.clone(), id.to_string());
    win.on_dlg_confirm(move || {
        let Some(w) = w3.upgrade() else { return };
        let cancel = w.get_dlg_has_cancel();
        w.set_dlg_open(false);
        if cancel {
            let c = core().clone();
            let id = i3.clone();
            host::spawn(async move {
                c.remove(&id, true).await;
            });
            close_progress(&i3);
        }
    });
    let w4 = w.clone();
    win.on_dlg_cancel(move || {
        if let Some(w) = w4.upgrade() {
            w.set_dlg_open(false);
        }
    });

    let (w5, i5) = (w.clone(), id.to_string());
    win.on_open_file(move || match sys::open_file(core(), &i5) {
        Ok(()) => close_progress(&i5),
        Err(e) => {
            if let Some(w) = w5.upgrade() {
                alert(&w, "Tidak bisa dibuka", &e);
            }
        }
    });
    let (w6, i6) = (w, id.to_string());
    win.on_open_folder(move || match sys::open_folder(core(), &i6) {
        Ok(()) => close_progress(&i6),
        Err(e) => {
            if let Some(w) = w6.upgrade() {
                alert(&w, "Tidak bisa dibuka", &e);
            }
        }
    });

    let i7 = id.to_string();
    win.window().on_close_requested(move || {
        let id = i7.clone();
        let _ = slint::invoke_from_event_loop(move || {
            PROG.with(|m| {
                m.borrow_mut().remove(&id);
            })
        });
        slint::CloseRequestResponse::HideWindow
    });
}

fn open_prog_window(id: &str, as_done: bool) {
    if let Some(shown) = PROG.with(|m| {
        m.borrow().get(id).map(|p| {
            crate::ui::show_centered(&p.win, ProgressDialog::set_top_most);
        })
    }) {
        let _: () = shown;
        return;
    }
    let Some(d) = core().get(id) else { return };
    let Ok(win) = ProgressDialog::new() else { return };
    win.global::<ThemeCtl>().set_mode(ui::theme_mode());
    let segs = Rc::new(VecModel::<f32>::default());
    win.set_segs(ModelRc::from(segs.clone()));
    wire_progress(&win, id);
    let mut p = Prog { win, segs, elapsed: 0.0, last: Instant::now(), finished: false };
    if as_done || d.status == "done" {
        p.finished = true;
        fill_done(&p.win, &d);
    } else {
        render(&mut p, &d);
    }
    crate::ui::show_centered(&p.win, ProgressDialog::set_top_most);
    PROG.with(|m| m.borrow_mut().insert(id.to_string(), p));
}

/// Dialog progres untuk satu unduhan (jika sudah terbuka, hanya ditampilkan).
pub fn open_progress(id: &str) {
    open_prog_window(id, false);
}

/// Dipanggil saat satu unduhan selesai: buka dialog "Unduhan selesai" bila tidak ada dialog progresnya.
pub fn on_done(id: &str) {
    if PROG.with(|m| m.borrow().contains_key(id)) {
        return;
    }
    if !core().settings.lock().unwrap().show_done_window {
        return;
    }
    open_prog_window(id, true);
}

/// Perbarui semua dialog progres yang terbuka dari daftar terbaru.
pub fn update_all(list: &[Download]) {
    let ids: Vec<String> = PROG.with(|m| m.borrow().keys().cloned().collect());
    for id in ids {
        match list.iter().find(|d| d.id == id) {
            None => close_progress(&id), // dihapus dari daftar
            Some(d) => PROG.with(|m| {
                if let Some(p) = m.borrow_mut().get_mut(&id) {
                    render(p, d);
                }
            }),
        }
    }
}


// =====================================================================
// Dialog Unduh video / audio (yt-dlp)
// =====================================================================

struct MediaState {
    win: MediaDialog,
    url: String,
    referer: Option<String>,
    cookies: Option<String>,
    info: Option<media::MediaInfo>,
    manual_dir: bool,
    manual_name: bool,
    failed: bool,
    page_title: String,
    gen: u64,
    qualities: Vec<u32>,
}

thread_local! {
    static MEDIA: RefCell<Option<MediaState>> = RefCell::new(None);
    static SET: RefCell<Option<SettingsDialog>> = RefCell::new(None);
}

fn mwin() -> Option<MediaDialog> {
    MEDIA.with(|m| m.borrow().as_ref().map(|s| s.win.clone_strong()))
}

fn mst<R>(f: impl FnOnce(&mut MediaState) -> R) -> Option<R> {
    MEDIA.with(|m| m.borrow_mut().as_mut().map(f))
}

fn mhint(text: &str, bad: bool) {
    if let Some(w) = mwin() {
        w.set_hint(text.into());
        w.set_hint_bad(bad);
    }
}

fn media_category() -> &'static str {
    if mwin().map(|w| w.get_kind_index() == 1).unwrap_or(false) {
        "music"
    } else {
        "video"
    }
}

fn media_ready() {
    let Some(w) = mwin() else { return };
    let failed = mst(|s| s.failed).unwrap_or(false);
    w.set_ready(!failed && !w.get_dir().trim().is_empty());
}

fn set_media_dir() {
    if mst(|s| !s.manual_dir).unwrap_or(false) {
        if let Some(w) = mwin() {
            w.set_dir(engine::default_dir(media_category()).into());
        }
    }
}

fn fill_quality(keep: Option<u32>) {
    let Some(win) = mwin() else { return };
    let mp3 = win.get_kind_index() == 1;
    let (labels, vals): (Vec<String>, Vec<u32>) = if mp3 {
        (vec!["Terbaik".into(), "192 kbps".into(), "128 kbps".into()], vec![0, 192, 128])
    } else {
        let hs: Vec<u32> = mst(|s| s.info.as_ref().map(|i| i.heights.clone()))
            .flatten()
            .unwrap_or_default()
            .into_iter()
            .filter(|h| *h >= 144)
            .collect();
        let common = [2160u32, 1440, 1080, 720, 480, 360, 240, 144];
        let list: Vec<u32> = if hs.is_empty() {
            vec![1080, 720, 480, 360]
        } else {
            common.iter().copied().filter(|c| hs.iter().any(|h| h >= c)).collect()
        };
        let mut l = vec!["Terbaik".to_string()];
        let mut v = vec![0u32];
        for h in list {
            l.push(format!("{}p", h));
            v.push(h);
        }
        (l, v)
    };
    let idx = keep
        .and_then(|k| vals.iter().position(|v| *v == k))
        .or_else(|| if mp3 { None } else { vals.iter().position(|v| *v == 1080) })
        .unwrap_or(0);
    let model: Vec<slint::SharedString> = labels.into_iter().map(slint::SharedString::from).collect();
    win.set_quality_model(ModelRc::new(VecModel::from(model)));
    win.set_quality_index(idx as i32);
    mst(|s| s.qualities = vals);
}

fn media_title(win: &MediaDialog) -> String {
    let typed = win.get_filename().trim().to_string();
    if !typed.is_empty() {
        return typed;
    }
    let (info_title, page) = mst(|s| (s.info.as_ref().map(|i| i.title.clone()), s.page_title.clone())).unwrap_or_default();
    info_title.filter(|t| !t.is_empty()).or(Some(page).filter(|p| !p.is_empty())).unwrap_or_else(|| "video".to_string())
}

fn close_media() {
    if let Some(w) = mwin() {
        let _ = w.hide();
    }
    let _ = slint::invoke_from_event_loop(|| MEDIA.with(|m| *m.borrow_mut() = None));
}

fn submit_media(start: bool) {
    submit_media_inner(start, None);
}

/// `choice`: None = belum ditanya; Some(true) = timpa; Some(false) = buat nama lain.
fn submit_media_inner(start: bool, choice: Option<bool>) {
    let Some(win) = mwin() else { return };
    let Some((url, referer, cookies, quals)) =
        mst(|s| (s.url.clone(), s.referer.clone(), s.cookies.clone(), s.qualities.clone()))
    else {
        return;
    };
    let dir = win.get_dir().trim().to_string();
    if dir.is_empty() {
        return;
    }
    let title = media_title(&win);
    let quality = quals.get(win.get_quality_index().max(0) as usize).copied().unwrap_or(0);
    let kind = if win.get_kind_index() == 1 { "mp3" } else { "mp4" };
    let overwrite = match choice {
        Some(o) => o,
        None => {
            let fname = Core::media_name(&title, kind);
            if let Some(cf) = core().check_conflict(&dir, &fname) {
                DUP_M.with(|d| d.set(start));
                win.set_dup_name(fname.into());
                win.set_dup_alt(cf.alt.clone().into());
                win.set_dup_where(dup_where(&cf).into());
                win.set_dup_open(true);
                return;
            }
            false
        }
    };
    let id = core().add_media(url, title, dir, media_category().to_string(), kind.to_string(), quality, referer, cookies, overwrite);
    close_media();
    if start {
        open_progress(&id);
        engine::start(core(), &id);
    }
}

fn apply_media_info(gen: u64, r: Result<media::MediaInfo, String>) {
    if mst(|s| s.gen) != Some(gen) {
        return;
    }
    let Some(win) = mwin() else { return };
    match r {
        Ok(info) => {
            let (manual_name, page, url) =
                mst(|s| (s.manual_name, s.page_title.clone(), s.url.clone())).unwrap_or((false, String::new(), String::new()));
            win.set_m_title(if info.title.is_empty() { url } else { info.title.clone() }.into());
            let mut sub: Vec<String> = Vec::new();
            if !info.uploader.is_empty() {
                sub.push(info.uploader.clone());
            }
            if info.live {
                sub.push("Siaran langsung".into());
            } else if info.duration > 0 {
                sub.push(ui::fmt_time(info.duration as f64));
            }
            win.set_m_sub(sub.join(" · ").into());
            if !manual_name {
                win.set_filename(if info.title.is_empty() { page } else { info.title.clone() }.into());
            }
            let keep = mst(|s| s.qualities.get(win.get_quality_index().max(0) as usize).copied()).flatten();
            let live = info.live;
            mst(|s| s.info = Some(info));
            fill_quality(keep); // pilihan kualitas pengguna tidak ikut reset
            mhint(if live { "Siaran langsung tidak bisa diunduh sampai selesai." } else { "" }, live);
        }
        Err(e) => {
            mst(|s| s.failed = true);
            mhint(&e, true);
        }
    }
    media_ready();
}

async fn load_thumb(c: Arc<Core>, url: String, weak: slint::Weak<MediaDialog>, gen: u64) {
    let Ok(resp) = c.client.get(&url).send().await else { return };
    let Ok(bytes) = resp.bytes().await else { return };
    let buf = host::spawn_blocking(move || {
        let img = image::load_from_memory(&bytes).ok()?.thumbnail(320, 180).to_rgba8();
        let (w, h) = img.dimensions();
        Some(slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(img.as_raw(), w, h))
    })
    .await
    .ok()
    .flatten();
    if let Some(buf) = buf {
        let _ = weak.upgrade_in_event_loop(move |win| {
            if mst(|s| s.gen) == Some(gen) {
                win.set_thumb(slint::Image::from_rgba8(buf));
                win.set_has_thumb(true);
            }
        });
    }
}

fn create_media() {
    let Ok(win) = MediaDialog::new() else { return };
    win.global::<ThemeCtl>().set_mode(ui::theme_mode());
    win.on_kind_changed(|| {
        fill_quality(None);
        set_media_dir();
        media_ready();
    });
    win.on_dir_edited(|_| {
        mst(|s| s.manual_dir = true);
        media_ready();
    });
    win.on_name_edited(|_| {
        mst(|s| s.manual_name = true);
    });
    win.on_pick_folder(|| {
        let start = mwin().map(|w| w.get_dir().to_string()).unwrap_or_default();
        pick_folder("Pilih folder penyimpanan", start, |p| {
            if let Some(w) = mwin() {
                w.set_dir(p.into());
            }
            mst(|s| s.manual_dir = true);
            media_ready();
        });
    });
    win.on_dup_skip(close_media);
    win.on_dup_overwrite(|| submit_media_inner(DUP_M.with(|d| d.get()), Some(true)));
    win.on_dup_rename(|| submit_media_inner(DUP_M.with(|d| d.get()), Some(false)));
    win.on_start(submit_media);
    win.on_cancel(close_media);
    win.window().on_close_requested(|| {
        let _ = slint::invoke_from_event_loop(|| MEDIA.with(|m| *m.borrow_mut() = None));
        slint::CloseRequestResponse::HideWindow
    });
    MEDIA.with(|m| {
        *m.borrow_mut() = Some(MediaState {
            win,
            url: String::new(),
            referer: None,
            cookies: None,
            info: None,
            manual_dir: false,
            manual_name: false,
            failed: false,
            page_title: String::new(),
            gen: 0,
            qualities: Vec::new(),
        })
    });
}

fn title_for_candidates(req: &NewReq) -> String {
    req.title.clone().unwrap_or_default().trim().to_string()
}

/// Buka dialog Unduh video/audio untuk permintaan `req` (req.media = "mp4" | "mp3").
pub fn open_media(req: NewReq) {
    if MEDIA.with(|m| m.borrow().is_none()) {
        create_media();
    }
    let Some(win) = mwin() else { return };
    let title = req.title.clone().unwrap_or_default().trim().to_string();
    let gen = mst(|s| {
        s.url = req.url.clone();
        s.referer = req.referer.clone();
        s.cookies = req.cookies.clone();
        s.info = None;
        s.manual_name = false;
        s.failed = false;
        s.page_title = title.clone();
        s.gen += 1;
        s.gen
    })
    .unwrap_or(0);
    win.set_kind_index(if req.media.as_deref() == Some("mp3") { 1 } else { 0 });
    fill_quality(None);
    win.set_m_title(if title.is_empty() { "Membaca info video…".to_string() } else { title.clone() }.into());
    win.set_m_sub(ui::host_of(&req.url).into());
    win.set_has_thumb(false);
    win.set_filename(title.into());
    mhint("Membaca info video…", false);
    set_media_dir();
    media_ready();
    crate::ui::show_centered(&win, MediaDialog::set_top_most);

    let (url, referer, cookies) = (req.url.clone(), req.referer.clone(), req.cookies.clone());
    let candidates = req.candidates.clone();
    let frame = req.frame.clone().filter(|f| *f != req.url);
    let page_title = title_for_candidates(&req);
    let c = core().clone();
    let weak = win.as_weak();
    host::spawn(async move {
        let mut r = media::probe_cached(&c, &url, referer.clone(), cookies.clone()).await;
        // Situs yang tidak dikenal yt-dlp: coba iframe pemutar, lalu tautan video langsung yang terdeteksi di halaman
        if let Err(first) = r.clone() {
            let mut plan: Vec<(String, Option<String>)> = Vec::new();
            if let Some(f) = &frame {
                // yt-dlp sering bisa membaca pemutar tersemat dari alamat iframe-nya sendiri (referer = halaman induk)
                plan.push((f.clone(), Some(url.clone())));
            }
            for cand in candidates.iter().take(8) {
                plan.push((cand.clone(), referer.clone().or_else(|| Some(url.clone()))));
            }
            let mut tried: Vec<String> = Vec::new();
            let mut found = false;
            for (cu, cref) in plan {
                tried.push(cu.clone());
                if let Ok(mut info) = media::probe_cached(&c, &cu, cref.clone(), cookies.clone()).await {
                    if !page_title.is_empty() {
                        info.title = page_title.clone();
                    }
                    // unduhan nanti memakai tautan + referer yang terbukti bisa dibaca
                    let (cu2, cref2, w2) = (cu.clone(), cref.clone(), weak.clone());
                    let _ = w2.upgrade_in_event_loop(move |_| {
                        mst(|s| {
                            if s.gen == gen {
                                s.url = cu2;
                                s.referer = cref2;
                            }
                        });
                    });
                    r = Ok(info);
                    found = true;
                    break;
                }
            }
            if !found && first.contains("belum didukung") {
                media::log_note(&c, &format!("Gagal total.\nhalaman: {}\nframe: {:?}\ndicoba: {:?}", url, frame, tried));
                let msg = if tried.is_empty() {
                    "Situs ini belum didukung dan belum ada tautan video yang terdeteksi di halaman ini. Putar videonya beberapa detik, lalu coba unduh lagi."
                } else {
                    "Situs ini belum didukung dan tautan video yang terdeteksi tidak bisa dibaca (mungkin dilindungi)."
                };
                r = Err(msg.to_string());
            }
        }
        let thumb = r.as_ref().ok().map(|i| i.thumbnail.clone()).filter(|t| !t.is_empty());
        let _ = weak.upgrade_in_event_loop(move |_| apply_media_info(gen, r));
        if let Some(t) = thumb {
            load_thumb(c, t, weak, gen).await;
        }
    });
}

/// Teks progres pemasangan alat (yt-dlp, ffmpeg, deno) tampil di dialog Unduh video selama info belum siap.
pub fn on_tools_progress(text: &str) {
    if text.is_empty() {
        return;
    }
    if mst(|s| s.info.is_none() && !s.failed).unwrap_or(false) {
        mhint(text, false);
    }
}

// =====================================================================
// Dialog Pengaturan
// =====================================================================

fn swin() -> Option<SettingsDialog> {
    SET.with(|m| m.borrow().as_ref().map(|w| w.clone_strong()))
}

fn copy_text(t: &str) {
    let _ = arboard::Clipboard::new().and_then(|mut c| c.set_text(t.to_string()));
}

fn settings_alert(w: &SettingsDialog, title: &str, text: &str) {
    w.set_dlg_title(title.into());
    w.set_dlg_text(text.into());
    w.set_dlg_open(true);
}

pub fn open_settings() {
    if let Some(w) = swin() {
        crate::ui::show_centered(&w, SettingsDialog::set_top_most);
        return;
    }
    let Ok(win) = SettingsDialog::new() else { return };
    win.global::<ThemeCtl>().set_mode(ui::theme_mode());

    let s = core().settings.lock().unwrap().clone();
    let autostart = sys::get_autostart();
    let def_tmp = engine::default_temp_dir().to_string_lossy().to_string();
    win.set_tray(s.close_to_tray);
    win.set_showdone(s.show_done_window);
    win.set_autorun(autostart);
    win.set_autoupd(s.auto_update);
    win.set_lim(s.speed_limit);
    win.set_conn(s.connections.clamp(1, 32) as i32);
    let k = if s.speed_kbps == 0 { 1024 } else { s.speed_kbps };
    if k >= 1024 && k % 1024 == 0 {
        win.set_kbps((k / 1024).to_string().into());
        win.set_unit_index(1);
    } else {
        win.set_kbps(k.to_string().into());
        win.set_unit_index(0);
    }
    win.set_tmp(if s.temp_dir.is_empty() { def_tmp.clone() } else { s.temp_dir.clone() }.into());
    win.set_version(env!("CARGO_PKG_VERSION").into());
    // saklar mode gelap: nilai awal dari tema yang sedang tampil, kecuali pengguna pernah memilihnya
    match s.theme.as_str() {
        "dark" => win.set_dark(true),
        "light" => win.set_dark(false),
        _ => {}
    }
    let init_dark = win.get_dark();

    win.on_pick_tmp(|| {
        let start = swin().map(|w| w.get_tmp().to_string()).unwrap_or_default();
        pick_folder("Pilih folder sementara", start, |p| {
            if let Some(w) = swin() {
                w.set_tmp(p.into());
            }
        });
    });
    let dt = def_tmp.clone();
    win.on_clear_tmp(move || {
        if let Some(w) = swin() {
            w.set_tmp(dt.clone().into());
        }
    });
    win.on_open_ext(|| {
        let Some(w) = swin() else { return };
        if let Err(e) = crate::ext::open(core()) {
            settings_alert(&w, "Ekstensi", &e);
        }
    });
    win.on_check_update(|| {
        let Some(w) = swin() else { return };
        w.set_upd_busy(true);
        w.set_upd_msg("Memeriksa pembaruan…".into());
        let weak = w.as_weak();
        let c = core().clone();
        host::spawn(async move {
            let r = update::check(&c).await;
            let _ = weak.upgrade_in_event_loop(move |w| {
                w.set_upd_busy(false);
                match r {
                    Ok(Some(u)) => {
                        w.set_upd_msg(format!("Versi {} tersedia.", u.label).into());
                        offer_update(u);
                    }
                    Ok(None) => w.set_upd_msg("Kamu sudah memakai versi terbaru.".into()),
                    Err(e) => w.set_upd_msg(e.into()),
                }
            });
        });
    });
    win.on_dlg_close(|| {
        if let Some(w) = swin() {
            w.set_dlg_open(false);
        }
    });
    win.on_cancel(close_settings);
    win.on_save(move || {
        let Some(w) = swin() else { return };
        let mut s = core().settings.lock().unwrap().clone();
        s.connections = (w.get_conn().max(1) as u32).clamp(1, 32);
        s.close_to_tray = w.get_tray();
        s.show_done_window = w.get_showdone();
        s.auto_update = w.get_autoupd();
        s.speed_limit = w.get_lim();
        let v: f64 = w.get_kbps().replace(',', ".").trim().parse().unwrap_or(1024.0);
        let v = if v.is_finite() { v.max(1.0) } else { 1024.0 };
        s.speed_kbps = ((v * if w.get_unit_index() == 1 { 1024.0 } else { 1.0 }).round() as u64).clamp(1, 10_000_000);
        let tmp = w.get_tmp().trim().to_string();
        s.temp_dir = if tmp == def_tmp { String::new() } else { tmp };
        if w.get_dark() != init_dark {
            s.theme = if w.get_dark() { "dark" } else { "light" }.to_string();
        }
        core().save_settings(s);
        if w.get_autorun() != autostart {
            if let Err(e) = sys::set_autostart(w.get_autorun()) {
                settings_alert(&w, "Pengaturan", &e);
                return;
            }
        }
        apply_theme_all();
        ui::refresh_main();
        close_settings();
    });
    win.window().on_close_requested(|| {
        let _ = slint::invoke_from_event_loop(|| SET.with(|m| *m.borrow_mut() = None));
        slint::CloseRequestResponse::HideWindow
    });
    crate::ui::show_centered(&win, SettingsDialog::set_top_most);
    SET.with(|m| *m.borrow_mut() = Some(win));
}

fn close_settings() {
    if let Some(w) = swin() {
        let _ = w.hide();
    }
    let _ = slint::invoke_from_event_loop(|| SET.with(|m| *m.borrow_mut() = None));
}

/// Terapkan tema (terang/gelap/sistem) ke semua jendela yang terbuka.
pub fn apply_theme_all() {
    let m = ui::theme_mode();
    ui::apply_theme_main();
    if let Some(w) = nwin() {
        w.global::<ThemeCtl>().set_mode(m);
    }
    PROG.with(|p| {
        for x in p.borrow().values() {
            x.win.global::<ThemeCtl>().set_mode(m);
        }
    });
    if let Some(w) = mwin() {
        w.global::<ThemeCtl>().set_mode(m);
    }
    if let Some(w) = swin() {
        w.global::<ThemeCtl>().set_mode(m);
    }
}

// =====================================================================
// Pembaruan otomatis (dialog + pemeriksaan berkala)
// =====================================================================

thread_local! {
    static UPD: RefCell<Option<UpdateDialog>> = RefCell::new(None);
    /// tag rilis yang sudah ditawarkan di sesi ini (pemeriksaan otomatis tidak mengulang tawaran yang sama)
    static UPD_INFO: RefCell<Option<update::Update>> = RefCell::new(None);
    static UPD_CANCEL: RefCell<Option<Arc<std::sync::atomic::AtomicBool>>> = RefCell::new(None);
}

fn upd_win() -> Option<UpdateDialog> {
    UPD.with(|u| u.borrow().as_ref().map(|w| w.clone_strong()))
}

fn upd_cancel_download() {
    if let Some(c) = UPD_CANCEL.with(|c| c.borrow_mut().take()) {
        c.store(true, std::sync::atomic::Ordering::SeqCst);
    }
}

fn close_update() {
    upd_cancel_download();
    if let Some(w) = upd_win() {
        let _ = w.hide();
    }
    let _ = slint::invoke_from_event_loop(|| UPD.with(|u| *u.borrow_mut() = None));
}

/// Tampilkan dialog pembaruan: Abaikan (versi ini tidak ditawarkan lagi), Ingatkan nanti, atau Update.
pub fn offer_update(u: update::Update) {
    if upd_win().is_none() {
        let Ok(win) = UpdateDialog::new() else { return };
        win.global::<ThemeCtl>().set_mode(ui::theme_mode());
        win.on_later(close_update);
        win.on_skip(skip_update);
        win.on_install(start_update);
        win.window().on_close_requested(|| {
            upd_cancel_download();
            let _ = slint::invoke_from_event_loop(|| UPD.with(|u| *u.borrow_mut() = None));
            slint::CloseRequestResponse::HideWindow
        });
        UPD.with(|w| *w.borrow_mut() = Some(win));
    }
    let Some(win) = upd_win() else { return };
    let notes = if u.notes.is_empty() { "Perbaikan dan peningkatan.".to_string() } else { u.notes.clone() };
    win.set_head("Pembaruan tersedia".into());
    win.set_sub(format!("Versi {} siap dipasang. Kamu memakai versi {}.", u.label, env!("CARGO_PKG_VERSION")).into());
    win.set_notes(notes.into());
    win.set_busy(false);
    win.set_progress(0.0);
    win.set_status_bad(false);
    win.set_status("Unduhan yang sedang berjalan dijeda sebentar. Aplikasi dibuka lagi otomatis setelah pemasangan.".into());
    win.set_can_install(true);
    UPD_INFO.with(|i| *i.borrow_mut() = Some(u));
    crate::ui::show_centered(&win, UpdateDialog::set_top_most);
}

/// "Abaikan": ingat versi ini supaya pemeriksaan otomatis tidak menawarkannya lagi (tombol manual tetap bisa).
fn skip_update() {
    if let Some(u) = UPD_INFO.with(|i| i.borrow().clone()) {
        let mut s = core().settings.lock().unwrap().clone();
        s.skip_version = u.tag;
        core().save_settings(s);
    }
    close_update();
}

fn start_update() {
    let Some(win) = upd_win() else { return };
    let Some(u) = UPD_INFO.with(|i| i.borrow().clone()) else { return };
    win.set_busy(true);
    win.set_can_install(false);
    win.set_status_bad(false);
    win.set_status("Mengunduh pembaruan…".into());
    win.set_progress(0.0);
    let cancel = Arc::new(std::sync::atomic::AtomicBool::new(false));
    UPD_CANCEL.with(|c| *c.borrow_mut() = Some(cancel.clone()));
    let weak = win.as_weak();
    let c = core().clone();
    host::spawn(async move {
        let w2 = weak.clone();
        let mut last = Instant::now();
        let res = update::download(&c, &u, &cancel, move |got, total| {
            // jangan membanjiri thread UI: perbarui paling sering tiap 120 ms
            if got < total && last.elapsed() < Duration::from_millis(120) {
                return;
            }
            last = Instant::now();
            let p = if total > 0 { (got as f32 / total as f32).min(1.0) } else { 0.0 };
            let txt = if total > 0 {
                format!("Mengunduh pembaruan… {} dari {}", ui::fmt_size(got), ui::fmt_size(total))
            } else {
                format!("Mengunduh pembaruan… {}", ui::fmt_size(got))
            };
            let _ = w2.upgrade_in_event_loop(move |w| {
                w.set_progress(p);
                w.set_status(txt.into());
            });
        })
        .await;
        match res {
            Ok(path) => {
                let _ = weak.upgrade_in_event_loop(|w| {
                    w.set_progress(1.0);
                    w.set_status("Memasang pembaruan… setujui izin administrator bila diminta.".into());
                });
                // ShellExecute menunggu jawaban UAC, jadi dijalankan di thread terpisah
                let r = host::spawn_blocking(move || update::install(&path)).await;
                match r {
                    Ok(Ok(())) => {
                        // installer sudah jalan: jeda unduhan, simpan status, lalu keluar supaya file .exe bisa diganti
                        c.pause_all();
                        c.persist();
                        let _ = slint::invoke_from_event_loop(|| {
                            let _ = slint::quit_event_loop();
                        });
                    }
                    Ok(Err(e)) => update_failed(weak, e),
                    Err(e) => update_failed(weak, e.to_string()),
                }
            }
            Err(e) => update_failed(weak, e),
        }
    });
}

fn update_failed(weak: slint::Weak<UpdateDialog>, msg: String) {
    let _ = weak.upgrade_in_event_loop(move |w| {
        w.set_busy(false);
        w.set_can_install(true);
        w.set_status_bad(true);
        w.set_status(msg.into());
    });
}

/// Pemeriksaan pembaruan otomatis hanya jalan saat dashboard dibuka: begitu dashboard terlihat
/// (saat aplikasi dibuka atau dibuka lagi dari tray) dan pemeriksaan terakhir sudah lebih dari 10 menit lalu.
/// Selama aplikasi hanya di tray, tidak ada pemeriksaan. Mengikuti pengaturan "Perbarui otomatis".
static MAIN_VIS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn start_auto_update() {
    let c = core().clone();
    host::spawn(async move {
        let mut was_visible = false;
        let mut last: Option<Instant> = None;
        loop {
            tokio::time::sleep(Duration::from_secs(3)).await;
            // status jendela hanya bisa dibaca di thread UI; hasilnya dibaca pada putaran berikutnya
            let _ = slint::invoke_from_event_loop(|| {
                MAIN_VIS.store(ui::main_visible(), std::sync::atomic::Ordering::Relaxed);
            });
            let visible = MAIN_VIS.load(std::sync::atomic::Ordering::Relaxed);
            let opened = visible && !was_visible;
            was_visible = visible;
            if !opened || !c.settings.lock().unwrap().auto_update {
                continue;
            }
            if last.map(|t| t.elapsed() < Duration::from_secs(600)).unwrap_or(false) {
                continue;
            }
            last = Some(Instant::now());
            if let Ok(Some(u)) = update::check(&c).await {
                let skipped = c.settings.lock().unwrap().skip_version == u.tag;
                if !skipped {
                    let _ = slint::invoke_from_event_loop(move || offer_update(u));
                }
            }
        }
    });
}
