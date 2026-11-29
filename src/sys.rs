//! Fungsi sistem: buka berkas/folder di Windows Explorer.

use crate::engine::Core;
use std::path::{Path, PathBuf};

pub fn open_path(path: &PathBuf, reveal: bool) {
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
        let mut c = Command::new("open");
        if reveal {
            c.arg("-R");
        }
        let _ = c.arg(path).spawn();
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

/// Buka berkas dengan aplikasi bawaan Windows untuk jenisnya (mis. .rar/.zip -> WinRAR bila itu
/// aplikasi default). Memakai ShellExecute "open", sama seperti klik ganda di Explorer, bukan
/// `explorer.exe <berkas>` yang untuk arsip (zip dll.) justru menjelajah isinya sebagai folder.
pub fn open_default(path: &PathBuf) {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::ffi::OsStrExt;
        #[link(name = "shell32")]
        extern "system" {
            fn ShellExecuteW(hwnd: isize, op: *const u16, file: *const u16, params: *const u16, dir: *const u16, show: i32) -> isize;
        }
        let op: Vec<u16> = "open".encode_utf16().chain(std::iter::once(0)).collect();
        let file: Vec<u16> = path.as_os_str().encode_wide().chain(std::iter::once(0)).collect();
        let dir: Vec<u16> = path
            .parent()
            .map(|p| p.as_os_str().encode_wide().chain(std::iter::once(0)).collect())
            .unwrap_or_else(|| vec![0u16]);
        // hasil <= 32 berarti gagal (mis. belum ada aplikasi untuk jenis ini): tampilkan di Explorer saja
        let r = unsafe { ShellExecuteW(0, op.as_ptr(), file.as_ptr(), std::ptr::null(), dir.as_ptr(), 1) };
        if r <= 32 {
            // cadangan: "start" milik cmd; terakhir baru tampilkan di Explorer
            use std::os::windows::process::CommandExt;
            let ok = std::process::Command::new("cmd")
                .args(["/C", "start", ""])
                .arg(path)
                .creation_flags(0x0800_0000)
                .spawn()
                .is_ok();
            if !ok {
                open_path(path, true);
            }
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        open_path(path, false);
    }
}

/// Jalankan installer pembaruan secara senyap (`/S`). Memakai ShellExecute "open" supaya Windows
/// menampilkan permintaan izin administrator (UAC); `Command` biasa gagal untuk installer yang minta admin.
/// Kembali `Ok` hanya bila installer benar-benar dijalankan (UAC disetujui).
pub fn run_installer(path: &Path) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::ffi::OsStrExt;
        #[link(name = "shell32")]
        extern "system" {
            fn ShellExecuteW(hwnd: isize, op: *const u16, file: *const u16, params: *const u16, dir: *const u16, show: i32) -> isize;
        }
        let wide = |s: &std::ffi::OsStr| -> Vec<u16> { s.encode_wide().chain(std::iter::once(0)).collect() };
        let op: Vec<u16> = "open".encode_utf16().chain(std::iter::once(0)).collect();
        let params: Vec<u16> = "/S".encode_utf16().chain(std::iter::once(0)).collect();
        let file = wide(path.as_os_str());
        let dir = path.parent().map(|p| wide(p.as_os_str()));
        let dir_ptr = dir.as_ref().map(|d| d.as_ptr()).unwrap_or(std::ptr::null());
        let r = unsafe { ShellExecuteW(0, op.as_ptr(), file.as_ptr(), params.as_ptr(), dir_ptr, 1) };
        if r <= 32 {
            return Err(format!(
                "Installer pembaruan tidak bisa dijalankan (kode {}). Izin administrator mungkin ditolak.",
                r
            ));
        }
        Ok(())
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = path;
        Err("Pembaruan otomatis hanya tersedia di Windows.".to_string())
    }
}

