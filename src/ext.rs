//! Ekstensi browser: sediakan ekstensi sebagai satu file .zip lalu buka halaman ekstensi browser.
//! Pengguna menyalakan Mode pengembang dan menarik (drag) file .zip ke halaman ekstensi.

use crate::engine::Core;
use crate::sys;
use std::io::Write;
use std::path::PathBuf;

fn ext_files() -> Vec<(&'static str, &'static [u8])> {
    vec![
        ("manifest.json", &include_bytes!("../extensions/chromium/manifest.json")[..]),
        ("background.js", &include_bytes!("../extensions/chromium/background.js")[..]),
        ("content.js", &include_bytes!("../extensions/chromium/content.js")[..]),
        ("sniff.js", &include_bytes!("../extensions/chromium/sniff.js")[..]),
        ("popup.html", &include_bytes!("../extensions/chromium/popup.html")[..]),
        ("popup.js", &include_bytes!("../extensions/chromium/popup.js")[..]),
        ("options.html", &include_bytes!("../extensions/chromium/options.html")[..]),
        ("options.js", &include_bytes!("../extensions/chromium/options.js")[..]),
        ("icon16.png", &include_bytes!("../extensions/chromium/icon16.png")[..]),
        ("icon48.png", &include_bytes!("../extensions/chromium/icon48.png")[..]),
        ("icon128.png", &include_bytes!("../extensions/chromium/icon128.png")[..]),
    ]
}

// Isi dengan alamat halaman ekstensi di toko setelah dipublikasikan, supaya pemasangan cukup 1 klik.
const CHROME_STORE_URL: &str = "";
const EDGE_STORE_URL: &str = "";

const ZIP_NAME: &str = "SmartDownloadManager-Extension.zip";

/// Tulis ulang file .zip ekstensi ke folder data (selalu dari berkas yang tertanam di aplikasi,
/// jadi pasti versi terbaru). manifest.json berada di akar zip. Mengembalikan path .zip.
fn prepare_ext(core: &Core) -> Result<PathBuf, String> {
    std::fs::create_dir_all(&core.data_dir).map_err(|e| format!("Gagal membuat file ekstensi: {}", e))?;
    let path = core.data_dir.join(ZIP_NAME);
    let f = std::fs::File::create(&path).map_err(|e| format!("Gagal membuat file ekstensi: {}", e))?;
    let mut w = zip::ZipWriter::new(f);
    let opts = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    for (name, bytes) in ext_files() {
        w.start_file(name, opts.clone()).map_err(|e| format!("Gagal menulis {}: {}", name, e))?;
        w.write_all(bytes).map_err(|e| format!("Gagal menulis {}: {}", name, e))?;
    }
    w.finish().map_err(|e| format!("Gagal menyelesaikan file ekstensi: {}", e))?;
    Ok(path)
}

/// Hasil "store" bila halaman toko dibuka; selain itu path file .zip ekstensi yang harus ditarik ke browser.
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
    let zip = prepare_ext(core)?;
    let page = match browser {
        "edge" => "edge://extensions",
        "brave" => "brave://extensions",
        _ => "chrome://extensions",
    };
    sys::open_in_browser(exe, page);
    // file .zip ditampilkan di Explorer supaya bisa langsung ditarik ke halaman ekstensi
    sys::open_path(&zip, true);
    Ok(zip.to_string_lossy().to_string())
}
