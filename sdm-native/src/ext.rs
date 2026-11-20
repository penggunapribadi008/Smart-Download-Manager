//! Ekstensi browser: tulis berkas ekstensi ke folder data lalu buka halaman ekstensi browser.

use crate::engine::Core;
use crate::sys;
use std::path::PathBuf;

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

fn prepare_ext(core: &Core) -> Result<PathBuf, String> {
    let dir = core.data_dir.join("extension");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    for (name, bytes) in ext_files() {
        std::fs::write(dir.join(name), bytes).map_err(|e| format!("Gagal menulis {}: {}", name, e))?;
    }
    Ok(dir)
}

/// Buka folder ekstensi di Explorer (selalu berisi versi terbaru).
pub fn open_folder(core: &Core) -> Result<String, String> {
    let dir = prepare_ext(core)?;
    sys::open_path(&dir, false);
    Ok(dir.to_string_lossy().to_string())
}

/// Hasil "store" bila halaman toko dibuka; selain itu path folder ekstensi yang harus dimuat manual.
pub fn install(core: &Core, browser: &str) -> Result<String, String> {
    let store = match browser {
        "edge" => EDGE_STORE_URL,
        "brave" | "chrome" => CHROME_STORE_URL,
        _ => "",
    };
    let exe = match browser {
        "edge" => "msedge",
        "brave" => "brave",
        _ => "chrome",
    };
    if !store.is_empty() {
        sys::open_in_browser(exe, store);
        return Ok("store".to_string());
    }
    let dir = prepare_ext(core)?;
    let page = match browser {
        "edge" => "edge://extensions",
        "brave" => "brave://extensions",
        _ => "chrome://extensions",
    };
    sys::open_in_browser(exe, page);
    Ok(dir.to_string_lossy().to_string())
}
