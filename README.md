<img src="logo.png" width="72" alt="">

# Transciptor

English · [Português do Brasil](README.pt-BR.md)

Turn voice notes, interviews and videos into editable text on Windows. Transciptor is a Rust desktop app that runs Whisper locally on your CPU. Your recordings stay on your computer. The interface is in Brazilian Portuguese.

[Download installer](https://github.com/kinha08/Transciptor/releases/latest/download/Transciptor-Setup.exe) · [Standalone EXE](https://github.com/kinha08/Transciptor/releases/latest/download/Transciptor.exe) · [All releases](https://github.com/kinha08/Transciptor/releases)

![Transciptor on Windows with file queue, language selector and transcript editor](screenshot.png)

## Install on Windows 10 or 11 x64

- **Installer** — Close any running copy, open `Transciptor-Setup.exe` and confirm. Launch Transciptor from Start. The installer uses your Windows account and creates a Start menu shortcut.
- **Standalone** — Save `Transciptor.exe` to a folder and run it directly. Both versions cache tools and models under `%LOCALAPPDATA%\Transciptor`.

The first transcription downloads missing components and the selected model. Start with Base (about 148 MB). Small, Medium and Large v3 Turbo need more memory. Allow about 115 MB of temporary space per hour of audio. After setup you can reuse the same model offline. No API key or Python installation is required.

## Transcribe a recording

1. Drag files into the window or click **Adicionar áudio ou vídeo**. Common inputs include OGG/Opus, MP3, WAV, FLAC, M4A, MP4, MKV, MOV and WebM. FFmpeg reads the first audio track.
2. Under **Idioma falado**, choose **Automático** for language detection, or select the spoken language for short clips. Choose a model under **Modelo Whisper**.
3. Click **Transcrever**. The queue processes files with empty transcripts one at a time using the same settings. **Cancelar fila** stops the current job and clears pending work.
4. Select a file, review the transcript and use **Copiar texto** to copy or **Salvar TXT** to export UTF-8 text. **Save before closing**. There is no automatic transcript history.

## Offline setup and troubleshooting

If a download fails, place the tools and selected model under `%LOCALAPPDATA%\Transciptor\`. Keep all DLLs from the same directory as the Whisper executable. Tools on PATH are also supported.

| Relative path | Download |
| --- | --- |
| `whisper\whisper-cli.exe` | [whisper.cpp v1.8.2 x64](https://github.com/ggml-org/whisper.cpp/releases/download/v1.8.2/whisper-bin-x64.zip) |
| `ffmpeg\ffmpeg.exe` | [FFmpeg Essentials](https://www.gyan.dev/ffmpeg/builds/ffmpeg-release-essentials.zip) |
| `model\ggml-base.bin` | [Whisper multilingual GGML](https://huggingface.co/ggerganov/whisper.cpp/tree/main) |

For another model, use `ggml-small.bin`, `ggml-medium.bin` or `ggml-large-v3-turbo.bin`. Avoid English-only variants. If a video produces no speech, check its first audio track.

To uninstall, close the app and use **Settings → Apps → Installed apps → Transciptor → Uninstall** or delete the standalone EXE. Cached downloads remain available for reuse.

## Build from source

Use stable Rust for Windows x64 MSVC, Visual Studio C++ Build Tools and the Windows SDK. In Developer PowerShell, run these commands from the project root.

```powershell
cargo test --locked
.\package.ps1
```

The script produces both Windows executables and prints their SHA-256 hashes.
