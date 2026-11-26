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
            open_path(path, true);
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        open_path(path, false);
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
