//! Penghubung antara jendela Slint dan core. Seluruh state UI hidup di thread UI (thread_local);
//! thread lain (engine, server) hanya memanggil `Host` yang meneruskan lewat `invoke_from_event_loop`.

use crate::engine::{self, Core, Download, NewReq};
use crate::host::{self, Host};
use crate::sys;
use slint::{ComponentHandle, Model, ModelRc, Weak, VecModel};
use std::cell::RefCell;
use std::collections::hash_map::DefaultHasher;
use std::collections::HashSet;
use std::hash::{Hash, Hasher};
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

slint::include_modules!();

static CORE: OnceLock<Arc<Core>> = OnceLock::new();

pub(crate) fn core() -> &'static Arc<Core> {
    CORE.get().expect("core belum diinisialisasi")
}

// ---------- format teks (gaya id-ID) ----------

fn nf(x: f64, d: usize) -> String {
    format!("{:.*}", d, x).replace('.', ",")
}

pub(crate) fn fmt_size(b: u64) -> String {
    let f = b as f64;
    if b == 0 {
        "—".into()
    } else if b >= 1_073_741_824 {
        format!("{} GB", nf(f / 1_073_741_824.0, 2))
    } else if b >= 1_048_576 {
        format!("{} MB", nf(f / 1_048_576.0, if b >= 104_857_600 { 0 } else { 1 }))
    } else if b >= 1024 {
        format!("{} KB", nf(f / 1024.0, 0))
    } else {
        format!("{} B", b)
    }
}

pub(crate) fn fmt_speed(b: f64) -> String {
    format!("{} MB/s", nf(b / 1_048_576.0, 1))
}

pub(crate) fn fmt_time(s: f64) -> String {
    if !s.is_finite() || s < 0.0 {
        return "—".into();
    }
    let s = s.round() as u64;
    let (h, m, x) = (s / 3600, (s % 3600) / 60, s % 60);
    if h > 0 {
        format!("{}:{:02}:{:02}", h, m, x)
    } else {
        format!("{:02}:{:02}", m, x)
    }
}

// ---------- tanggal (waktu lokal tanpa crate tambahan) ----------

#[cfg(windows)]
fn tz_offset_secs() -> i64 {
    #[repr(C)]
    struct SysTime([u16; 8]);
    #[repr(C)]
    struct Tzi {
        bias: i32,
        std_name: [u16; 32],
        std_date: SysTime,
        std_bias: i32,
        dst_name: [u16; 32],
        dst_date: SysTime,
        dst_bias: i32,
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn GetTimeZoneInformation(p: *mut Tzi) -> u32;
    }
    unsafe {
        let mut t: Tzi = std::mem::zeroed();
        let r = GetTimeZoneInformation(&mut t);
        let extra = if r == 2 { t.dst_bias } else { t.std_bias };
        -((t.bias + extra) as i64) * 60
    }
}

#[cfg(not(windows))]
fn tz_offset_secs() -> i64 {
    0
}

/// Nomor hari (sejak 1970-01-01) menurut waktu lokal.
fn local_day(ts: u64) -> i64 {
    (ts as i64 + tz_offset_secs()).div_euclid(86_400)
}

/// Hari sejak epoch -> (tahun, bulan, tanggal), kalender Gregorian.
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m: u32 = if mp < 10 { (mp + 3) as u32 } else { (mp - 9) as u32 };
    (if m <= 2 { y + 1 } else { y }, m, d)
}

const BULAN: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "Mei", "Jun", "Jul", "Agu", "Sep", "Okt", "Nov", "Des"];

/// "23 Nov 2026"
pub(crate) fn fmt_date(ts: u64) -> String {
    if ts == 0 {
        return "—".into();
    }
    let (y, m, d) = civil_from_days(local_day(ts));
    format!("{} {} {}", d, BULAN[(m - 1) as usize], y)
}

/// "23 Nov 2026, 14:05"
pub(crate) fn fmt_datetime(ts: u64) -> String {
    if ts == 0 {
        return "—".into();
    }
    let secs = (ts as i64 + tz_offset_secs()).rem_euclid(86_400);
    format!("{}, {:02}:{:02}", fmt_date(ts), secs / 3600, (secs % 3600) / 60)
}

fn date_ok(ts: u64, f: i32) -> bool {
    if f == 0 {
        return true;
    }
    let today = local_day(crate::engine::now());
    let day = local_day(ts);
    match f {
        1 => day == today,
        2 => day == today - 1,
        3 => day >= today - 6,
        4 => day >= today - 29,
        _ => true,
    }
}

fn date_filter_label(f: i32) -> &'static str {
    match f {
        1 => "Hari ini",
        2 => "Kemarin",
        3 => "7 hari terakhir",
        4 => "30 hari terakhir",
        _ => "Semua tanggal",
    }
}

