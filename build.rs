fn main() {
    println!("cargo:rerun-if-changed=assets/omnivectors.ico");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut resource = winres::WindowsResource::new();

        resource.set_icon("assets/omnivectors.ico");
        resource.set("ProductName", "Omnivectors");
        resource.set("FileDescription", "Omnivectors Visualizer");
        resource.set("OriginalFilename", "omnivectors.exe");

        resource
            .compile()
            .expect("Windows resource compilation failed");
    }
}
