#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod engine;
mod media;
mod server;

use engine::{Core, Download, NewReq, ProbeInfo, Settings};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::image::Image;
use tauri::{AppHandle, Emitter, Manager, State, WebviewUrl, WebviewWindow, WebviewWindowBuilder, WindowEvent};

// ---------- jendela ----------

fn open_window(app: &AppHandle, label: &str, title: &str, w: f64, h: f64) -> Result<(), String> {
    if let Some(win) = app.get_webview_window(label) {
        let _ = win.show();
        let _ = win.unminimize();
        let _ = win.set_focus();
        return Ok(());
    }
    WebviewWindowBuilder::new(app, label, WebviewUrl::App("dialog.html".into()))
        .title(title)
        .inner_size(w, h)
        .resizable(false)
        .decorations(false)
        .center()
        .focused(true)
        .build()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

/// Dialog unduh video/audio (dibuka dari tombol video di browser atau dari dialog Unduhan baru).
pub fn open_media_window(app: &AppHandle) {
    let existed = app.get_webview_window("media").is_some();
    let _ = open_window(app, "media", "Unduh video", 560.0, 380.0);
    if existed {
        let _ = app.emit("new-request", ());
    }
}

pub fn open_new_window(app: &AppHandle) {
    let existed = app.get_webview_window("new").is_some();
    let _ = open_window(app, "new", "Unduhan baru", 560.0, 320.0);
    if existed {
        let _ = app.emit("new-request", ());
    }
}

// ---------- tray khusus dialog unduhan ----------
// Tray aplikasi ("main") hanya untuk jendela utama. Dialog progres/selesai yang diminimalkan
// punya tray sendiri (ikon hijau) yang hanya ada selama masih ada dialog tersembunyi.

const DLG_TRAY: &str = "dialogs";

fn hidden_dialogs(app: &AppHandle, exclude: Option<&str>) -> Vec<WebviewWindow> {
    app.webview_windows()
        .into_iter()
        .filter(|(label, w)| label != "main" && Some(label.as_str()) != exclude && !w.is_visible().unwrap_or(true))
        .map(|(_, w)| w)
        .collect()
}

/// Tampilkan dialog (progres/selesai) yang disembunyikan ke tray. True jika ada.
fn show_hidden_dialogs(app: &AppHandle) -> bool {
    let list = hidden_dialogs(app, None);
    for w in &list {
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
    }
    sync_dialog_tray_soon(app);
    !list.is_empty()
}

/// Buat/hapus/perbarui tray dialog sesuai jumlah dialog yang tersembunyi.
fn sync_dialog_tray(app: &AppHandle, exclude: Option<&str>) {
    let n = hidden_dialogs(app, exclude).len();
    if n == 0 {
        let _ = app.remove_tray_by_id(DLG_TRAY);
        return;
    }
    let tip = if n == 1 {
        "Smart Download Manager · 1 jendela unduhan disembunyikan".to_string()
    } else {
        format!("Smart Download Manager · {} jendela unduhan disembunyikan", n)
    };
    if let Some(t) = app.tray_by_id(DLG_TRAY) {
        let _ = t.set_tooltip(Some(tip));
        return;
    }
    let build = || -> tauri::Result<()> {
        let show = MenuItem::with_id(app, "dlg_show", "Tampilkan jendela unduhan", true, None::<&str>)?;
        let menu = Menu::with_items(app, &[&show])?;
        let mut b = TrayIconBuilder::with_id(DLG_TRAY)
            .tooltip(tip.clone())
            .menu(&menu)
            .show_menu_on_left_click(false)
            .on_menu_event(|app, event| {
                if event.id.as_ref() == "dlg_show" {
                    show_hidden_dialogs(app);
                }
            })
            .on_tray_icon_event(|tray, event| {
                if let TrayIconEvent::Click {
                    button: MouseButton::Left,
                    button_state: MouseButtonState::Up,
                    ..
                } = event
                {
                    show_hidden_dialogs(tray.app_handle());
                }
            });
        if let Ok(icon) = Image::from_bytes(include_bytes!("../icons/tray-dialog.png")) {
            b = b.icon(icon);
        }
        b.build(app)?;
        Ok(())
    };
    let _ = build();
}

/// Sama seperti sync_dialog_tray, tetapi ditunda sebentar: dipakai dari dalam event tray/jendela
/// supaya ikon tidak dihapus saat callback-nya sendiri masih berjalan.
fn sync_dialog_tray_soon(app: &AppHandle) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(std::time::Duration::from_millis(150)).await;
        sync_dialog_tray(&app, None);
    });
}