pub(crate) fn host_of(url: &str) -> String {
    reqwest::Url::parse(url)
        .ok()
        .and_then(|u| u.host_str().map(|h| h.to_string()))
        .unwrap_or_else(|| "—".into())
}

pub(crate) const BASE_CATS: [(&str, &str, &str); 5] = [
    ("compressed", "Compressed", "archive"),
    ("program", "Program", "app"),
    ("video", "Video", "video"),
    ("music", "Music", "music"),
    ("document", "Document", "file"),
];

fn cat_label(k: &str) -> String {
    if let Some(n) = k.strip_prefix("c:") {
        return n.to_string();
    }
    BASE_CATS.iter().find(|c| c.0 == k).map(|c| c.1.to_string()).unwrap_or_else(|| "Document".into())
}

pub(crate) fn cat_icon(k: &str) -> &'static str {
    if k.starts_with("c:") {
        return "folder";
    }
    BASE_CATS.iter().find(|c| c.0 == k).map(|c| c.2).unwrap_or("file")
}

/// Label kolom "Type": ekstensi huruf besar (ZIP, MP4, EXE), "—" bila tidak ada.
pub(crate) fn type_label(name: &str) -> String {
    name.rsplit_once('.')
        .map(|(_, e)| e.to_ascii_uppercase())
        .filter(|e| !e.is_empty() && e.len() <= 6)
        .unwrap_or_else(|| "—".to_string())
}

/// Ekstensi (".rar", ".mp4", ".pdf", ...) yang ikonnya diambil dari aplikasi default pengguna.
/// .exe dikecualikan karena ikonnya dibaca dari dalam berkasnya sendiri.
pub(crate) fn assoc_ext(name: &str) -> Option<String> {
    let ext = name.rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase())?;
    if ext.is_empty() || ext.len() > 6 || ext == "exe" || !ext.chars().all(|c| c.is_ascii_alphanumeric()) {
        return None;
    }
    Some(format!(".{}", ext))
}

/// Ikon dan warna sesuai jenis file (berdasarkan ekstensi), supaya tampilannya tidak seragam.
pub(crate) fn file_type(name: &str) -> (&'static str, slint::Color) {
    let ext = name.rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase()).unwrap_or_default();
    let c = |r: u8, g: u8, b: u8| slint::Color::from_rgb_u8(r, g, b);
    match ext.as_str() {
        "exe" | "msi" | "msix" | "bat" | "cmd" => ("t-exe", c(0x3b, 0x82, 0xf6)),
        "zip" | "rar" | "7z" | "gz" | "tgz" | "tar" | "bz2" | "xz" => ("t-zip", c(0xf5, 0x9e, 0x0b)),
        "iso" | "img" | "dmg" => ("t-iso", c(0x94, 0xa3, 0xb8)),
        "apk" | "aab" | "xapk" | "deb" | "rpm" | "pkg" | "appimage" => ("t-apk", c(0x22, 0xc5, 0x5e)),
        "pdf" => ("t-pdf", c(0xef, 0x44, 0x44)),
        "doc" | "docx" | "odt" | "rtf" => ("t-doc", c(0x25, 0x63, 0xeb)),
        "xls" | "xlsx" | "csv" | "ods" => ("t-xls", c(0x16, 0xa3, 0x4a)),
        "ppt" | "pptx" | "odp" => ("t-ppt", c(0xf9, 0x73, 0x16)),
        "jpg" | "jpeg" | "png" | "gif" | "webp" | "bmp" | "svg" | "heic" | "ico" | "tif" | "tiff" | "avif" => {
            ("t-img", c(0xa8, 0x55, 0xf7))
        }
        "mp4" | "mkv" | "webm" | "avi" | "mov" | "flv" | "wmv" | "ts" | "m3u8" | "mpg" | "mpeg" | "3gp" => {
            ("t-video", c(0xec, 0x48, 0x99))
        }
        "mp3" | "flac" | "aac" | "wav" | "ogg" | "m4a" | "wma" | "opus" => ("t-audio", c(0x14, 0xb8, 0xa6)),
        "txt" | "md" | "log" | "json" | "xml" | "ini" => ("t-text", c(0x94, 0xa3, 0xb8)),
        "js" | "py" | "rs" | "html" | "css" | "java" | "c" | "cpp" | "cs" | "go" | "sh" => ("t-code", c(0x06, 0xb6, 0xd4)),
        _ => ("t-file", c(0x8a, 0x94, 0xa6)),
    }
}

pub(crate) fn status_text(s: &str) -> &'static str {
    match s {
        "running" => "Berjalan",
        "paused" => "Dijeda",
        "queued" => "Antrian",
        "done" => "Selesai",
        "error" => "Gagal",
        _ => "—",
    }
}

