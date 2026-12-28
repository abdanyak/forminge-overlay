fn main() {
    #[cfg(target_os = "windows")]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("../../src-tauri/icons/icon.ico");
        res.set("ProductName", "Forminge Overlay");
        res.set("FileDescription", "Forminge Overlay — Pure Rust Stream Overlay Studio");
        res.set("CompanyName", "Forminge");
        res.set("LegalCopyright", "Copyright (c) 2026 Forminge");
        res.set("InternalName", "FormingeOverlay");
        res.set("OriginalFilename", "FormingeOverlay.exe");
        if let Err(e) = res.compile() {
            println!("cargo:warning=winresource failed: {e}");
        }
    }
}