fn show_main(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
    }
}

/// Dipanggil engine saat unduhan selesai.
pub fn on_done(app: &AppHandle, id: &str) {
    let show = app
        .state::<Arc<Core>>()
        .settings
        .lock()
        .unwrap()
        .show_done_window;
    // Jika jendela progres masih ada, jendela itu yang menangani tampilan selesai
    // (dimunculkan lagi bila sedang disembunyikan di tray).
    match app.get_webview_window(&format!("progress-{}", id)) {
        Some(w) => {
            if show && !w.is_visible().unwrap_or(true) {
                let _ = w.show();
                let _ = w.set_focus();
                sync_dialog_tray_soon(app);
            }
        }
        None => {
            if show {
                let _ = open_window(app, &format!("done-{}", id), "Unduhan selesai", 520.0, 190.0);
            }
        }
    }
    let _ = app.emit("download-done", id.to_string());
}

fn quit(app: &AppHandle) {
    if let Some(core) = app.try_state::<Arc<Core>>() {
        core.pause_all();
    }
    app.exit(0);
}

// ---------- buka berkas / folder ----------

fn open_path(path: &PathBuf, reveal: bool) {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        use std::process::Command;
        if reveal {
            let _ = Command::new("explorer")
                .raw_arg(format!("/select,\"{}\"", path.display()))
                .spawn();
        } else {
            let _ = Command::new("explorer").arg(path).spawn();
        }
    }
    #[cfg(target_os = "macos")]
    {
        use std::process::Command;
        if reveal {
            let _ = Command::new("open").arg("-R").arg(path).spawn();
        } else {
            let _ = Command::new("open").arg(path).spawn();
        }
    }
    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    {
        use std::process::Command;
        let target = if reveal {
            path.parent().map(|p| p.to_path_buf()).unwrap_or_else(|| path.clone())
        } else {
            path.clone()
        };
        let _ = Command::new("xdg-open").arg(target).spawn();
    }
}

// ---------- command: unduhan ----------

#[tauri::command]
fn list_downloads(core: State<'_, Arc<Core>>) -> Vec<Download> {
    core.list()
}

#[tauri::command]
fn get_download(core: State<'_, Arc<Core>>, id: String) -> Option<Download> {
    core.get(&id)
}

#[tauri::command]
async fn probe_url(
    core: State<'_, Arc<Core>>,
    url: String,
    referer: Option<String>,
    cookies: Option<String>,
) -> Result<ProbeInfo, String> {
    let core = core.inner().clone();
    engine::probe(&core.client, &url, referer.as_deref(), cookies.as_deref()).await
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
async fn add_download(
    app: AppHandle,
    core: State<'_, Arc<Core>>,
    url: String,
    filename: String,
    dir: String,
    category: String,
    start: bool,
    referer: Option<String>,
    cookies: Option<String>,
) -> Result<String, String> {
    let core = core.inner().clone();
    let info = engine::probe(&core.client, &url, referer.as_deref(), cookies.as_deref()).await?;
    let id = core.add(url, filename, dir, category, &info, referer, cookies);
    if start {
        // dialog progres dibuat lebih dulu: unduhan yang selesai sangat cepat tidak lagi membuka dialog "selesai" ganda
        let _ = open_window(&app, &format!("progress-{}", id), "Mengunduh file", 560.0, 256.0);
        engine::start(&core, &id);
    }
    Ok(id)
}

#[tauri::command]
fn pause_download(core: State<'_, Arc<Core>>, id: String) {
    core.pause(&id);
}

#[tauri::command]
fn resume_download(core: State<'_, Arc<Core>>, id: String) {
    engine::start(core.inner(), &id);
}

#[tauri::command]
async fn probe_media(
    core: State<'_, Arc<Core>>,
    url: String,
    referer: Option<String>,
    cookies: Option<String>,
) -> Result<media::MediaInfo, String> {
    let core = core.inner().clone();
    media::probe_cached(&core, &url, referer, cookies).await
}

// PENTING: harus async. Command sinkron berjalan di thread utama, dan membuat jendela baru dari sana
// membuat Windows membeku (jendela putih "Not Responding").
#[tauri::command]
#[allow(clippy::too_many_arguments)]
async fn add_media(
    app: AppHandle,
    core: State<'_, Arc<Core>>,
    url: String,
    title: String,
    dir: String,
    category: String,
    kind: String,
    quality: u32,
    start: bool,
    referer: Option<String>,
    cookies: Option<String>,
) -> Result<String, String> {
    let core = core.inner().clone();
    let id = core.add_media(url, title, dir, category, kind, quality, referer, cookies);
    if start {
        let _ = open_window(&app, &format!("progress-{}", id), "Mengunduh file", 560.0, 256.0);
        engine::start(&core, &id);
    }
    Ok(id)
}

/// Dari dialog Unduhan baru: lanjutkan sebagai unduhan video/audio.
#[tauri::command]
async fn open_media_dialog(app: AppHandle, core: State<'_, Arc<Core>>, url: String, kind: String) -> Result<(), String> {
    *core.pending.lock().unwrap() = Some(NewReq {
        url,
        filename: None,
        referer: None,
        cookies: None,
        media: Some(kind),
        title: None,
    });
    open_media_window(&app);
    Ok(())
}

#[tauri::command]
fn redownload(core: State<'_, Arc<Core>>, id: String) -> Result<(), String> {
    engine::redownload(core.inner(), &id)
}

// ---------- jalankan saat Windows menyala (Registry HKCU\...\Run) ----------
const RUN_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
const RUN_NAME: &str = "Smart Download Manager";

#[tauri::command]
fn get_autostart() -> bool {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        use std::process::Command;
        return Command::new("reg")
            .args(["query", RUN_KEY, "/v", RUN_NAME])
            .creation_flags(0x0800_0000)
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false);
    }
    #[cfg(not(target_os = "windows"))]
    {
        false
    }
}

