use std::{env, fs, path::PathBuf, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=packaging/windows/codex-desktop.ico");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let icon = manifest_dir.join("packaging/windows/codex-desktop.ico");
    if !icon.exists() {
        println!("cargo:warning=Windows icon not found: {}", icon.display());
        return;
    }

    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let rc = out_dir.join("codex-desktop.rc");
    let escaped_icon = icon.display().to_string().replace('\\', "\\\\");
    fs::write(&rc, format!("1 ICON \"{escaped_icon}\"\n")).unwrap();

    let target = env::var("TARGET").unwrap_or_default();
    if target.ends_with("windows-gnu") {
        let object = out_dir.join("codex-desktop-res.o");
        let tools: &[&str] = if target.starts_with("x86_64") {
            &["x86_64-w64-mingw32-windres", "windres"]
        } else {
            &["windres"]
        };
        for tool in tools {
            let status = Command::new(tool)
                .arg(&rc)
                .args(["-O", "coff", "-o"])
                .arg(&object)
                .status();
            if status.is_ok_and(|status| status.success()) {
                println!("cargo:rustc-link-arg={}", object.display());
                return;
            }
        }
        println!("cargo:warning=windres not found; Windows exe icon will not be embedded");
        return;
    }

    let res = out_dir.join("codex-desktop.res");
    let status = Command::new("llvm-rc")
        .arg(format!("/FO{}", res.display()))
        .arg(&rc)
        .status();
    if status.is_ok_and(|status| status.success()) {
        println!("cargo:rustc-link-arg={}", res.display());
    } else {
        println!("cargo:warning=llvm-rc not found; Windows exe icon will not be embedded");
    }
}
