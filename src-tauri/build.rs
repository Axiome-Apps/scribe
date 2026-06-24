fn main() {
    // Compile le helper Swift uniquement sur macOS
    #[cfg(target_os = "macos")]
    compile_capture_helper();

    tauri_build::build()
}

#[cfg(target_os = "macos")]
fn compile_capture_helper() {
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    let swift_src = format!("{manifest_dir}/capture_helper.swift");
    let out_bin = format!("{manifest_dir}/capture_helper");

    println!("cargo:rerun-if-changed=capture_helper.swift");

    // Ne recompile que si le source est plus récent que le binaire existant
    if let (Ok(bin_meta), Ok(src_meta)) = (
        std::fs::metadata(&out_bin),
        std::fs::metadata(&swift_src),
    ) {
        if let (Ok(bin_mtime), Ok(src_mtime)) = (bin_meta.modified(), src_meta.modified()) {
            if bin_mtime >= src_mtime {
                return;
            }
        }
    }

    let status = std::process::Command::new("swiftc")
        .args([
            &swift_src,
            "-o",
            &out_bin,
            "-framework",
            "ScreenCaptureKit",
            "-framework",
            "CoreMedia",
            "-framework",
            "Foundation",
        ])
        .status()
        .expect("swiftc introuvable — installer Xcode Command Line Tools");

    if !status.success() {
        panic!("Échec compilation capture_helper.swift");
    }
}