/// Ikon aplikasi default untuk sebuah ekstensi (mis. ".rar" -> ikon WinRAR). `None` bila aplikasi
/// defaultnya Explorer / belum ada / bukan Windows; pemanggil lalu memakai ikon bawaan (oranye).
pub fn assoc_icon(ext: &str) -> Option<crate::peicon::Rgba> {
    #[cfg(target_os = "windows")]
    {
        use std::ffi::c_void;
        #[repr(C)]
        struct ShFileInfo {
            h_icon: isize,
            i_icon: i32,
            attrs: u32,
            display: [u16; 260],
            type_name: [u16; 80],
        }
        #[repr(C)]
        struct IconInfo {
            f_icon: i32,
            x_hot: u32,
            y_hot: u32,
            hbm_mask: isize,
            hbm_color: isize,
        }
        #[repr(C)]
        struct Bitmap {
            bm_type: i32,
            bm_width: i32,
            bm_height: i32,
            bm_width_bytes: i32,
            bm_planes: u16,
            bm_bits_pixel: u16,
            bm_bits: *mut c_void,
        }
        #[repr(C)]
        struct BmiHeader {
            size: u32,
            width: i32,
            height: i32,
            planes: u16,
            bit_count: u16,
            compression: u32,
            size_image: u32,
            x_ppm: i32,
            y_ppm: i32,
            clr_used: u32,
            clr_important: u32,
        }
        #[repr(C)]
        struct BmInfo {
            header: BmiHeader,
            colors: [u32; 4],
        }
        #[link(name = "shell32")]
        extern "system" {
            fn SHGetFileInfoW(path: *const u16, attrs: u32, info: *mut ShFileInfo, size: u32, flags: u32) -> usize;
        }
        #[link(name = "shlwapi")]
        extern "system" {
            fn AssocQueryStringW(flags: u32, s: u32, assoc: *const u16, extra: *const u16, out: *mut u16, len: *mut u32) -> i32;
        }
        #[link(name = "user32")]
        extern "system" {
            fn GetIconInfo(icon: isize, info: *mut IconInfo) -> i32;
            fn DestroyIcon(icon: isize) -> i32;
            fn GetDC(hwnd: isize) -> isize;
            fn ReleaseDC(hwnd: isize, dc: isize) -> i32;
        }
        #[link(name = "gdi32")]
        extern "system" {
            fn GetObjectW(h: isize, c: i32, pv: *mut c_void) -> i32;
            fn GetDIBits(dc: isize, bm: isize, start: u32, lines: u32, bits: *mut c_void, bmi: *mut BmInfo, usage: u32) -> i32;
            fn DeleteObject(h: isize) -> i32;
        }
        let w = |s: &str| -> Vec<u16> { s.encode_utf16().chain(std::iter::once(0)).collect() };
        let ext_w = w(ext);
        // 1) siapa aplikasi default-nya? (ASSOCSTR_EXECUTABLE = 2)
        let mut buf = [0u16; 520];
        let mut len: u32 = buf.len() as u32;
        let open = w("open");
        let hr = unsafe { AssocQueryStringW(0, 2, ext_w.as_ptr(), open.as_ptr(), buf.as_mut_ptr(), &mut len) };
        if hr != 0 {
            return None; // tidak ada aplikasi (pengelola zip bawaan Windows juga masuk sini)
        }
        let n = buf.iter().position(|&c| c == 0).unwrap_or(0);
        let exe = String::from_utf16_lossy(&buf[..n]).to_lowercase();
        if exe.is_empty() || exe.ends_with("explorer.exe") {
            return None;
        }
        // 2) ikon jenis berkas itu (SHGFI_ICON | SHGFI_USEFILEATTRIBUTES | SHGFI_LARGEICON)
        let mut info: ShFileInfo = unsafe { std::mem::zeroed() };
        let r = unsafe {
            SHGetFileInfoW(ext_w.as_ptr(), 0x80, &mut info, std::mem::size_of::<ShFileInfo>() as u32, 0x100 | 0x10)
        };
        if r == 0 || info.h_icon == 0 {
            return None;
        }
        let hicon = info.h_icon;
        // 3) HICON -> piksel RGBA
        let mut out: Option<crate::peicon::Rgba> = None;
        unsafe {
            let mut ii: IconInfo = std::mem::zeroed();
            if GetIconInfo(hicon, &mut ii) != 0 {
                if ii.hbm_color != 0 {
                    let mut bm: Bitmap = std::mem::zeroed();
                    if GetObjectW(ii.hbm_color, std::mem::size_of::<Bitmap>() as i32, &mut bm as *mut Bitmap as *mut c_void) != 0
                        && bm.bm_width > 0
                        && bm.bm_height > 0
                    {
                        let (wd, ht) = (bm.bm_width as usize, bm.bm_height as usize);
                        let mk = || {
                            let mut b: BmInfo = std::mem::zeroed();
                            b.header.size = std::mem::size_of::<BmiHeader>() as u32;
                            b.header.width = wd as i32;
                            b.header.height = -(ht as i32); // atas ke bawah
                            b.header.planes = 1;
                            b.header.bit_count = 32;
                            b
                        };
                        let dc = GetDC(0);
                        let mut color = vec![0u8; wd * ht * 4];
                        let mut bi = mk();
                        let ok = GetDIBits(dc, ii.hbm_color, 0, ht as u32, color.as_mut_ptr() as *mut c_void, &mut bi, 0);
                        if ok != 0 {
                            // ikon tanpa kanal alpha: ambil transparansi dari bitmap mask
                            if color.chunks_exact(4).all(|p| p[3] == 0) {
                                let mut mask = vec![0u8; wd * ht * 4];
                                let mut bm2 = mk();
                                if ii.hbm_mask != 0
                                    && GetDIBits(dc, ii.hbm_mask, 0, ht as u32, mask.as_mut_ptr() as *mut c_void, &mut bm2, 0) != 0
                                {
                                    for (c, m) in color.chunks_exact_mut(4).zip(mask.chunks_exact(4)) {
                                        c[3] = if m[0] == 0 { 255 } else { 0 };
                                    }
                                } else {
                                    for c in color.chunks_exact_mut(4) {
                                        c[3] = 255;
                                    }
                                }
                            }
                            // BGRA -> RGBA
                            for p in color.chunks_exact_mut(4) {
                                p.swap(0, 2);
                            }
                            out = Some(crate::peicon::Rgba { w: wd as u32, h: ht as u32, px: color });
                        }
                        ReleaseDC(0, dc);
                    }
                }
                if ii.hbm_color != 0 {
                    DeleteObject(ii.hbm_color);
                }
                if ii.hbm_mask != 0 {
                    DeleteObject(ii.hbm_mask);
                }
            }
            DestroyIcon(hicon);
        }
        out
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = ext;
        None
    }
}

