use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=assets/icon/lumedesk.rc");
    println!("cargo:rerun-if-changed=assets/icon/lumedesk.ico");

    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if target_os != "windows" {
        return;
    }

    let target_env = env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();
    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR missing"));

    if target_env == "msvc" {
        let res_path = out_dir.join("lumedesk_res.res");
        let status = Command::new("rc.exe")
            .args(["/nologo", "/fo"])
            .arg(&res_path)
            .args(["/i", "assets/icon", "assets/icon/lumedesk.rc"])
            .status();
        match status {
            Ok(s) if s.success() => {
                println!("cargo:rustc-link-arg-bins={}", res_path.display());
            }
            _ => {
                println!("cargo:warning=rc.exe not found; building without embedded .ico resource");
            }
        }
    } else {
        let obj_path = out_dir.join("lumedesk_res.o");
        let status = Command::new("windres")
            .args([
                "-I",
                "assets/icon",
                "assets/icon/lumedesk.rc",
                "-O",
                "coff",
                "-o",
            ])
            .arg(&obj_path)
            .status();
        match status {
            Ok(s) if s.success() => {
                println!("cargo:rustc-link-arg-bins={}", obj_path.display());
            }
            _ => {
                println!("cargo:warning=windres not found; building without embedded .ico resource");
            }
        }
    }
}
