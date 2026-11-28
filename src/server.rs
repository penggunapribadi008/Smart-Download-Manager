//! Server lokal untuk ekstensi browser. Hanya mendengarkan 127.0.0.1,
//! hanya menerima Origin ekstensi, dan permintaan unduhan wajib membawa token.

use crate::engine::{Core, NewReq};
use std::io::Cursor;
use std::sync::Arc;
use tiny_http::{Header, Method, Request, Response, Server};

fn h(k: &str, v: &str) -> Header {
    Header::from_bytes(k.as_bytes(), v.as_bytes()).unwrap()
}

fn json(status: u16, body: &str) -> Response<Cursor<Vec<u8>>> {
    Response::from_string(body)
        .with_status_code(status)
        .with_header(h("Content-Type", "application/json"))
        .with_header(h("Access-Control-Allow-Origin", "*"))
        .with_header(h("Access-Control-Allow-Headers", "Content-Type, X-SDM-Token"))
        .with_header(h("Access-Control-Allow-Methods", "GET, POST, OPTIONS"))
}

/// Mengembalikan false jika port sudah dipakai (artinya aplikasi sudah berjalan).
pub fn start(core: Arc<Core>) -> bool {
    let port = core.settings.lock().unwrap().port;
    let server = match Server::http(("127.0.0.1", port)) {
        Ok(s) => s,
        Err(_) => return false,
    };
    std::thread::spawn(move || {
        for req in server.incoming_requests() {
            handle(&core, req);
        }
    });
    true
}

fn handle(core: &Arc<Core>, mut req: Request) {
    let method = req.method().clone();
    let full = req.url().to_string();
    let path = full.split('?').next().unwrap_or("").to_string();

    let mut token = String::new();
    let mut origin = String::new();
    for hd in req.headers() {
        let name = hd.field.as_str().as_str().to_ascii_lowercase();
        if name == "x-sdm-token" {
            token = hd.value.as_str().to_string();
        } else if name == "origin" {
            origin = hd.value.as_str().to_string();
        }
    }

    // Tolak permintaan dari halaman web biasa; hanya ekstensi yang boleh.
    let from_extension = origin.starts_with("chrome-extension://")
        || origin.starts_with("moz-extension://")
        || origin.starts_with("extension://");
    if !origin.is_empty() && !from_extension {
        let _ = req.respond(json(403, "{\"error\":\"origin tidak diizinkan\"}"));
        return;
    }

    if method == Method::Options {
        let _ = req.respond(json(204, ""));
        return;
    }

    // Instance kedua aplikasi meminta jendela utama ditampilkan.
    if method == Method::Get && path == "/show" {
        core.host.show_main();
        let _ = req.respond(json(200, "{\"ok\":true}"));
        return;
    }

    if method == Method::Get && path == "/ping" {
        let _ = req.respond(json(200, "{\"app\":\"Smart Download Manager\",\"ok\":true}"));
        return;
    }

    // Pairing otomatis: ekstensi meminta token dari aplikasi yang sedang berjalan.
    // Hanya asal ekstensi (atau tanpa Origin) yang bisa sampai di sini; halaman web sudah ditolak di atas.
    if method == Method::Get && path == "/pair" {
        let body = format!("{{\"token\":\"{}\"}}", core.token);
        let _ = req.respond(json(200, &body));
        return;
    }

    // Pemanasan info video: balasan langsung "ok", pembacaan berjalan di latar belakang.
    if method == Method::Post && path == "/prefetch" {
        if token != core.token {
            let _ = req.respond(json(401, "{\"error\":\"token salah\"}"));
            return;
        }
        let mut body = String::new();
        let _ = req.as_reader().read_to_string(&mut body);
        if let Ok(r) = serde_json::from_str::<NewReq>(&body) {
            if let Some(u) = &r.ua {
                crate::media::set_ua(u);
            }
            if r.url.starts_with("http://") || r.url.starts_with("https://") {
                crate::host::spawn(crate::media::prefetch(core.clone(), r.url, r.referer, r.cookies));
            }
        }
        let _ = req.respond(json(200, "{\"ok\":true}"));
        return;
    }

    if method == Method::Post && (path == "/download" || path == "/media") {
        if token != core.token {
            let _ = req.respond(json(401, "{\"error\":\"token salah\"}"));
            return;
        }
        let mut body = String::new();
        let _ = req.as_reader().read_to_string(&mut body);
        match serde_json::from_str::<NewReq>(&body) {
            Ok(mut r) if r.url.starts_with("http://") || r.url.starts_with("https://") => {
                if let Some(u) = &r.ua {
                    crate::media::set_ua(u);
                }
                // /media = tombol video di browser: unduh sebagai mp4/mp3 lewat yt-dlp
                if path == "/media" && r.media.is_none() {
                    r.media = Some("mp4".to_string());
                }
                // Buang permintaan yang sama dalam 5 detik (mencegah dialog/unduhan ganda)
                let key = format!("{}|{}", r.media.clone().unwrap_or_default(), r.url);
                let dup = {
                    let mut last = core.last_req.lock().unwrap();
                    let is_dup = matches!(&*last, Some((u, t)) if *u == key && t.elapsed() < std::time::Duration::from_secs(5));
                    if !is_dup {
                        *last = Some((key, std::time::Instant::now()));
                    }
                    is_dup
                };
                if !dup {
                    let is_media = r.media.is_some();
                    *core.pending.lock().unwrap() = Some(r);
                    if is_media {
                        core.host.open_media_dialog();
                    } else {
                        core.host.open_new_dialog();
                    }
                }
                let _ = req.respond(json(200, "{\"ok\":true}"));
            }
            _ => {
                let _ = req.respond(json(400, "{\"error\":\"permintaan tidak valid\"}"));
            }
        }
        return;
    }

    let _ = req.respond(json(404, "{\"error\":\"tidak ditemukan\"}"));
}
