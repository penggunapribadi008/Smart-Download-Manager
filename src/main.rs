//! SDM native (v0.5.0-dev). Tahap 3b: jendela utama, tray, dan semua dialog (Unduhan baru, Progres, Selesai, Unduh video, Pengaturan).
#![cfg_attr(all(not(debug_assertions), target_os = "windows"), windows_subsystem = "windows")]

mod dialogs;
mod engine;
mod ext;
mod host;
mod media;
mod peicon;
mod server;
mod sys;
mod tags;
mod ui;
mod update;

use slint::ComponentHandle;
use std::sync::Mutex;
use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};

fn tray_icon_image() -> Option<Icon> {
    let img = image::load_from_memory(include_bytes!("../icons/icon.png")).ok()?.to_rgba8();
    let (w, h) = img.dimensions();
    Icon::from_rgba(img.into_raw(), w, h).ok()
}

/// Minta instance yang sudah berjalan menampilkan jendelanya.
fn ping_existing(port: u16) {
    use std::io::{Read, Write};
    use std::net::{SocketAddr, TcpStream};
    use std::time::Duration;
    let addr: SocketAddr = ([127, 0, 0, 1], port).into();
    if let Ok(mut s) = TcpStream::connect_timeout(&addr, Duration::from_millis(800)) {
        let _ = s.set_read_timeout(Some(Duration::from_millis(800)));
        let _ = s.write_all(b"GET /show HTTP/1.0\r\nHost: 127.0.0.1\r\n\r\n");
        let mut buf = [0u8; 64];
        let _ = s.read(&mut buf);
    }
}

fn main() {
    let rt = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .expect("gagal membuat runtime");
    host::init_runtime(rt.handle().clone());

    let window = ui::MainWindow::new().expect("gagal membuat jendela");
    let host = ui::SlintHost::new(window.as_weak());
    let core = {
        let _g = rt.enter();
        engine::Core::new(host)
    };

    // Satu instance saja: jika port server sudah dipakai, tampilkan jendela instance lama lalu keluar.
    ui::init(&window, core.clone());
    if !server::start(core.clone()) {
        let port = core.settings.lock().unwrap().port;
        ping_existing(port);
        return;
    }
    {
        let _g = rt.enter();
        engine::spawn_ticker(core.clone());
    }

    // pembaruan otomatis (cek rilis GitHub di latar belakang)
    dialogs::start_auto_update();

    // ---- tray ----
    let m_open = MenuItem::new("Buka Smart Download Manager", true, None);
    let m_pause = MenuItem::new("Jeda semua", true, None);
    let m_resume = MenuItem::new("Lanjutkan semua", true, None);
    let m_quit = MenuItem::new("Keluar", true, None);
    let menu = Menu::new();
    let _ = menu.append_items(&[&m_open, &m_pause, &m_resume, &PredefinedMenuItem::separator(), &m_quit]);
    let (id_open, id_pause, id_resume, id_quit) =
        (m_open.id().clone(), m_pause.id().clone(), m_resume.id().clone(), m_quit.id().clone());

    // Weak dibungkus Mutex supaya handler memenuhi Send + Sync
    let w = Mutex::new(window.as_weak());
    let c = core.clone();
    MenuEvent::set_event_handler(Some(move |e: MenuEvent| {
        let (w, c) = (w.lock().unwrap().clone(), c.clone());
        let id = e.id;
        // handler harus Fn: klon id ke dalam closure agar tidak dipindahkan keluar
        let (id_open, id_pause, id_resume, id_quit) =
            (id_open.clone(), id_pause.clone(), id_resume.clone(), id_quit.clone());
        let _ = slint::invoke_from_event_loop(move || {
            if id == id_open {
                if let Some(ui) = w.upgrade() {
                    ui::show_window(&ui);
                }
            } else if id == id_pause {
                c.pause_all();
            } else if id == id_resume {
                engine::resume_all(&c);
            } else if id == id_quit {
                c.pause_all();
                let _ = slint::quit_event_loop();
            }
        });
    }));
    let w = Mutex::new(window.as_weak());
    TrayIconEvent::set_event_handler(Some(move |e: TrayIconEvent| {
        if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = e {
            let w = w.lock().unwrap().clone();
            let _ = slint::invoke_from_event_loop(move || {
                if let Some(ui) = w.upgrade() {
                    ui::show_window(&ui);
                }
            });
        }
    }));
    let mut tb = TrayIconBuilder::new().with_tooltip("Smart Download Manager").with_menu(Box::new(menu));
    if let Some(ic) = tray_icon_image() {
        tb = tb.with_icon(ic);
    }
    let _tray = tb.build().ok();

    // ---- tutup jendela: ke tray atau keluar sesuai pengaturan ----
    let c = core.clone();
    window.window().on_close_requested(move || {
        if !c.settings.lock().unwrap().close_to_tray {
            c.pause_all();
            let _ = slint::quit_event_loop();
        }
        slint::CloseRequestResponse::HideWindow
    });

    // Dijalankan otomatis saat Windows menyala (--minimized): langsung ke tray
    if !std::env::args().any(|a| a == "--minimized") {
        let _ = window.show();
    }

    let _ = slint::run_event_loop_until_quit();
    core.pause_all();
    core.persist();
}
