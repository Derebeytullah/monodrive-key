fn main() {
    println!("cargo:rerun-if-changed=assets/logo.ico");
    // Embed the icon into the .exe when building on Windows.
    #[cfg(windows)]
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/logo.ico");
        res.compile().expect("failed to embed Windows resources");
    }
}
