use std::env;
use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::Command;

fn find_soname(soname: &str) -> Option<PathBuf> {
    for var in &["LIBRARY_PATH", "LD_LIBRARY_PATH"] {
        if let Some(paths) = env::var_os(var) {
            for dir in env::split_paths(&paths) {
                if dir.as_os_str().is_empty() {
                    continue;
                }
                let p = dir.join(soname);
                if p.exists() {
                    return Some(if p.is_absolute() {
                        p
                    } else {
                        fs::canonicalize(&p).unwrap_or(p)
                    });
                }
            }
        }
    }

    let candidates = [
        "/app/lib",
        "/app/lib/x86_64-linux-gnu",
        "/app/lib/aarch64-linux-gnu",
        "/usr/lib/x86_64-linux-gnu",
        "/usr/lib/aarch64-linux-gnu",
        "/usr/lib64",
        "/usr/lib",
        "/usr/local/lib",
        "/lib/x86_64-linux-gnu",
        "/lib/aarch64-linux-gnu",
    ];
    for dir in &candidates {
        let p = Path::new(dir).join(soname);
        if p.exists() {
            return Some(p);
        }
    }

    if let Ok(output) = Command::new("ldconfig").arg("-p").output() {
        let text = String::from_utf8_lossy(&output.stdout);
        for line in text.lines() {
            let trimmed = line.trim();
            if trimmed.starts_with(soname) {
                if let Some((_, rhs)) = trimmed.split_once("=>") {
                    let p = PathBuf::from(rhs.trim());
                    if p.exists() {
                        return Some(p);
                    }
                }
            }
        }
    }

    None
}

fn main() {
    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR not set"));
    let link_dir = out_dir.join("link_libs");
    let _ = fs::remove_dir_all(&link_dir);
    fs::create_dir_all(&link_dir).expect("failed to create link_libs dir");

    let libs = [
        ("gtk-4", "libgtk-4.so.1"),
        ("glib-2.0", "libglib-2.0.so.0"),
        ("gobject-2.0", "libgobject-2.0.so.0"),
        ("gio-2.0", "libgio-2.0.so.0"),
        ("mpv", "libmpv.so.2"),
        ("EGL", "libEGL.so.1"),
        ("GLX", "libGLX.so.0"),
    ];

    for (short, soname) in &libs {
        let target = find_soname(soname).unwrap_or_else(|| {
            panic!("Required runtime library `{soname}` not found on this system");
        });
        let link_path = link_dir.join(format!("lib{short}.so"));
        symlink(&target, &link_path).unwrap_or_else(|e| {
            panic!("Failed to create symlink {:?} -> {:?}: {e}", link_path, target);
        });
        println!("cargo:rustc-link-lib=dylib={short}");
    }

    println!("cargo:rustc-link-search=native={}", link_dir.display());
    println!("cargo:rerun-if-env-changed=LIBRARY_PATH");
    println!("cargo:rerun-if-env-changed=LD_LIBRARY_PATH");
    println!("cargo:rerun-if-changed=build.rs");
}