fn can_resume(s: &str) -> bool {
    matches!(s, "paused" | "queued" | "error")
}

// ---------- state UI ----------

enum Pending {
    None,
    Delete(Vec<String>),
    Redo(String),
}

struct State {
    items: Vec<Download>,
    sel: HashSet<String>,
    lib: String,
    kind: String,
    q: String,
    anchor: Option<String>,
    sort_key: i32,
    sort_asc: bool,
    /// filter tanggal: 0 semua, 1 hari ini, 2 kemarin, 3 7 hari terakhir, 4 30 hari terakhir
    date_filter: i32,
    view_ids: Vec<String>,
    pending: Pending,
    last_sig: u64,
    rows: Rc<VecModel<RowData>>,
    nav_lib: Rc<VecModel<NavData>>,
    nav_kind: Rc<VecModel<NavData>>,
}

thread_local! {
    static MAIN: RefCell<Option<Weak<MainWindow>>> = RefCell::new(None);
    static ST: RefCell<State> = RefCell::new(State {
        items: Vec::new(),
        sel: HashSet::new(),
        lib: "all".into(),
        kind: "all".into(),
        q: String::new(),
        anchor: None,
        sort_key: 0,
        sort_asc: true,
        date_filter: 0,
        view_ids: Vec::new(),
        pending: Pending::None,
        last_sig: 0,
        rows: Rc::new(VecModel::default()),
        nav_lib: Rc::new(VecModel::default()),
        nav_kind: Rc::new(VecModel::default()),
    });
}

fn sig(list: &[Download]) -> u64 {
    let mut h = DefaultHasher::new();
    for d in list {
        d.id.hash(&mut h);
        d.status.hash(&mut h);
        d.downloaded.hash(&mut h);
        d.size.hash(&mut h);
        (d.speed as u64).hash(&mut h);
        d.filename.hash(&mut h);
        d.error.hash(&mut h);
    }
    h.finish()
}

fn row_data(d: &Download, selected: bool) -> RowData {
    let pct = if d.size > 0 {
        (d.downloaded as f64 / d.size as f64).min(1.0)
    } else if d.status == "done" {
        1.0
    } else {
        0.0
    };
    let (qi, qt) = match d.status.as_str() {
        "running" => ("pause", "Jeda"),
        "paused" => ("play", "Lanjutkan"),
        "queued" => ("play", "Mulai"),
        "error" => ("play", "Coba lagi"),
        "done" => ("folder", "Buka folder"),
        _ => ("", ""),
    };
    let fav = crate::dialogs::exe_icon(d, 22);
    RowData {
        id: d.id.clone().into(),
        name: d.filename.clone().into(),
        sub: format!("{} · {}", host_of(&d.url), cat_label(&d.category)).into(),
        cat_icon: file_type(&d.filename).0.into(),
        icon_tint: file_type(&d.filename).1,
        has_fav: fav.is_some(),
        fav: fav.unwrap_or_default(),
        size: fmt_size(d.size).into(),
        pct: pct as f32,
        pct_text: format!("{}%", (pct * 100.0).round() as u32).into(),
        ftype: type_label(&d.filename).into(),
        date: fmt_date(d.created_at).into(),
        status: d.status.clone().into(),
        status_text: status_text(&d.status).into(),
        selected,
        quick_icon: qi.into(),
        quick_tip: qt.into(),
    }
}

/// Perbarui isi model di tempat (bukan `set_vec`). `set_vec` mengirim "reset" sehingga semua baris
/// dibuat ulang; akibatnya klik ganda tidak pernah terbaca karena baris yang diklik sudah diganti
/// sebelum klik kedua masuk.
fn sync_model<T: Clone + 'static>(m: &VecModel<T>, new: Vec<T>) {
    let n = new.len();
    for (i, r) in new.into_iter().enumerate() {
        if i < m.row_count() {
            m.set_row_data(i, r);
        } else {
            m.push(r);
        }
    }
    while m.row_count() > n {
        m.remove(m.row_count() - 1);
    }
}

