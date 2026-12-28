$ErrorActionPreference = 'Stop'
$dir = Join-Path $env:LOCALAPPDATA 'Programs\Transciptor'
$exe = Join-Path $dir 'Transciptor.exe'
$link = Join-Path ([Environment]::GetFolderPath('Programs')) 'Transciptor.lnk'
$key = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\Transciptor'
if (!(Test-Path -LiteralPath $exe)) { throw 'Missing Transciptor.exe' }
$shortcut = (New-Object -ComObject WScript.Shell).CreateShortcut($link)
$shortcut.TargetPath = $exe
$shortcut.WorkingDirectory = $dir
$shortcut.IconLocation = $exe + ',0'
$shortcut.Save()
$remove = {
    $ErrorActionPreference = 'Stop'
    $dir = Join-Path $env:LOCALAPPDATA 'Programs\Transciptor'
    $exe = Join-Path $dir 'Transciptor.exe'
    $link = Join-Path ([Environment]::GetFolderPath('Programs')) 'Transciptor.lnk'
    if (Test-Path -LiteralPath $exe) { Remove-Item -LiteralPath $exe }
    if (Test-Path -LiteralPath $link) { Remove-Item -LiteralPath $link }
    if ((Test-Path -LiteralPath $dir) -and !(Get-ChildItem -LiteralPath $dir -Force)) { Remove-Item -LiteralPath $dir }
    Remove-Item -LiteralPath 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\Transciptor'
}
$q = [char]34
$cmd = [string]$q + $PSHOME + '\powershell.exe' + $q + ' -NoProfile -NonInteractive -Command ' + $q + ($remove.ToString().Trim() -replace '\r?\n\s*','; ') + $q
New-Item -Path $key -Force | Out-Null
Set-ItemProperty $key DisplayName 'Transciptor'
Set-ItemProperty $key DisplayVersion '0.1.0'
Set-ItemProperty $key DisplayIcon $exe
Set-ItemProperty $key InstallLocation $dir
Set-ItemProperty $key UninstallString $cmd
New-ItemProperty $key NoModify -Value 1 -PropertyType DWord -Force | Out-Null
New-ItemProperty $key NoRepair -Value 1 -PropertyType DWord -Force | Out-Null
