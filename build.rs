use std::{env, fs, path::PathBuf};

const WINDOWS_LIBS: &[&str] = &["SDL3.dll", "SDL3_image.dll"];

fn main() {
    println!("cargo:rerun-if-changed=build.rs");

    // Use the *target* OS (correct when cross-compiling), not the host.
    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();

    if target_os != "windows" {
        // Linux (incl. NixOS): link against system/Nix-provided SDL3.
        return;
    }

    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let libs = manifest.join("libs");
    println!("cargo:rustc-link-search=native={}", libs.display());

    // OUT_DIR = target/<profile>/build/<pkg>-<hash>/out
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());
    let profile_dir = out.ancestors().nth(3).unwrap();

    for dll in WINDOWS_LIBS {
        let src = libs.join(dll);
        let dst = profile_dir.join(dll);

        println!("cargo:rerun-if-changed={}", src.display());

        if let Err(e) = fs::copy(&src, &dst) {
            println!(
                "cargo:warning=failed to copy {} -> {}: {e}",
                src.display(),
                dst.display()
            );
        }
    }
}