/// Hitung ulang semua yang tampil dari state saat ini.
fn refresh(ui: &MainWindow) {
    ST.with(|st| {
        let mut s = st.borrow_mut();
        let q = s.q.clone();
        let (lib, kind) = (s.lib.clone(), s.kind.clone());
        let df = s.date_filter;

        let mut view: Vec<&Download> = s
            .items
            .iter()
            .filter(|i| {
                (lib == "all" || i.status == lib)
                    && (kind == "all" || i.category == kind)
                    && date_ok(i.created_at, df)
                    && (q.is_empty() || i.filename.to_lowercase().contains(&q) || i.url.to_lowercase().contains(&q))
            })
            .collect();
        // urutkan sesuai kolom yang diklik (1 nama, 2 ukuran, 3 progress, 4 status, 5 tanggal); 0 = urutan asli
        if s.sort_key != 0 {
            let pct = |d: &Download| -> f64 {
                if d.size > 0 {
                    (d.downloaded as f64 / d.size as f64).min(1.0)
                } else if d.status == "done" {
                    1.0
                } else {
                    0.0
                }
            };
            view.sort_by(|a, b| {
                let o = match s.sort_key {
                    1 => a.filename.to_lowercase().cmp(&b.filename.to_lowercase()),
                    2 => a.size.cmp(&b.size),
                    3 => pct(a).partial_cmp(&pct(b)).unwrap_or(std::cmp::Ordering::Equal),
                    5 => a.created_at.cmp(&b.created_at),
                    6 => type_label(&a.filename).cmp(&type_label(&b.filename)),
                    _ => status_text(&a.status).cmp(status_text(&b.status)),
                };
                if s.sort_asc { o } else { o.reverse() }
            });
        }
        let view_ids: Vec<String> = view.iter().map(|d| d.id.clone()).collect();
        let rows: Vec<RowData> = view.iter().map(|d| row_data(d, s.sel.contains(&d.id))).collect();

        let cnt = |f: &dyn Fn(&Download) -> bool| s.items.iter().filter(|d| f(d)).count() as i32;
        let nav = |label: &str, icon: &str, count: i32, on: bool| NavData {
            label: label.into(),
            icon: icon.into(),
            count,
            on,
        };
        let nav_lib = vec![
            nav("Semua", "home", s.items.len() as i32, lib == "all" && kind == "all"),
            nav("Berjalan", "play", cnt(&|d| d.status == "running"), lib == "running"),
            nav("Selesai", "check", cnt(&|d| d.status == "done"), lib == "done"),
            nav("Antrian", "clock", cnt(&|d| d.status == "queued"), lib == "queued"),
        ];
        let nav_kind: Vec<NavData> = crate::dialogs::all_cats()
            .iter()
            .map(|c| nav(&c.label, c.icon, cnt(&|d| d.category == c.key), kind == c.key))
            .collect();

        let total: u64 = s.items.iter().filter(|d| d.status == "done").map(|d| d.size).sum();
        let running: Vec<&Download> = s.items.iter().filter(|d| d.status == "running").collect();
        let speed: f64 = running.iter().map(|d| d.speed).sum();

        let targets: Vec<&Download> = s.items.iter().filter(|d| s.sel.contains(&d.id)).collect();
        let scope: Vec<&Download> = if s.sel.is_empty() { s.items.iter().collect() } else { targets.clone() };

        let title = if kind != "all" {
            cat_label(&kind)
        } else {
            match lib.as_str() {
                "running" => "Sedang Berjalan",
                "done" => "Unduhan Selesai",
                "queued" => "Antrian",
                _ => "Semua Unduhan",
            }
            .to_string()
        };
        let count_text = format!(
            "{} file{}",
            view.len(),
            if s.sel.is_empty() { String::new() } else { format!(" · {} dipilih", s.sel.len()) }
        );
        let limit = {
            let g = core().settings.lock().unwrap();
            if g.speed_limit {
                let k = g.speed_kbps;
                if k >= 1024 {
                    format!("Batas kecepatan: {} MB/s", nf(k as f64 / 1024.0, if k % 1024 != 0 { 1 } else { 0 }))
                } else {
                    format!("Batas kecepatan: {} KB/s", k)
                }
            } else {
                String::new()
            }
        };

        ui.set_title_text(title.into());
        ui.set_count_text(count_text.into());
        ui.set_total_text(fmt_size(total).into());
        ui.set_speed_text(fmt_speed(speed).into());
        let active: String = if running.is_empty() {
            "Tidak ada unduhan aktif".to_string()
        } else {
            format!("{} unduhan aktif", running.len())
        };
        ui.set_active_text(active.into());
        ui.set_limit_text(limit.into());
        ui.set_can_pause(scope.iter().any(|d| d.status == "running"));
        ui.set_can_resume(scope.iter().any(|d| can_resume(&d.status)));
        ui.set_can_delete(!targets.is_empty());
        ui.set_sort_key(s.sort_key);
        ui.set_sort_asc(s.sort_asc);
        ui.set_date_filter(s.date_filter);
        ui.set_date_filter_text(date_filter_label(s.date_filter).into());

        sync_model(&*s.rows, rows);
        sync_model(&*s.nav_lib, nav_lib);
        sync_model(&*s.nav_kind, nav_kind);
        s.view_ids = view_ids;
    });
}

