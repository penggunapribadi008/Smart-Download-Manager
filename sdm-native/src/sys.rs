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
    open_path(&p, false);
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
