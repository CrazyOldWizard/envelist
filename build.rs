fn main() {
    println!("cargo:rerun-if-changed=assets/icons/envelist.ico");

    #[cfg(windows)]
    {
        let mut resource = winresource::WindowsResource::new();
        resource.set_icon("assets/icons/envelist.ico");
        resource.set("ProductName", "Envelist");
        resource.set("FileDescription", "Envelist — plain notes and todos");
        resource.set("LegalCopyright", "© 2026 Ben Haycraft");
        if let Err(err) = resource.compile() {
            // A missing icon must not break the build.
            eprintln!("envelist: could not embed the Windows icon: {err}");
        }
    }
}
