use std::{
    env, fs,
    io::Read,
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::atomic::{AtomicBool, Ordering},
    thread,
    time::{Duration, SystemTime},
};

pub type Result<T> = std::result::Result<T, String>;
pub fn shell() -> Command {
    let mut c = Command::new("powershell.exe");
    c.creation_flags(0x08000000).args([
        "-NoProfile",
        "-NonInteractive",
        "-STA",
        "-Command",
        "[Console]::OutputEncoding=[Text.UTF8Encoding]::new(); $ErrorActionPreference='Stop';",
    ]);
    c
}
pub fn dialog(save: bool) -> Result<Vec<PathBuf>> {
    let code = if save {
        r#"$d=New-Object Windows.Forms.SaveFileDialog; $d.Filter='Texto|*.txt'; $d.FileName='Transcrição.txt'"#
    } else {
        r#"$d=New-Object Windows.Forms.OpenFileDialog; $d.Multiselect=$true; $d.Filter='Áudio e vídeo|*.mp3;*.wav;*.ogg;*.opus;*.m4a;*.aac;*.flac;*.wma;*.mp4;*.mov;*.webm;*.mkv;*.avi;*.mpeg;*.mpg;*.3gp;*.m4v;*.ts;*.wmv;*.amr;*.aiff;*.mka;*.oga;*.flv|Todos|*.*'"#
    };
    let out=shell().arg(format!("Add-Type -AssemblyName System.Windows.Forms; {code}; if ($d.ShowDialog() -eq 'OK') {{ $d.FileNames }}")).output().map_err(err)?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).into_owned());
    }
    Ok(String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(PathBuf::from)
        .collect())
}
fn err(e: std::io::Error) -> String {
    e.to_string()
}
fn run(c: &mut Command, stop: &AtomicBool) -> Result<()> {
    if stop.load(Ordering::Relaxed) {
        return Err("Cancelado".into());
    }
    let mut child = c
        .creation_flags(0x08000000)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(err)?;
    let mut pipe = child.stderr.take().unwrap();
    let log = thread::spawn(move || {
        let mut buf = Vec::new();
        let _ = pipe.read_to_end(&mut buf);
        buf
    });
    loop {
        if stop.load(Ordering::Relaxed) {
            let _ = child.kill();
            let _ = child.wait();
            return Err("Cancelado".into());
        }
        if let Some(status) = child.try_wait().map_err(err)? {
            if status.success() {
                return Ok(());
            }
            let bytes = log.join().unwrap_or_default();
            let msg = String::from_utf8_lossy(&bytes);
            return Err(format!(
                "{status} • {}",
                msg.trim().chars().take(450).collect::<String>()
            ));
        }
        thread::sleep(Duration::from_millis(100))
    }
}
struct Scratch(PathBuf);
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn scratch() -> Result<Scratch> {
    let path = env::temp_dir().join(format!(
        "transciptor-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&path).map_err(err)?;
    Ok(Scratch(path))
}
fn component(kind: &str, name: &str, stop: &AtomicBool, stage: &dyn Fn(&str)) -> Result<PathBuf> {
    let base = PathBuf::from(env::var_os("LOCALAPPDATA").ok_or("LOCALAPPDATA ausente")?)
        .join("Transciptor")
        .join(kind);
    let file = base.join(name);
    if file.is_file() {
        return Ok(file);
    }
    if kind != "model" {
        if let Some(paths) = env::var_os("PATH") {
            for dir in env::split_paths(&paths).filter(|d| d.is_absolute()) {
                let exe = dir.join(name);
                if exe.is_file()
                    && (kind != "ffmpeg" || run(Command::new(&exe).arg("-version"), stop).is_ok())
                {
                    return Ok(exe);
                }
            }
        }
    }
    stage(&format!("Baixando e verificando {name}…"));
    fs::create_dir_all(&base).map_err(err)?;
    let tmp = scratch()?;
    run(
        shell()
            .env("TC_DEST", &file)
            .env("TC_WORK", &tmp.0)
            .env("TC_TOOL", kind)
            .arg(include_str!("setup.ps1")),
        stop,
    )
    .map_err(|e| {
        format!(
            "Instalação de {name} falhou. Verifique a conexão ou instale em {}. {e}",
            base.display()
        )
    })?;
    if !file.is_file() {
        return Err(format!("{name} não encontrado"));
    }
    Ok(file)
}
fn clean(raw: &str) -> String {
    raw.trim_start_matches('\u{feff}')
        .lines()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}
pub fn transcribe(
    path: &Path,
    lang: &str,
    model: &str,
    stop: &AtomicBool,
    stage: impl Fn(&str),
) -> Result<String> {
    if !path.is_file() {
        return Err("Arquivo não encontrado".into());
    }
    let ff = component("ffmpeg", "ffmpeg.exe", stop, &stage)?;
    let whisper = component("whisper", "whisper-cli.exe", stop, &stage)?;
    let weights = component("model", &format!("ggml-{model}.bin"), stop, &stage)?;
    let tmp = scratch()?;
    stage("Extraindo áudio…");
    run(
        Command::new(ff)
            .current_dir(&tmp.0)
            .args(["-nostdin", "-v", "error", "-i"])
            .arg(path)
            .args([
                "-map",
                "0:a:0",
                "-vn",
                "-ac",
                "1",
                "-ar",
                "16000",
                "-c:a",
                "pcm_s16le",
                "audio.wav",
            ]),
        stop,
    )
    .map_err(|e| format!("Não foi possível ler a faixa de áudio. {e}"))?;
    stage("Transcrevendo com Whisper…");
    run(
        Command::new(whisper)
            .current_dir(&tmp.0)
            .arg("-m")
            .arg(weights)
            .args([
                "-l",
                lang,
                "-f",
                "audio.wav",
                "-otxt",
                "-of",
                "result",
                "-nt",
            ]),
        stop,
    )
    .map_err(|e| format!("Whisper falhou. {e}"))?;
    let text = clean(&fs::read_to_string(tmp.0.join("result.txt")).map_err(err)?);
    if text.is_empty() {
        Err("Nenhuma fala detectada. Tente escolher o idioma.".into())
    } else {
        Ok(text)
    }
}
#[test]
fn normalize() {
    assert_eq!(clean("\u{feff} Olá!\r\n  \n  世界  \n"), "Olá! 世界");
    assert!(clean(" \n").is_empty())
}
#[test]
fn cancelled() {
    assert!(
        run(&mut Command::new("nonexistent"), &AtomicBool::new(true))
            .unwrap_err()
            .contains("Cancelado")
    )
}
#[test]
fn powershell_setup_parses_offline() {
    let tmp = scratch().unwrap();
    let output=shell().env("TC_TOOL","test").env("TC_WORK",&tmp.0)
        .arg(include_str!("setup.ps1")).arg("; Add-Type -AssemblyName System.Windows.Forms; $d=New-Object Windows.Forms.OpenFileDialog; $d.Dispose(); Write-Output 'Ação'").output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout).trim(), "Ação");
}
