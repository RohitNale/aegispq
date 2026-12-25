fn main() {
    println!("cargo:rerun-if-changed=assets/favicon.ico");
    println!("cargo:rerun-if-changed=Cargo.toml");

    #[cfg(windows)]
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut resource = winresource::WindowsResource::new();
        resource
            .set_icon("assets/favicon.ico")
            .set("ProductName", "AegisPQ")
            .set(
                "FileDescription",
                "Offline-first post-quantum SSH key auditor, generator, host manager, and encrypted secret vault",
            )
            .set("InternalName", "aegispq")
            .set("OriginalFilename", "aegispq.exe")
            .set("LegalCopyright", "Copyright (c) AegisPQ contributors (MIT License)");
        resource
            .compile()
            .expect("failed to embed AegisPQ Windows resources");
    }
}