#[tauri::command]
fn set_autostart(enable: bool) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        use std::process::Command;
        let out = if enable {
            let exe = std::env::current_exe().map_err(|e| e.to_string())?;
            let val = format!("\"{}\" --minimized", exe.to_string_lossy());
            Command::new("reg")
                .args(["add", RUN_KEY, "/v", RUN_NAME, "/t", "REG_SZ", "/d", &val, "/f"])
                .creation_flags(0x0800_0000)
                .output()
        } else {
            Command::new("reg")
                .args(["delete", RUN_KEY, "/v", RUN_NAME, "/f"])
                .creation_flags(0x0800_0000)
                .output()
        }
        .map_err(|e| e.to_string())?;
        // menghapus entri yang memang tidak ada bukan kesalahan
        if !out.status.success() && enable {
            return Err("Gagal mengatur jalankan saat Windows menyala.".to_string());
        }
        Ok(())
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = enable;
        Ok(())
    }
}

#[tauri::command]
async fn remove_download(
    core: State<'_, Arc<Core>>,
    id: String,
    delete_file: bool,
) -> Result<(), String> {
    let core = core.inner().clone();
    core.remove(&id, delete_file).await;
    Ok(())
}

#[tauri::command]
fn open_file(core: State<'_, Arc<Core>>, id: String) -> Result<(), String> {
    let d = core.get(&id).ok_or("Unduhan tidak ditemukan.")?;
    let p = PathBuf::from(&d.dir).join(&d.filename);
    if !p.exists() {
        return Err(if Path::new(&d.dir).exists() {
            "File sudah dipindahkan atau dihapus dari folder ini.".to_string()
        } else {
            "Folder tujuan sudah dipindahkan atau dihapus.".to_string()
        });
    }
    open_path(&p, false);
    Ok(())
}

#[tauri::command]
fn open_folder(core: State<'_, Arc<Core>>, id: String) -> Result<(), String> {
    let d = core.get(&id).ok_or("Unduhan tidak ditemukan.")?;
    let dir = PathBuf::from(&d.dir);
    let p = dir.join(&d.filename);
    if !dir.exists() {
        return Err("Folder tujuan sudah dipindahkan atau dihapus.".to_string());
    }
    if d.status == "done" {
        if !p.exists() {
            return Err("File sudah dipindahkan atau dihapus dari folder ini.".to_string());
        }
        open_path(&p, true);
    } else {
        open_path(&dir, false);
    }
    Ok(())
}

#[tauri::command]
fn default_temp_dir() -> String {
    engine::default_temp_dir().to_string_lossy().to_string()
}

#[tauri::command]
fn default_dir_for(category: String) -> String {
    engine::default_dir(&category)
}