/// Daftar baru dari engine (thread UI).
fn apply_list(ui: &MainWindow, list: Vec<Download>) {
    crate::dialogs::update_all(&list);
    let changed = ST.with(|st| {
        let mut s = st.borrow_mut();
        let sg = sig(&list);
        if sg == s.last_sig && !s.items.is_empty() {
            return false;
        }
        s.last_sig = sg;
        let ids: HashSet<&String> = list.iter().map(|d| &d.id).collect();
        s.sel.retain(|id| ids.contains(id));
        s.items = list;
        true
    });
    if changed {
        refresh(ui);
    }
}

// ---------- dialog ----------

fn open_dialog(ui: &MainWindow, title: &str, text: &str, check: &str, ok: &str, danger: bool, cancel: bool) {
    ui.set_dlg_title(title.into());
    ui.set_dlg_text(text.into());
    ui.set_dlg_check(check.into());
    ui.set_dlg_ok(ok.into());
    ui.set_dlg_danger(danger);
    ui.set_dlg_has_cancel(cancel);
    ui.set_dlg_checked(false);
    ui.set_dlg_open(true);
}

fn show_alert(ui: &MainWindow, title: &str, text: &str) {
    ST.with(|st| st.borrow_mut().pending = Pending::None);
    open_dialog(ui, title, text, "", "OK", false, false);
}

#[cfg(windows)]
fn screen_size() -> (i32, i32) {
    #[link(name = "user32")]
    extern "system" {
        fn GetSystemMetrics(index: i32) -> i32;
    }
    unsafe { (GetSystemMetrics(0), GetSystemMetrics(1)) }
}

#[cfg(not(windows))]
fn screen_size() -> (i32, i32) {
    (1920, 1080)
}

/// Tengahkan jendela dialog di atas jendela utama (bila terlihat), jika tidak di tengah layar.
fn center_window(win: &slint::Window) -> bool {
    let size = win.size();
    if size.width == 0 || size.height == 0 {
        return false;
    }
    let main_rect = MAIN.with(|m| {
        m.borrow().as_ref().and_then(|w| w.upgrade()).and_then(|ui| {
            let mw = ui.window();
            if mw.is_visible() && !mw.is_minimized() {
                let (p, s) = (mw.position(), mw.size());
                Some((p.x, p.y, s.width as i32, s.height as i32))
            } else {
                None
            }
        })
    });
    let (rx, ry, rw, rh) = main_rect.unwrap_or_else(|| {
        let (sw, sh) = screen_size();
        (0, 0, sw, sh)
    });
    let x = (rx + (rw - size.width as i32) / 2).max(0);
    let y = (ry + (rh - size.height as i32) / 2).max(0);
    win.set_position(slint::PhysicalPosition::new(x, y));
    true
}

/// Tampilkan dialog; bila baru dibuka, letakkan di tengah jendela utama.
pub fn show_centered<C: ComponentHandle + 'static>(c: &C, set_top: fn(&C, bool)) {
    show_centered_opt(c, set_top, false);
}

/// Sama seperti `show_centered`, tetapi selalu ditengahkan ulang (mis. saat unduhan selesai),
/// meski dialog sedang terlihat, diminimize, atau sudah digeser pengguna.
pub fn show_centered_force<C: ComponentHandle + 'static>(c: &C, set_top: fn(&C, bool)) {
    show_centered_opt(c, set_top, true);
}

fn show_centered_opt<C: ComponentHandle + 'static>(c: &C, set_top: fn(&C, bool), force: bool) {
    let fresh = force || !c.window().is_visible();
    // Naikkan ke paling depan: nyalakan "selalu di atas" sebentar, lalu lepas lagi
    // supaya dialog tidak menutupi aplikasi lain selamanya.
    set_top(c, true);
    let _ = c.show();
    c.window().set_minimized(false);
    {
        let weak = c.as_weak();
        slint::Timer::single_shot(std::time::Duration::from_millis(600), move || {
            if let Some(c) = weak.upgrade() {
                set_top(&c, false);
            }
        });
    }
    if force {
        // ukuran jendela bisa berubah saat tampilan berganti (progres -> selesai): tengahkan lagi
        let weak = c.as_weak();
        slint::Timer::single_shot(std::time::Duration::from_millis(80), move || {
            if let Some(c) = weak.upgrade() {
                center_window(c.window());
            }
        });
    }
    if fresh && !center_window(c.window()) {
        // ukuran jendela belum tersedia tepat setelah show(); coba lagi sebentar kemudian
        let weak = c.as_weak();
        slint::Timer::single_shot(std::time::Duration::from_millis(40), move || {
            if let Some(c) = weak.upgrade() {
                center_window(c.window());
            }
        });
    }
}

