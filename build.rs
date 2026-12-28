use std::{env, path::PathBuf, process::Command};
fn main() {
    println!("cargo:rerun-if-changed=app.ico");
    println!("cargo:rerun-if-changed=app.rc");
    if env::var("CARGO_CFG_TARGET_OS").unwrap() != "windows" {
        return;
    }
    let msvc = env::var("CARGO_CFG_TARGET_ENV").unwrap() == "msvc";
    let out =
        PathBuf::from(env::var_os("OUT_DIR").unwrap()).join(if msvc { "app.res" } else { "app.o" });
    let mut command = Command::new(if msvc { "rc.exe" } else { "windres" });
    if msvc {
        command.args(["/nologo", "/fo"]).arg(&out).arg("app.rc");
    } else {
        command.args(["app.rc", "-O", "coff", "-o"]).arg(&out);
    }
    assert!(command
        .status()
        .expect("Install the Windows SDK or windres")
        .success());
    println!("cargo:rustc-link-arg={}", out.display());
}