/// Ikon asli file (.exe/.msi) lewat Windows; hasil berupa data URI PNG.
#[cfg(target_os = "windows")]
fn icon_b64(path: &PathBuf) -> Option<String> {
    use std::os::windows::process::CommandExt;
    use std::process::Command;
    if !path.exists() {
        return None;
    }
    let script = "Add-Type -AssemblyName System.Drawing; $i=[System.Drawing.Icon]::ExtractAssociatedIcon($env:SDM_ICON_PATH); if($i){$b=$i.ToBitmap(); $m=New-Object System.IO.MemoryStream; $b.Save($m,[System.Drawing.Imaging.ImageFormat]::Png); [Convert]::ToBase64String($m.ToArray())}";
    let out = Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-WindowStyle", "Hidden", "-Command", script])
        .env("SDM_ICON_PATH", path)
        .creation_flags(0x0800_0000)
        .output()
        .ok()?;
    let txt = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if txt.len() < 20 {
        None
    } else {
        Some(format!("data:image/png;base64,{}", txt))
    }
}

#[tauri::command]
async fn file_icon(core: State<'_, Arc<Core>>, id: String) -> Result<Option<String>, String> {
    let d = match core.get(&id) {
        Some(d) => d,
        None => return Ok(None),
    };
    let path = PathBuf::from(&d.dir).join(&d.filename);
    #[cfg(target_os = "windows")]
    {
        let r = tauri::async_runtime::spawn_blocking(move || icon_b64(&path))
            .await
            .map_err(|e| e.to_string())?;
        Ok(r)
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = path;
        Ok(None)
    }
}

#[tauri::command]
fn category_for(filename: String) -> String {
    engine::category_of(&filename).to_string()
}

// ---------- command: jendela ----------

#[tauri::command]
async fn open_new_dialog(app: AppHandle, core: State<'_, Arc<Core>>, url: Option<String>) -> Result<(), String> {
    if let Some(u) = url {
        *core.pending.lock().unwrap() = Some(NewReq {
            url: u,
            ..Default::default()
        });
    }
    open_new_window(&app);
    Ok(())
}

#[tauri::command]
fn take_pending_new(core: State<'_, Arc<Core>>) -> Option<NewReq> {
    core.pending.lock().unwrap().take()
}

#[tauri::command]
async fn open_progress(app: AppHandle, id: String) -> Result<(), String> {
    open_window(&app, &format!("progress-{}", id), "Mengunduh file", 560.0, 256.0)
}

#[tauri::command]
async fn open_done(app: AppHandle, id: String) -> Result<(), String> {
    open_window(&app, &format!("done-{}", id), "Unduhan selesai", 520.0, 190.0)
}

#[tauri::command]
async fn open_settings(app: AppHandle) -> Result<(), String> {
    open_window(&app, "settings", "Pengaturan", 720.0, 520.0)
}

#[tauri::command]
fn win_resize(window: tauri::WebviewWindow, w: f64, h: f64) {
    let _ = window.set_size(tauri::Size::Logical(tauri::LogicalSize { width: w, height: h }));
}

/// Pemilih folder bawaan Windows (lewat PowerShell). Mengembalikan None jika dibatalkan.
#[cfg(target_os = "windows")]
fn pick_folder_win(title: Option<String>, start: Option<String>) -> Option<String> {
    use std::os::windows::process::CommandExt;
    use std::process::Command;
    let script = "[Console]::OutputEncoding=[System.Text.Encoding]::UTF8; Add-Type -AssemblyName System.Windows.Forms; [System.Windows.Forms.Application]::EnableVisualStyles(); $o=New-Object System.Windows.Forms.Form; $o.TopMost=$true; $o.ShowInTaskbar=$false; $o.Opacity=0; $o.StartPosition='CenterScreen'; $o.Show(); $f=New-Object System.Windows.Forms.FolderBrowserDialog; $f.Description=$env:SDM_PICK_TITLE; $f.ShowNewFolderButton=$true; if($env:SDM_PICK_START -and (Test-Path $env:SDM_PICK_START)){$f.SelectedPath=$env:SDM_PICK_START}; if($f.ShowDialog($o) -eq 'OK'){Write-Output $f.SelectedPath}; $o.Close()";
    let out = Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-WindowStyle", "Hidden", "-Command", script])
        .env("SDM_PICK_TITLE", title.unwrap_or_default())
        .env("SDM_PICK_START", start.unwrap_or_default())
        .creation_flags(0x0800_0000)
        .output()
        .ok()?;
    let txt = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if txt.is_empty() {
        None
    } else {
        Some(txt)
    }
}

