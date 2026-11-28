fn main() {
    slint_build::compile("ui/main.slint").unwrap();

    // nomor build dari GitHub Actions (dipakai pembaruan otomatis untuk membandingkan build)
    println!("cargo:rerun-if-env-changed=SDM_BUILD");

    // ikon pada file .exe (hanya saat target Windows)
    println!("cargo:rerun-if-changed=app.rc");
    println!("cargo:rerun-if-changed=icons/icon.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let _ = embed_resource::compile("app.rc", embed_resource::NONE);
    }
}
