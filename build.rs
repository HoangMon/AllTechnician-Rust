fn main() {
    #[cfg(windows)]
    {
        // Embed application icon and UAC requireAdministrator + PerMonitorV2 DPI manifest
        // into the Windows executable.
        if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
            let mut res = winres::WindowsResource::new();
            res.set_icon("assets/app.ico");
            // Only embed requireAdministrator manifest in release builds so `cargo test` can run non-elevated.
            if std::env::var("PROFILE").as_deref() == Ok("release") {
                res.set_manifest_file("assets/app.manifest");
            }
            res.set("ProductName", "AllTechnician");
            res.set("FileDescription", "AllTechnician — Windows Technician 1-Click Toolkit");
            res.set("CompanyName", "Tuấn Minh");
            res.set("LegalCopyright", "Copyright (c) 2026 Tuấn Minh — https://github.com/HoangMon");
            if let Err(e) = res.compile() {
                println!("cargo:warning=winres failed (icon/manifest skipped): {}", e);
            }
        }
    }
}