#[tauri::command]
async fn pick_folder(title: Option<String>, start: Option<String>) -> Result<Option<String>, String> {
    #[cfg(target_os = "windows")]
    {
        let r = tauri::async_runtime::spawn_blocking(move || pick_folder_win(title, start))
            .await
            .map_err(|e| e.to_string())?;
        Ok(r)
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = (title, start);
        Ok(None)
    }
}

// ---------- ekstensi browser ----------

fn ext_files() -> Vec<(&'static str, &'static [u8])> {
    vec![
        ("manifest.json", &include_bytes!("../../extensions/chromium/manifest.json")[..]),
        ("background.js", &include_bytes!("../../extensions/chromium/background.js")[..]),
        ("content.js", &include_bytes!("../../extensions/chromium/content.js")[..]),
        ("popup.html", &include_bytes!("../../extensions/chromium/popup.html")[..]),
        ("popup.js", &include_bytes!("../../extensions/chromium/popup.js")[..]),
        ("options.html", &include_bytes!("../../extensions/chromium/options.html")[..]),
        ("options.js", &include_bytes!("../../extensions/chromium/options.js")[..]),
        ("icon16.png", &include_bytes!("../../extensions/chromium/icon16.png")[..]),
        ("icon48.png", &include_bytes!("../../extensions/chromium/icon48.png")[..]),
        ("icon128.png", &include_bytes!("../../extensions/chromium/icon128.png")[..]),
    ]
}

// Isi dengan alamat halaman ekstensi di toko setelah dipublikasikan, supaya pemasangan cukup 1 klik.
const CHROME_STORE_URL: &str = "";
const EDGE_STORE_URL: &str = "";

fn open_in_browser(exe: &str, url: &str) {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        use std::process::Command;
        let _ = Command::new("cmd")
            .args(["/C", "start", "", exe, url])
            .creation_flags(0x0800_0000)
            .spawn();
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = (exe, url);
    }
}

/// Tulis berkas ekstensi ke folder data aplikasi dan kembalikan path-nya.
fn prepare_ext(core: &Core) -> Result<PathBuf, String> {
    let dir = core.data_dir.join("extension");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    for (name, bytes) in ext_files() {
        std::fs::write(dir.join(name), bytes).map_err(|e| format!("Gagal menulis {}: {}", name, e))?;
    }
    Ok(dir)
}

/// Buka folder ekstensi di Explorer (selalu berisi versi terbaru), supaya pengguna tidak perlu mencarinya.
#[tauri::command]
fn open_extension_folder(core: State<'_, Arc<Core>>) -> Result<String, String> {
    let dir = prepare_ext(&core)?;
    open_path(&dir, false);
    Ok(dir.to_string_lossy().to_string())
}

/// Pasang ekstensi: buka halaman toko jika sudah ada (1 klik), kalau belum siapkan folder ekstensi
/// dan buka halaman ekstensi browser. Pairing token berjalan otomatis lewat server lokal.
#[tauri::command]
fn install_extension(core: State<'_, Arc<Core>>, browser: String) -> Result<String, String> {
    let store = match browser.as_str() {
        "edge" => EDGE_STORE_URL,
        "brave" | "chrome" => CHROME_STORE_URL,
        _ => "",
    };
    let exe = match browser.as_str() {
        "edge" => "msedge",
        "brave" => "brave",
        _ => "chrome",
    };
    if !store.is_empty() {
        open_in_browser(exe, store);
        return Ok("store".to_string());
    }
    let dir = prepare_ext(&core)?;
    let page = match browser.as_str() {
        "edge" => "edge://extensions",
        "brave" => "brave://extensions",
        _ => "chrome://extensions",
    };
    open_in_browser(exe, page);
    Ok(dir.to_string_lossy().to_string())
}

#[tauri::command]
fn win_minimize(window: tauri::WebviewWindow) {
    let _ = window.minimize();
}

/// Minimize dialog ke tray dialog (ikon tersendiri, terpisah dari tray aplikasi).
#[tauri::command]
async fn win_hide(app: AppHandle, window: tauri::WebviewWindow) {
    let _ = window.hide();
    sync_dialog_tray(&app, None);
}

#[tauri::command]
fn win_close(window: tauri::WebviewWindow) {
    let _ = window.close();
}