/// Dashboard sedang terbuka (terlihat dan tidak diminimalkan)? Dipakai pemeriksaan pembaruan otomatis.
/// Hanya boleh dipanggil dari thread UI.
pub fn main_visible() -> bool {
    MAIN.with(|m| {
        m.borrow()
            .as_ref()
            .and_then(|w| w.upgrade())
            .map(|ui| ui.window().is_visible() && !ui.window().is_minimized())
            .unwrap_or(false)
    })
}

pub fn show_window(ui: &MainWindow) {
    let _ = ui.show();
    ui.window().set_minimized(false);
}

fn ask_delete(ui: &MainWindow, ids: Vec<String>) {
    if ids.is_empty() {
        return;
    }
    let many = ids.len() > 1;
    let title = if many { format!("Hapus {} unduhan?", ids.len()) } else { "Hapus unduhan?".to_string() };
    let text = if many {
        "Unduhan yang dipilih akan dihapus dari daftar."
    } else {
        "Unduhan ini akan dihapus dari daftar."
    };
    ST.with(|st| st.borrow_mut().pending = Pending::Delete(ids));
    open_dialog(ui, &title, text, "Hapus juga file dari disk", "Hapus", true, true);
}

fn ask_redo(ui: &MainWindow, id: &str) {
    let Some(d) = core().get(id) else { return };
    let text = if d.status == "done" {
        format!("\"{}\" akan diunduh lagi dari awal dan file lama akan ditimpa.", d.filename)
    } else {
        format!("\"{}\" akan diunduh lagi dari awal.", d.filename)
    };
    ST.with(|st| st.borrow_mut().pending = Pending::Redo(id.to_string()));
    open_dialog(ui, "Unduh ulang?", &text, "", "Unduh ulang", false, true);
}

// ---------- Host untuk UI Slint ----------

#[derive(Default)]
struct Shared {
    latest: Mutex<Option<Vec<Download>>>,
    scheduled: AtomicBool,
}

pub struct SlintHost {
    ui: Mutex<Weak<MainWindow>>,
    shared: Arc<Shared>,
}

impl SlintHost {
    pub fn new(ui: Weak<MainWindow>) -> Arc<SlintHost> {
        Arc::new(SlintHost { ui: Mutex::new(ui), shared: Arc::new(Shared::default()) })
    }
    fn weak(&self) -> Weak<MainWindow> {
        self.ui.lock().unwrap().clone()
    }
}

impl Host for SlintHost {
    fn downloads_changed(&self, list: Vec<Download>) {
        *self.shared.latest.lock().unwrap() = Some(list);
        // gabungkan pembaruan beruntun menjadi satu pekerjaan di thread UI
        if !self.shared.scheduled.swap(true, Ordering::SeqCst) {
            let shared = self.shared.clone();
            let w = self.weak();
            let _ = slint::invoke_from_event_loop(move || {
                shared.scheduled.store(false, Ordering::SeqCst);
                let list = shared.latest.lock().unwrap().take();
                if let (Some(list), Some(ui)) = (list, w.upgrade()) {
                    apply_list(&ui, list);
                }
            });
        }
    }

    fn tools_progress(&self, text: String) {
        let _ = slint::invoke_from_event_loop(move || crate::dialogs::on_tools_progress(&text));
    }

    fn download_done(&self, id: &str) {
        let id = id.to_string();
        let _ = slint::invoke_from_event_loop(move || crate::dialogs::on_done(&id));
    }

    fn open_new_dialog(&self) {
        let w = self.weak();
        let _ = slint::invoke_from_event_loop(move || {
            if w.upgrade().is_none() {
                return;
            }
            let req = core().pending.lock().unwrap().take();
            match req {
                Some(r) if r.media.is_some() => crate::dialogs::open_media(r),
                r => crate::dialogs::open_new(r),
            }
        });
    }

    fn open_media_dialog(&self) {
        self.open_new_dialog();
    }

    fn show_main(&self) {
        let w = self.weak();
        let _ = slint::invoke_from_event_loop(move || {
            if let Some(ui) = w.upgrade() {
                show_window(&ui);
            }
        });
    }
}

// ---------- pasang callback ----------

fn selected_or_all(only: &dyn Fn(&str) -> bool) -> Vec<String> {
    ST.with(|st| {
        let s = st.borrow();
        s.items
            .iter()
            .filter(|d| (s.sel.is_empty() || s.sel.contains(&d.id)) && only(&d.status))
            .map(|d| d.id.clone())
            .collect()
    })
}

fn selected_ids() -> Vec<String> {
    ST.with(|st| {
        let s = st.borrow();
        s.items.iter().filter(|d| s.sel.contains(&d.id)).map(|d| d.id.clone()).collect()
    })
}

