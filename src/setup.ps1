$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
$client = New-Object Net.WebClient
$client.Headers['User-Agent'] = 'Transciptor/0.1'
$dest = $env:TC_DEST
$work = $env:TC_WORK
$zip = Join-Path $work 'package.zip'
$stage = Join-Path $work 'unpacked'
function Check-Download($path, $digest) {
    if ($digest -notmatch '^[0-9a-f]{64}$' -or (Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash -ne $digest) {
        throw 'Falha ao verificar a integridade do download.'
    }
}
switch ($env:TC_TOOL) {
    'whisper' {
        $release = Invoke-RestMethod 'https://api.github.com/repos/ggml-org/whisper.cpp/releases/tags/v1.8.2'
        $asset = $release.assets | Where-Object name -eq 'whisper-bin-x64.zip'
        $client.DownloadFile($asset.browser_download_url, $zip)
        Check-Download $zip ($asset.digest -replace '^sha256:', '')
        Expand-Archive -LiteralPath $zip -DestinationPath $stage
        $exe = Get-ChildItem -LiteralPath $stage -Filter whisper-cli.exe -Recurse | Select-Object -First 1
        if (!$exe) { throw 'whisper-cli.exe ausente no pacote' }
        Get-ChildItem -LiteralPath $exe.DirectoryName -Filter *.dll | Copy-Item -Destination (Split-Path $dest)
        Copy-Item -LiteralPath $exe.FullName -Destination $dest
    }
    'ffmpeg' {
        $url = 'https://www.gyan.dev/ffmpeg/builds/ffmpeg-release-essentials.zip'
        $hash = ($client.DownloadString("$url.sha256").Trim() -split '\s+')[0]
        $client.DownloadFile($url, $zip)
        Check-Download $zip $hash
        Expand-Archive -LiteralPath $zip -DestinationPath $stage
        $exe = Get-ChildItem -LiteralPath $stage -Filter ffmpeg.exe -Recurse | Select-Object -First 1
        Copy-Item -LiteralPath $exe.FullName -Destination $dest
    }
    'model' {
        $name = Split-Path $dest -Leaf
        $info = Invoke-RestMethod 'https://huggingface.co/api/models/ggerganov/whisper.cpp?blobs=true'
        $entry = $info.siblings | Where-Object rfilename -eq $name
        $temp = Join-Path $work 'model.part'
        $client.DownloadFile("https://huggingface.co/ggerganov/whisper.cpp/resolve/$($info.sha)/$name", $temp)
        Check-Download $temp $entry.lfs.sha256
        Move-Item -LiteralPath $temp -Destination $dest
    }
}
