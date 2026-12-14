# Builds Langflip from this checkout and installs it for the current user, in place of the running copy,
# with a desktop and a Start menu shortcut and an entry in Settings, Apps.
# Run it with `mise run install` or a double click on Langflip.cmd. The installed exe writes the Run value and the sign in task on its first start.
$ErrorActionPreference = "Stop"

$dir = Join-Path $env:LOCALAPPDATA "Programs\Langflip"
$exe = Join-Path $dir "langflip.exe"
# Use the same stamped Cargo and executable versions as CI.
& (Join-Path $PSScriptRoot 'build-windows.ps1')
$version = (Get-Item 'target\release\langflip.exe').VersionInfo.ProductVersion

# A running copy locks the exe, and two copies would fix each word twice.
Get-Process langflip -ErrorAction SilentlyContinue | Stop-Process -Force
Start-Sleep -Milliseconds 500

New-Item -ItemType Directory -Force $dir | Out-Null
Copy-Item "target\release\langflip.exe" $exe -Force
Copy-Item "scripts\uninstall-windows.ps1" (Join-Path $dir "uninstall.ps1") -Force

$shell = New-Object -ComObject WScript.Shell
foreach ($folder in "Desktop", "Programs") {
    $link = $shell.CreateShortcut((Join-Path ([Environment]::GetFolderPath($folder)) "Langflip.lnk"))
    $link.TargetPath = $exe
    # A double click while Langflip runs opens its settings. The Run value and the sign in task start it with no argument.
    $link.Arguments = "--show"
    $link.WorkingDirectory = $dir
    $link.Description = "Fixes words typed in the wrong keyboard layout"
    $link.Save()
}

# The entry in Settings, Apps, with the uninstaller behind its Uninstall button.
$key = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\Langflip"
New-Item $key -Force | Out-Null
$entry = @{
    DisplayName     = "Langflip"
    DisplayVersion  = $version
    Publisher       = "Workbench Soft"
    DisplayIcon     = $exe
    InstallLocation = $dir
    UninstallString = "powershell -NoProfile -ExecutionPolicy Bypass -File `"$dir\uninstall.ps1`""
}
foreach ($name in $entry.Keys) { Set-ItemProperty $key $name $entry[$name] }
Set-ItemProperty $key EstimatedSize ([int]((Get-Item $exe).Length / 1KB)) -Type DWord
Set-ItemProperty $key NoModify 1 -Type DWord
Set-ItemProperty $key NoRepair 1 -Type DWord

# Its own folder as the working folder, so the running copy doesn't lock the checkout it came from.
Start-Process $exe -WorkingDirectory $dir

Start-Sleep -Seconds 2
if (-not (Get-Process langflip -ErrorAction SilentlyContinue)) { Write-Output "langflip.exe didn't start"; exit 1 }
$run = (Get-ItemProperty "HKCU:\Software\Microsoft\Windows\CurrentVersion\Run" -ErrorAction SilentlyContinue).Langflip
Write-Output "installed $version at $exe"
Write-Output "autostart: $(if ($run) { $run } else { 'off' })"
$task = schtasks.exe /Query /TN Langflip /XML 2>$null | Out-String
Write-Output "sign in task: $(if ($task -match '<Command>(.+)</Command>') { $Matches[1] } else { 'off' })"
