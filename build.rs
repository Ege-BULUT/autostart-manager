fn main() {
    println!("cargo:rerun-if-changed=assets/app.ico");
    println!("cargo:rerun-if-changed=assets/app.manifest");
    let manifest = "assets/app.manifest";
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon_with_id("assets/app.ico", "1")
            .set_manifest_file(manifest)
            .set("ProductName", "AutoStart Manager")
            .set("FileDescription", "AutoStart Manager")
            .set("CompanyName", "KabutoGames")
            .set("LegalCopyright", "© 2026 KabutoGames")
            .set("OriginalFilename", "AutoStartManager.exe")
            .set("InternalName", "AutoStartManager");
        res.compile().expect("Windows resources");
    }
}
