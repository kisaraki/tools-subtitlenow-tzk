use std::{env, path::PathBuf, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=assets/subtitlenow.rc");
    println!("cargo:rerun-if-changed=assets/subtitlenow.ico");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let arch = env::var("CARGO_CFG_TARGET_ARCH").expect("Cargo target architecture");
    let compiler = find_msvc_tools::find_windows_sdk(&arch)
        .and_then(|sdk| {
            sdk.path()
                .map(|dir| dir.join("rc.exe"))
                .find(|rc| rc.is_file())
        })
        .unwrap_or_else(|| PathBuf::from("rc.exe"));
    let resource = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo output directory"))
        .join("subtitlenow.res");
    let status = Command::new(compiler)
        .current_dir("assets")
        .args(["/nologo", "/fo"])
        .arg(&resource)
        .arg("subtitlenow.rc")
        .status()
        .expect("Compile the SubtitleNow icon with the Windows SDK resource compiler");
    assert!(status.success(), "Windows icon resource compilation failed");
    println!("cargo:rustc-link-arg={}", resource.display());
}
