//! Embeds the Blood-rendered application icon and version resource into
//! `stillontask.exe` on Windows via the Windows SDK resource compiler.
//! On non-Windows targets (or hosts without `rc.exe`) the build still succeeds
//! without the resource.

use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn find_rc() -> Option<PathBuf> {
    if let Some(rc) = env::var_os("RC") {
        let path = PathBuf::from(rc);
        if path.is_file() {
            return Some(path);
        }
    }
    let kits = env::var_os("ProgramFiles(x86)").or_else(|| env::var_os("ProgramFiles"))?;
    let bin = PathBuf::from(kits)
        .join("Windows Kits")
        .join("10")
        .join("bin");
    let mut versions: Vec<PathBuf> = fs::read_dir(bin)
        .ok()?
        .filter_map(|entry| entry.ok().map(|e| e.path()))
        .filter(|path| path.is_dir())
        .collect();
    versions.sort();
    versions
        .into_iter()
        .rev()
        .map(|version| version.join("x64").join("rc.exe"))
        .find(|rc| rc.is_file())
}

fn main() {
    println!("cargo:rerun-if-changed=stillon-task.rc");
    println!("cargo:rerun-if-changed=../../assets/logo/stillon-task.ico");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let Some(rc) = find_rc() else {
        println!(
            "cargo:warning=rc.exe not found; stillontask.exe will be built without its icon/version resource"
        );
        return;
    };
    let Some(out_dir) = env::var_os("OUT_DIR").map(PathBuf::from) else {
        return;
    };
    let Some(manifest_dir) = env::var_os("CARGO_MANIFEST_DIR").map(PathBuf::from) else {
        return;
    };
    let resource = out_dir.join("stillon-task.res");
    let status = Command::new(&rc)
        .current_dir(&manifest_dir)
        .arg("/nologo")
        .arg("/fo")
        .arg(&resource)
        .arg("stillon-task.rc")
        .status();
    match status {
        Ok(status) if status.success() => {
            println!("cargo:rustc-link-arg-bins={}", resource.display());
        }
        Ok(status) => panic!("rc.exe failed to compile stillon-task.rc ({status})"),
        Err(err) => panic!("failed to launch rc.exe: {err}"),
    }
}