pub fn open_file(core: &Core, id: &str) -> Result<(), String> {
    let d = core.get(id).ok_or("Unduhan tidak ditemukan.")?;
    let p = PathBuf::from(&d.dir).join(&d.filename);
    if !p.exists() {
        return Err(if Path::new(&d.dir).exists() {
            "File sudah dipindahkan atau dihapus dari folder ini.".to_string()
        } else {
            "Folder tujuan sudah dipindahkan atau dihapus.".to_string()
        });
    }
    open_default(&p);
    Ok(())
}

pub fn open_folder(core: &Core, id: &str) -> Result<(), String> {
    let d = core.get(id).ok_or("Unduhan tidak ditemukan.")?;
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

// ---------- jalankan saat Windows menyala (Registry HKCU\...\Run) ----------

const RUN_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
const RUN_NAME: &str = "Smart Download Manager";

pub fn get_autostart() -> bool {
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

pub fn set_autostart(enable: bool) -> Result<(), String> {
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

/// Browser bawaan Windows (hanya Chrome, Brave, Edge) beserta path exe-nya, bila terpasang di lokasi standar.
/// Mengembalikan (jenis, path). Jenis dipakai untuk alamat halaman ekstensi (`chrome://`, `brave://`, `edge://`).
pub fn default_browser() -> Option<(&'static str, std::path::PathBuf)> {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        let out = std::process::Command::new("reg")
            .args([
                "query",
                r"HKCU\Software\Microsoft\Windows\Shell\Associations\UrlAssociations\https\UserChoice",
                "/v",
                "ProgId",
            ])
            .creation_flags(0x0800_0000)
            .output()
            .ok()?;
        let txt = String::from_utf8_lossy(&out.stdout).to_lowercase();
        let (kind, rel) = if txt.contains("chromehtml") {
            ("chrome", r"Google\Chrome\Application\chrome.exe")
        } else if txt.contains("bravehtml") {
            ("brave", r"BraveSoftware\Brave-Browser\Application\brave.exe")
        } else if txt.contains("msedgehtm") {
            ("edge", r"Microsoft\Edge\Application\msedge.exe")
        } else {
            return None;
        };
        for var in ["PROGRAMFILES", "PROGRAMFILES(X86)", "LOCALAPPDATA"] {
            if let Ok(root) = std::env::var(var) {
                let p = std::path::Path::new(&root).join(rel);
                if p.exists() {
                    return Some((kind, p));
                }
            }
        }
        None
    }
    #[cfg(not(target_os = "windows"))]
    {
        None
    }
}

/// Jalankan file exe browser (path lengkap) dengan sebuah alamat. Gagal = diam saja.
pub fn launch_browser(exe: &std::path::Path, url: &str) {
    let _ = std::process::Command::new(exe).arg(url).spawn();
}

pub fn open_in_browser(exe: &str, url: &str) {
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

// ---- bantuan jendela Win32 (untuk daftar kategori yang tampil sebagai jendela terpisah) ----

#[cfg(windows)]
mod w32 {
    #[repr(C)]
    pub struct Pt {
        pub x: i32,
        pub y: i32,
    }
    #[link(name = "user32")]
    extern "system" {
        pub fn FindWindowW(class: *const u16, title: *const u16) -> isize;
        pub fn GetForegroundWindow() -> isize;
        pub fn SetForegroundWindow(h: isize) -> i32;
        pub fn ClientToScreen(h: isize, p: *mut Pt) -> i32;
    }
}

/// Handle jendela berjudul `title` (0 bila tidak ada).
pub fn find_window(title: &str) -> isize {
    #[cfg(windows)]
    {
        let w: Vec<u16> = title.encode_utf16().chain(std::iter::once(0)).collect();
        unsafe { w32::FindWindowW(std::ptr::null(), w.as_ptr()) }
    }
    #[cfg(not(windows))]
    {
        let _ = title;
        0
    }
}

pub fn foreground_window() -> isize {
    #[cfg(windows)]
    unsafe {
        w32::GetForegroundWindow()
    }
    #[cfg(not(windows))]
    0
}

pub fn set_foreground(h: isize) {
    #[cfg(windows)]
    unsafe {
        w32::SetForegroundWindow(h);
    }
    #[cfg(not(windows))]
    let _ = h;
}

/// Titik kiri-atas area klien jendela `h` dalam piksel layar.
pub fn client_origin(h: isize) -> Option<(i32, i32)> {
    #[cfg(windows)]
    {
        if h == 0 {
            return None;
        }
        let mut p = w32::Pt { x: 0, y: 0 };
        let ok = unsafe { w32::ClientToScreen(h, &mut p) };
        if ok != 0 {
            Some((p.x, p.y))
        } else {
            None
        }
    }
    #[cfg(not(windows))]
    {
        let _ = h;
        None
    }
}
