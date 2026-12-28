$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot
cargo build --release --locked
if ($LASTEXITCODE) {throw 'Cargo build failed'}
Copy-Item target\release\transciptor.exe Transciptor.exe
rc.exe /nologo /fo target\setup.res app.rc
if ($LASTEXITCODE) {throw 'Resource compilation failed'}
rustc --edition 2021 -O installer.rs -C link-arg=target\setup.res -o Transciptor-Setup.exe
if ($LASTEXITCODE) {throw 'Installer build failed'}
Get-FileHash Transciptor.exe,Transciptor-Setup.exe -Algorithm SHA256
