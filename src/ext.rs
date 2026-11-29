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
        ("icon16.png", &include_bytes!("../extensions/chromium/icon16.png")[..]),
        ("icon48.png", &include_bytes!("../extensions/chromium/icon48.png")[..]),
        ("icon128.png", &include_bytes!("../extensions/chromium/icon128.png")[..]),
    ]
}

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

/// Buka halaman ekstensi browser bawaan dan tampilkan file .zip ekstensi di Explorer, siap ditarik ke halaman itu.
pub fn open(core: &Core) -> Result<(), String> {
    let zip = prepare_ext(core)?;
    // halaman ekstensi dibuka hanya di browser bawaan yang dikenal (Chrome/Brave/Edge); selain itu cukup file .zip-nya
    if let Some((kind, exe)) = sys::default_browser() {
        sys::launch_browser(&exe, &format!("{}://extensions", kind));
    }
    sys::open_path(&zip, true);
    Ok(())
}
