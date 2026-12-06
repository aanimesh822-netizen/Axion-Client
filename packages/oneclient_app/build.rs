fn main() {
    // These values are read at compile time so cloud builds can point the app at
    // the repository that actually owns the Axion fork.
    for name in [
        "AXION_RELEASES_URL",
        "AXION_UPDATER_ENDPOINT",
        "AXION_UPDATER_PUBKEY",
    ] {
        println!("cargo:rerun-if-env-changed={name}");
    }

    #[cfg(windows)]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("icons/icon.ico");

        let version = env!("CARGO_PKG_VERSION");
        res.set("CompanyName", "Axion Project");
        res.set("ProductName", "Axion Client");
        res.set("FileDescription", "Axion Client - Minecraft Launcher");
        res.set("LegalCopyright", "© 2026 Axion Project");
        res.set("OriginalFilename", "oneclient_app.exe");
        res.set("InternalName", "oneclient_app");
        res.set("FileVersion", version);
        res.set("ProductVersion", version);

        res.compile()
            .expect("failed to embed Axion Windows resources");
    }
}
