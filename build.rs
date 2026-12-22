use std::{env, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=design");
    let out = env::var("OUT_DIR").unwrap();
    let status = Command::new("cmd.exe")
        .args(["/d", "/c", "design\\build.cmd"])
        .status()
        .expect("MSVC build environment");
    assert!(
        status.success(),
        "Could not compile the presentation library"
    );
    println!("cargo:rustc-link-search=native={out}");
    println!("cargo:rustc-link-lib=static=island_design");
}
