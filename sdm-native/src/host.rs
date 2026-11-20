//! Jembatan antara core (engine/media/server) dan UI.
//! Core tidak tahu UI apa yang dipakai: ia hanya memanggil `Host`.
//! Di v0.5.0 UI-nya Slint; untuk uji tanpa tampilan ada `CliHost` di main.rs.

use crate::engine::Download;
use std::future::Future;
use std::sync::OnceLock;
use tokio::runtime::Handle;
use tokio::task::JoinHandle;

pub trait Host: Send + Sync + 'static {
    /// Daftar unduhan berubah (dipanggil sering; UI sebaiknya menggabungkan pembaruan).
    fn downloads_changed(&self, list: Vec<Download>);
    /// Teks progres pemasangan alat (yt-dlp, ffmpeg, deno).
    fn tools_progress(&self, text: String);
    /// Satu unduhan selesai.
    fn download_done(&self, id: &str);
    /// Ekstensi meminta dialog "Unduhan baru" (data ada di `Core::pending`).
    fn open_new_dialog(&self);
    /// Ekstensi meminta dialog "Unduh video" (data ada di `Core::pending`).
    fn open_media_dialog(&self);
    /// Instance kedua meminta jendela utama ditampilkan (lewat GET /show).
    fn show_main(&self);
}

static RT: OnceLock<Handle> = OnceLock::new();

/// Dipanggil sekali di awal program, dari dalam runtime tokio.
pub fn init_runtime(h: Handle) {
    let _ = RT.set(h);
}

fn rt() -> &'static Handle {
    RT.get().expect("runtime tokio belum diinisialisasi (panggil host::init_runtime)")
}

pub fn spawn<F>(f: F) -> JoinHandle<F::Output>
where
    F: Future + Send + 'static,
    F::Output: Send + 'static,
{
    rt().spawn(f)
}

pub fn spawn_blocking<F, R>(f: F) -> JoinHandle<R>
where
    F: FnOnce() -> R + Send + 'static,
    R: Send + 'static,
{
    rt().spawn_blocking(f)
}
