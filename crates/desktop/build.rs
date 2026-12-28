fn main() {
    let config = slint_build::CompilerConfiguration::new()
        .embed_resources(slint_build::EmbedResourcesKind::EmbedFiles);
    slint_build::compile_with_config("ui/main.slint", config)
        .expect("Failed to compile Slint UI (ui/main.slint)");

    #[cfg(target_os = "windows")]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("../../src-tauri/icons/icon.ico");
        res.set("ProductName", "Forminge Overlay");
        res.set("FileDescription", "Forminge Overlay — Pure Rust Slint Stream Overlay Studio");
        res.set("CompanyName", "Forminge");
        res.set("LegalCopyright", "Copyright (c) 2026 Forminge");
        res.set("InternalName", "FormingeOverlay");
        res.set("OriginalFilename", "FormingeOverlay.exe");
        if let Err(e) = res.compile() {
            println!("cargo:warning=winresource failed: {e}");
        }
    }
}
