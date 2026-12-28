#![windows_subsystem = "windows"]
use std::{env, fs, os::windows::process::CommandExt, process::Command};
const APP: &[u8] = include_bytes!("Transciptor.exe");
#[link(name = "user32")]
extern "system" {
    fn MessageBoxW(owner: usize, message: *const u16, title: *const u16, style: u32) -> i32;
}
fn message(text: &str, style: u32) -> i32 {
    let text: Vec<_> = text.encode_utf16().chain([0]).collect();
    let title: Vec<_> = "Transciptor 0.1.0".encode_utf16().chain([0]).collect();
    unsafe { MessageBoxW(0, text.as_ptr(), title.as_ptr(), style) }
}
fn install() -> Result<(), String> {
    let dir = std::path::PathBuf::from(env::var_os("LOCALAPPDATA").ok_or("LOCALAPPDATA")?)
        .join("Programs")
        .join("Transciptor");
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let exe = dir.join("Transciptor.exe");
    let tmp = dir.join("Transciptor.new");
    fs::write(&tmp, APP).map_err(|e| e.to_string())?;
    if let Err(e) = fs::rename(&tmp, &exe) {
        let _ = fs::remove_file(tmp);
        return Err(e.to_string());
    }
    let ps = std::path::PathBuf::from(env::var_os("SystemRoot").ok_or("SystemRoot")?)
        .join(r"System32\WindowsPowerShell\v1.0\powershell.exe");
    let out = Command::new(ps)
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            include_str!("install.ps1"),
        ])
        .creation_flags(0x08000000)
        .output()
        .map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).into_owned());
    }
    Ok(())
}
fn main() {
    let pt = unsafe { GetUserDefaultUILanguage() } & 1023 == 22;
    if message(
        if pt {
            "Instalar o Transciptor para seu usuário e criar um atalho no menu Iniciar?\n\nFeche o Transciptor antes de continuar."
        } else {
            "Install Transciptor for your account and create a Start menu shortcut?\n\nClose Transciptor before continuing."
        },
        0x24,
    ) != 6
    {
        return;
    }
    if let Err(e) = install() {
        message(&format!("Installation error / Erro de instalação\n{e}"), 16);
        std::process::exit(1)
    }
    message(
        if pt {
            "Instalação concluída. Abra o Transciptor pelo menu Iniciar."
        } else {
            "Installation complete. Open Transciptor from the Start menu."
        },
        64,
    );
}
#[link(name = "kernel32")]
extern "system" {
    fn GetUserDefaultUILanguage() -> u16;
}
#[test]
fn embedded_payload() {
    assert_eq!(&APP[..2], b"MZ");
    assert_eq!(APP, fs::read("Transciptor.exe").unwrap())
}