fn id_at(i: i32) -> Option<String> {
    ST.with(|st| st.borrow().view_ids.get(i as usize).cloned())
}

/// 0 = ikut sistem, 1 = terang, 2 = gelap (dari pengaturan).
pub(crate) fn theme_mode() -> i32 {
    match core().settings.lock().unwrap().theme.as_str() {
        "dark" => 2,
        "light" => 1,
        _ => 0,
    }
}

pub(crate) fn apply_theme_main() {
    if let Some(ui) = MAIN.with(|m| m.borrow().as_ref().and_then(|w| w.upgrade())) {
        ui.global::<ThemeCtl>().set_mode(theme_mode());
    }
}

/// Hitung ulang jendela utama (mis. setelah pengaturan berubah).
pub(crate) fn refresh_main() {
    if let Some(ui) = MAIN.with(|m| m.borrow().as_ref().and_then(|w| w.upgrade())) {
        refresh(&ui);
    }
}

pub fn init(ui: &MainWindow, c: Arc<Core>) {
    let _ = CORE.set(c);
    MAIN.with(|m| *m.borrow_mut() = Some(ui.as_weak()));
    ui.global::<ThemeCtl>().set_mode(theme_mode());

    ST.with(|st| {
        let s = st.borrow();
        ui.set_rows(ModelRc::from(s.rows.clone()));
        ui.set_nav_lib(ModelRc::from(s.nav_lib.clone()));
        ui.set_nav_kind(ModelRc::from(s.nav_kind.clone()));
    });
    apply_list(ui, core().list());
    refresh(ui);

    // sidebar
    let w = ui.as_weak();
    ui.on_nav_lib_clicked(move |i| {
        let key = ["all", "running", "done", "queued"].get(i as usize).copied().unwrap_or("all");
        ST.with(|st| {
            let mut s = st.borrow_mut();
            s.lib = key.into();
            s.kind = "all".into();
        });
        if let Some(ui) = w.upgrade() {
            refresh(&ui);
        }
    });
    let w = ui.as_weak();
    ui.on_nav_kind_clicked(move |i| {
        if let Some(c) = crate::dialogs::all_cats().get(i as usize) {
            ST.with(|st| {
                let mut s = st.borrow_mut();
                s.kind = c.key.clone();
                s.lib = "all".into();
            });
            if let Some(ui) = w.upgrade() {
                refresh(&ui);
            }
        }
    });

    // pilih baris: klik = satu, Ctrl = multi, Shift = rentang
    let w = ui.as_weak();
    ui.on_row_clicked(move |i, ctrl, shift| {
        let Some(id) = id_at(i) else { return };
        ST.with(|st| {
            let mut s = st.borrow_mut();
            if ctrl {
                if !s.sel.remove(&id) {
                    s.sel.insert(id.clone());
                }
                s.anchor = Some(id);
            } else if shift && s.anchor.is_some() {
                let an = s.anchor.clone().unwrap();
                let a = s.view_ids.iter().position(|x| *x == an);
                let b = s.view_ids.iter().position(|x| *x == id);
                if let (Some(a), Some(b)) = (a, b) {
                    let ids: Vec<String> = s.view_ids[a.min(b)..=a.max(b)].to_vec();
                    s.sel.clear();
                    s.sel.extend(ids);
                }
            } else {
                s.sel.clear();
                s.sel.insert(id.clone());
                s.anchor = Some(id);
            }
        });
        if let Some(ui) = w.upgrade() {
            refresh(&ui);
        }
    });

    let w = ui.as_weak();
    ui.on_row_double_clicked(move |i| {
        let Some(id) = id_at(i) else { return };
        if core().get(&id).map(|d| d.status == "done").unwrap_or(false) {
            // klik ganda pada unduhan selesai = buka FILE dengan aplikasi default jenisnya
            // (WinRAR untuk rar/zip, pemutar untuk audio/video, dst). Folder: tombol/menu "Buka folder".
            if let Err(e) = sys::open_file(core(), &id) {
                if let Some(ui) = w.upgrade() {
                    show_alert(&ui, "Tidak bisa dibuka", &e);
                }
            }
        } else {
            crate::dialogs::open_progress(&id);
        }
    });

    let w = ui.as_weak();
    ui.on_row_quick(move |i| {
        let Some(id) = id_at(i) else { return };
        let Some(d) = core().get(&id) else { return };
        match d.status.as_str() {
            "running" => core().pause(&id),
            "done" => {
                if let Err(e) = sys::open_folder(core(), &id) {
                    if let Some(ui) = w.upgrade() {
                        show_alert(&ui, "Tidak bisa dibuka", &e);
                    }
                }
            }
            s if can_resume(s) => engine::start(core(), &id),
            _ => {}
        }
    });

    let w = ui.as_weak();
    ui.on_row_menu(move |i, action| {
        let Some(id) = id_at(i) else { return };
        let Some(ui) = w.upgrade() else { return };
        let alert_err = |r: Result<(), String>| {
            if let Err(e) = r {
                show_alert(&ui, "Tidak bisa dibuka", &e);
            }
        };
        match action.as_str() {
            "open_file" => alert_err(sys::open_file(core(), &id)),
            "open_folder" => alert_err(sys::open_folder(core(), &id)),
            "progress" => crate::dialogs::open_progress(&id),
            "pause" => core().pause(&id),
            "resume" => engine::start(core(), &id),
            "redownload" => ask_redo(&ui, &id),
            "copy_link" => {
                if let Some(d) = core().get(&id) {
                    let _ = arboard::Clipboard::new().and_then(|mut c| c.set_text(d.url));
                }
            }
            "delete" => ask_delete(&ui, vec![id]),
            _ => {}
        }
    });

    // tombol atas
    ui.on_add(move || {
        // tautan di clipboard langsung terisi di dialog Unduhan baru
        let text = arboard::Clipboard::new().ok().and_then(|mut c| c.get_text().ok()).unwrap_or_default();
        let t = text.trim().to_string();
        if t.starts_with("http://") || t.starts_with("https://") {
            crate::dialogs::open_new(Some(NewReq { url: t, ..Default::default() }));
        } else {
            crate::dialogs::open_new(None);
        }
    });
    ui.on_open_settings(move || crate::dialogs::open_settings());
    ui.on_pause_all(move || {
        for id in selected_or_all(&|s| s == "running") {
            core().pause(&id);
        }
    });
    ui.on_resume_all(move || {
        for id in selected_or_all(&can_resume) {
            engine::start(core(), &id);
        }
    });
    let w = ui.as_weak();
    ui.on_delete_selected(move || {
        if let Some(ui) = w.upgrade() {
            ask_delete(&ui, selected_ids());
        }
    });
    let w = ui.as_weak();
    ui.on_select_all(move || {
        ST.with(|st| {
            let mut s = st.borrow_mut();
            let ids = s.view_ids.clone();
            s.sel.extend(ids);
        });
        if let Some(ui) = w.upgrade() {
            refresh(&ui);
        }
    });
    let w = ui.as_weak();
    ui.on_clear_selection(move || {
        let had = ST.with(|st| {
            let mut s = st.borrow_mut();
            let had = !s.sel.is_empty();
            s.sel.clear();
            s.anchor = None;
            had
        });
        if had {
            if let Some(ui) = w.upgrade() {
                refresh(&ui);
            }
        }
    });
    let w = ui.as_weak();
    ui.on_date_filter_clicked(move |k| {
        ST.with(|st| st.borrow_mut().date_filter = k);
        if let Some(ui) = w.upgrade() {
            refresh(&ui);
        }
    });
    let w = ui.as_weak();
    ui.on_sort_clicked(move |k| {
        ST.with(|st| {
            let mut s = st.borrow_mut();
            if s.sort_key == k {
                s.sort_asc = !s.sort_asc; // klik lagi: balik urutan (A-Z <-> Z-A)
            } else {
                s.sort_key = k;
                s.sort_asc = true;
            }
        });
        if let Some(ui) = w.upgrade() {
            refresh(&ui);
        }
    });
    let w = ui.as_weak();
    ui.on_search_changed(move |t| {
        ST.with(|st| st.borrow_mut().q = t.to_lowercase());
        if let Some(ui) = w.upgrade() {
            refresh(&ui);
        }
    });

    // dialog
    let w = ui.as_weak();
    ui.on_dlg_confirm(move |checked| {
        let Some(ui) = w.upgrade() else { return };
        let p = ST.with(|st| std::mem::replace(&mut st.borrow_mut().pending, Pending::None));
        ui.set_dlg_open(false);
        match p {
            Pending::Delete(ids) => {
                ST.with(|st| {
                    let mut s = st.borrow_mut();
                    for id in &ids {
                        s.sel.remove(id);
                    }
                });
                let c = core().clone();
                host::spawn(async move {
                    for id in &ids {
                        c.remove(id, checked).await;
                    }
                });
                refresh(&ui);
            }
            Pending::Redo(id) => {
                if let Err(e) = engine::redownload(core(), &id) {
                    show_alert(&ui, "Tidak bisa mengunduh ulang", &e);
                }
            }
            Pending::None => {}
        }
    });
    let w = ui.as_weak();
    ui.on_dlg_cancel(move || {
        ST.with(|st| st.borrow_mut().pending = Pending::None);
        if let Some(ui) = w.upgrade() {
            ui.set_dlg_open(false);
        }
    });
}