#[tauri::command]
fn win_toggle_max(window: tauri::WebviewWindow) {
    if window.is_maximized().unwrap_or(false) {
        let _ = window.unmaximize();
    } else {
        let _ = window.maximize();
    }
}

// ---------- command: pengaturan ----------

#[tauri::command]
fn get_settings(core: State<'_, Arc<Core>>) -> Settings {
    core.settings.lock().unwrap().clone()
}

#[tauri::command]
fn save_settings(app: AppHandle, core: State<'_, Arc<Core>>, settings: Settings) {
    let mut s = settings;
    s.connections = s.connections.clamp(1, 32);
    s.speed_kbps = s.speed_kbps.clamp(1, 10_000_000);
    s.temp_dir = s.temp_dir.trim().to_string();
    core.save_settings(s);
    let _ = app.emit("settings-changed", ());
}

#[tauri::command]
fn get_token(core: State<'_, Arc<Core>>) -> String {
    core.token.clone()
}

// ---------- tray ----------

fn setup_tray(app: &AppHandle) -> tauri::Result<()> {
    let open = MenuItem::with_id(app, "open", "Buka Smart Download Manager", true, None::<&str>)?;
    let pause_all = MenuItem::with_id(app, "pause_all", "Jeda semua", true, None::<&str>)?;
    let resume_all = MenuItem::with_id(app, "resume_all", "Lanjutkan semua", true, None::<&str>)?;
    let quit_i = MenuItem::with_id(app, "quit", "Keluar", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&open, &pause_all, &resume_all, &quit_i])?;

    let mut builder = TrayIconBuilder::with_id("main")
        .tooltip("Smart Download Manager")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "open" => show_main(app),
            "pause_all" => {
                if let Some(c) = app.try_state::<Arc<Core>>() {
                    c.pause_all();
                }
            }
            "resume_all" => {
                if let Some(c) = app.try_state::<Arc<Core>>() {
                    engine::resume_all(c.inner());
                }
            }
            "quit" => quit(app),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                // tray aplikasi hanya membuka jendela utama (dialog unduhan punya tray sendiri)
                show_main(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    builder.build(app)?;
    Ok(())
}

fn main() {
    // Data WebView2 di %LOCALAPPDATA%\Smart Download Manager\WebView2 (bukan folder bernama identifier)
    if let Some(d) = dirs::data_local_dir() {
        let p = d.join("Smart Download Manager").join("WebView2");
        let _ = std::fs::create_dir_all(&p);
        std::env::set_var("WEBVIEW2_USER_DATA_FOLDER", &p);
    }
    tauri::Builder::default()
        // Satu proses saja: membuka ulang aplikasi hanya menampilkan jendela yang sudah ada.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            show_main(app);
        }))
        .setup(|app| {
            let handle = app.handle().clone();
            let core = Core::new(&handle);
            app.manage(core.clone());
            engine::spawn_ticker(core.clone());
            server::start(core, handle.clone());
            setup_tray(&handle)?;
            // Dijalankan otomatis saat Windows menyala (--minimized): langsung ke tray tanpa membuka jendela
            if !std::env::args().any(|a| a == "--minimized") {
                show_main(&handle);
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::Destroyed = event {
                if window.label() != "main" {
                    sync_dialog_tray(window.app_handle(), Some(window.label()));
                }
            }
            if let WindowEvent::CloseRequested { api, .. } = event {
                if window.label() == "main" {
                    let to_tray = window
                        .app_handle()
                        .state::<Arc<Core>>()
                        .settings
                        .lock()
                        .unwrap()
                        .close_to_tray;
                    if to_tray {
                        api.prevent_close();
                        let _ = window.hide();
                    } else {
                        quit(window.app_handle());
                    }
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            list_downloads,
            get_download,
            probe_url,
            add_download,
            pause_download,
            redownload,
            probe_media,
            add_media,
            open_media_dialog,
            get_autostart,
            set_autostart,
            resume_download,
            remove_download,
            open_file,
            open_folder,
            default_temp_dir,
            open_extension_folder,
            default_dir_for,
            category_for,
            file_icon,
            open_new_dialog,
            take_pending_new,
            open_progress,
            open_done,
            open_settings,
            win_minimize,
            win_resize,
            pick_folder,
            install_extension,
            win_hide,
            win_close,
            win_toggle_max,
            get_settings,
            save_settings,
            get_token
        ])
        .run(tauri::generate_context!())
        .expect("gagal menjalankan Smart Download Manager");
}
