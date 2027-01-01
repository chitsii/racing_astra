fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    println!("cargo:rerun-if-changed=assets/astra.ico");
    #[cfg(windows)]
    winresource::WindowsResource::new()
        .set_icon("assets/astra.ico")
        .set("ProductName","ASTRA / AIRBORNE")
        .set("FileDescription","ASTRA / AIRBORNE")
        .set("LegalCopyright","Copyright (c) 2026 chitsii")
        .set("OriginalFilename","ASTRA.exe")
        .compile()
        .expect("could not embed Windows application metadata");
}
