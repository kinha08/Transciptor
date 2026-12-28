<img src="logo.png" width="72" alt="">

# Transciptor

[English](README.md) · Português do Brasil

Transforme áudios do WhatsApp, entrevistas e vídeos em texto editável no Windows. O Transciptor foi escrito em Rust e usa o Whisper na CPU. As gravações ficam no seu computador.

[Baixar instalador](https://github.com/kinha08/Transciptor/releases/latest/download/Transciptor-Setup.exe) · [Executável sem instalação](https://github.com/kinha08/Transciptor/releases/latest/download/Transciptor.exe) · [Todas as versões](https://github.com/kinha08/Transciptor/releases)

![Janela do Transciptor com fila de arquivos, seleção de idioma e editor de texto](screenshot.png)

## Instalação no Windows 10 ou 11 x64

- **Instalador** — Feche o aplicativo se estiver aberto, execute `Transciptor-Setup.exe` e confirme. Abra o Transciptor pelo menu Iniciar. A instalação vale para seu usuário do Windows.
- **Sem instalação** — Salve `Transciptor.exe` em uma pasta e abra o arquivo. As duas versões guardam ferramentas e modelos em `%LOCALAPPDATA%\Transciptor`.

Na primeira transcrição, o programa baixa os componentes ausentes e o modelo selecionado. Comece pelo Base (cerca de 148 MB). Small, Medium e Large v3 Turbo exigem mais memória. Reserve cerca de 115 MB temporários por hora de áudio. Depois dos downloads, você pode reutilizar o modelo offline. O programa dispensa chave de API e instalação de Python.

## Como transcrever

1. Arraste os arquivos para a janela ou clique em **Adicionar áudio ou vídeo**. Entre os formatos aceitos estão OGG/Opus, MP3, WAV, FLAC, M4A, MP4, MKV, MOV e WebM. O FFmpeg usa a primeira faixa de áudio.
2. Em **Idioma falado**, deixe **Automático** para detectar o idioma ou escolha a língua da gravação, especialmente em trechos curtos. Selecione o **Modelo Whisper**.
3. Clique em **Transcrever**. A fila processa um arquivo por vez, com a mesma configuração, e pula os que já têm texto. **Cancelar fila** interrompe a tarefa atual e cancela as pendentes.
4. Selecione um arquivo na lista e revise o texto. Use **Copiar texto** ou **Salvar TXT** para exportar em UTF-8. **Salve antes de fechar**. O aplicativo não mantém histórico automático.

## Instalação offline e solução de problemas

Se algum download falhar, coloque as ferramentas e o modelo escolhido dentro de `%LOCALAPPDATA%\Transciptor\`. Mantenha as DLLs que acompanham o executável do Whisper na mesma pasta dele. O programa também aceita ferramentas disponíveis no PATH.

| Caminho relativo | Download |
| --- | --- |
| `whisper\whisper-cli.exe` | [whisper.cpp v1.8.2 x64](https://github.com/ggml-org/whisper.cpp/releases/download/v1.8.2/whisper-bin-x64.zip) |
| `ffmpeg\ffmpeg.exe` | [FFmpeg Essentials](https://www.gyan.dev/ffmpeg/builds/ffmpeg-release-essentials.zip) |
| `model\ggml-base.bin` | [Whisper multilingual GGML](https://huggingface.co/ggerganov/whisper.cpp/tree/main) |

Para outro modelo, use `ggml-small.bin`, `ggml-medium.bin` ou `ggml-large-v3-turbo.bin`. Evite variantes exclusivas para inglês. Se o vídeo ficar sem fala, confira a primeira faixa de áudio.

Para desinstalar, feche o aplicativo e abra **Settings → Apps → Installed apps → Transciptor → Uninstall** ou exclua o executável avulso. Os modelos e ferramentas baixados ficam disponíveis para reutilização.

## Compilar o código

Instale o Rust estável para Windows x64 MSVC, o Visual Studio C++ Build Tools e o Windows SDK. Abra o Developer PowerShell na raiz do projeto e execute os comandos abaixo.

```powershell
cargo test --locked
.\package.ps1
```

O script gera os dois executáveis e exibe os hashes SHA-256.
