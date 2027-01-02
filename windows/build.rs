use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=liteplay.rc");
    println!("cargo:rerun-if-changed=liteplay.ico");

    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if target_os != "windows" {
        return;
    }

    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let res_obj = out_dir.join("liteplay_res.o");

    let windres_candidates = ["x86_64-w64-mingw32-windres", "windres"];
    let mut compiled = false;
    for tool in windres_candidates {
        let status = Command::new(tool)
            .args([
                "-i",
                "liteplay.rc",
                "-o",
                res_obj.to_str().unwrap(),
                "-O",
                "coff",
                "--codepage=65001",
            ])
            .status();
        if let Ok(st) = status {
            if st.success() {
                println!("cargo:rustc-link-arg-bins={}", res_obj.display());
                compiled = true;
                break;
            }
        }
    }

    if !compiled {
        println!(
            "cargo:warning=windres not found; Windows PE icon resource was not embedded (runtime icon fallback remains active)."
        );
    }
}
