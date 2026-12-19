fn main() {
    println!("cargo:rustc-check-cfg=cfg(brix_app_store)");
    println!("cargo:rerun-if-env-changed=BRIX_DISTRIBUTION");
    let app_store = std::env::var("BRIX_DISTRIBUTION").as_deref() == Ok("appstore");
    if app_store {
        assert!(std::env::var_os("CARGO_FEATURE_DIRECT_UPDATES").is_none(), "App Store builds must use --no-default-features to exclude the direct updater");
        println!("cargo:rustc-cfg=brix_app_store");
    }
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") {
        use std::{path::PathBuf, process::Command};
        let out = PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
        let object = out.join("download_folder.o");
        let architecture = match std::env::var("CARGO_CFG_TARGET_ARCH").unwrap().as_str() {
            "aarch64" => "arm64",
            _ => "x86_64",
        };
        assert!(Command::new("xcrun")
            .args([
                "clang",
                "-fobjc-arc",
                "-arch",
                architecture,
                "-mmacosx-version-min=12.0",
                "-c",
                "native/download-folder.m",
                "-o"
            ])
            .arg(&object)
            .status()
            .unwrap()
            .success());
        assert!(Command::new("ar")
            .arg("rcs")
            .arg(out.join("libbrix_download_folder.a"))
            .arg(&object)
            .status()
            .unwrap()
            .success());
        println!("cargo:rustc-link-search=native={}", out.display());
        println!("cargo:rustc-link-lib=static=brix_download_folder");
        println!("cargo:rustc-link-lib=framework=AppKit");
        println!("cargo:rustc-link-lib=framework=Foundation");
        println!("cargo:rustc-link-lib=framework=WebKit");
        println!("cargo:rerun-if-changed=native/download-folder.m");
    }
    if !app_store && std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") {
        use std::{path::PathBuf, process::Command};
        let vendor = PathBuf::from("../vendor/sparkle")
            .canonicalize()
            .expect("Run node scripts/prepare-macos-updater.mjs before building for macOS");
        let out = PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
        let architecture = if std::env::var("CARGO_CFG_TARGET_ARCH").unwrap() == "aarch64" {
            "arm64"
        } else {
            "x86_64"
        };
        let object = out.join("brix_updater.o");
        assert!(
            Command::new("xcrun")
                .args([
                    "clang",
                    "-fobjc-arc",
                    "-fmodules",
                    "-fno-autolink",
                    "-arch",
                    architecture,
                    "-mmacosx-version-min=12.0",
                    "-F"
                ])
                .arg(&vendor)
                .arg(format!(
                    "-fmodules-cache-path={}",
                    out.join("clang-modules").display()
                ))
                .args(["-c", "native/updater.m", "-o"])
                .arg(&object)
                .status()
                .unwrap()
                .success(),
            "Updater bridge compilation failed"
        );
        assert!(Command::new("ar")
            .arg("rcs")
            .arg(out.join("libbrix_updater.a"))
            .arg(&object)
            .status()
            .unwrap()
            .success());
        println!("cargo:rustc-link-search=native={}", out.display());
        println!("cargo:rustc-link-lib=static=brix_updater");
        println!("cargo:rustc-link-search=framework={}", vendor.display());
        println!("cargo:rustc-link-lib=framework=Security");
        println!("cargo:rustc-link-lib=framework=Cocoa");
        println!("cargo:rerun-if-changed=native/updater.m");
    }
    tauri_build::build()
}
