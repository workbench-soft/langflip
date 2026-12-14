# Build with the Android-style Sydney date and sequence in both Cargo packages and the exe.
param([string]$Version)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$culture = [Globalization.CultureInfo]::InvariantCulture
if (!$Version) {
    $sydney = [TimeZoneInfo]::ConvertTimeBySystemTimeZoneId([DateTime]::UtcNow, 'AUS Eastern Standard Time')
    $Version = $sydney.ToString('yyyy.MM.dd', $culture) + '.0'
}
if ($Version -cnotmatch '^[2-9][0-9]{3}\.[0-9]{2}\.[0-9]{2}\.(0|[1-9][0-9]*)$') {
    throw "Invalid calendar version: $Version"
}
$date = [DateTime]::ParseExact($Version.Substring(0, 10), 'yyyy.MM.dd', $culture)
$sequence = [UInt16]::Parse($Version.Substring(11), $culture)
$package = "$($date.Year).$($date.Month * 100 + $date.Day).$sequence"

# Restore the checkout after stamping the two manifests used by Cargo.
$manifest = Join-Path $root 'Cargo.toml'
$lockfile = Join-Path $root 'Cargo.lock'
$target = Join-Path $root 'target'
New-Item -ItemType Directory -Force $target | Out-Null
$guard = [IO.File]::Open((Join-Path $target 'version-build.lock'), 'OpenOrCreate', 'ReadWrite', 'None')
$original = @{}
$previousUpdates = $env:LANGFLIP_UPDATE_ENABLED
Push-Location $root
try {
    foreach ($path in @($manifest, $lockfile)) {
        $original[$path] = [IO.File]::ReadAllBytes($path)
    }
    $manifestText = [IO.File]::ReadAllText($manifest)
    $lockText = [IO.File]::ReadAllText($lockfile)
    $manifestPattern = '(?m)(^version = ")[^"]+(")(?=\r?$)'
    $lockPattern = '(?m)(^name = "langflip(?:-core)?"\r?\nversion = ")[^"]+(")(?=\r?$)'
    if ([regex]::Matches($manifestText, $manifestPattern).Count -ne 1 -or
        [regex]::Matches($lockText, $lockPattern).Count -ne 2) {
        throw 'Expected one workspace version and two Langflip lock entries.'
    }
    $replacement = '
    [IO.File]::WriteAllText($manifest, [regex]::Replace($manifestText, $manifestPattern, $replacement))
    [IO.File]::WriteAllText($lockfile, [regex]::Replace($lockText, $lockPattern, $replacement))
    $env:LANGFLIP_UPDATE_ENABLED = '1'
    Write-Host "Building Langflip $Version"
    & cargo build --locked --release -p langflip
    if ($LASTEXITCODE -ne 0) { throw "Cargo build failed: $LASTEXITCODE" }
    $info = (Get-Item (Join-Path $target 'release\langflip.exe')).VersionInfo
    if ($info.ProductVersion -ne $Version -or $info.FileVersion -ne $Version) {
        throw "Expected $Version, got $($info.ProductVersion) / $($info.FileVersion)"
    }
}
finally {
    try {
        foreach ($path in $original.Keys) {
            [IO.File]::WriteAllBytes($path, $original[$path])
        }
    }
    finally {
        $env:LANGFLIP_UPDATE_ENABLED = $previousUpdates
        Pop-Location
        $guard.Dispose()
    }
}
 + '{1}' + $package + '
    [IO.File]::WriteAllText($manifest, [regex]::Replace($manifestText, $manifestPattern, $replacement))
    [IO.File]::WriteAllText($lockfile, [regex]::Replace($lockText, $lockPattern, $replacement))
    $env:LANGFLIP_UPDATE_ENABLED = '1'
    Write-Host "Building Langflip $Version"
    & cargo build --locked --release -p langflip
    if ($LASTEXITCODE -ne 0) { throw "Cargo build failed: $LASTEXITCODE" }
    $info = (Get-Item (Join-Path $target 'release\langflip.exe')).VersionInfo
    if ($info.ProductVersion -ne $Version -or $info.FileVersion -ne $Version) {
        throw "Expected $Version, got $($info.ProductVersion) / $($info.FileVersion)"
    }
}
finally {
    try {
        foreach ($path in $original.Keys) {
            [IO.File]::WriteAllBytes($path, $original[$path])
        }
    }
    finally {
        $env:LANGFLIP_UPDATE_ENABLED = $previousUpdates
        Pop-Location
        $guard.Dispose()
    }
}
 + '{2}'
    [IO.File]::WriteAllText($manifest, [regex]::Replace($manifestText, $manifestPattern, $replacement))
    [IO.File]::WriteAllText($lockfile, [regex]::Replace($lockText, $lockPattern, $replacement))
    $env:LANGFLIP_UPDATE_ENABLED = '1'
    Write-Host "Building Langflip $Version"
    & cargo build --locked --release -p langflip
    if ($LASTEXITCODE -ne 0) { throw "Cargo build failed: $LASTEXITCODE" }
    $info = (Get-Item (Join-Path $target 'release\langflip.exe')).VersionInfo
    if ($info.ProductVersion -ne $Version -or $info.FileVersion -ne $Version) {
        throw "Expected $Version, got $($info.ProductVersion) / $($info.FileVersion)"
    }
}
finally {
    try {
        foreach ($path in $original.Keys) {
            [IO.File]::WriteAllBytes($path, $original[$path])
        }
    }
    finally {
        $env:LANGFLIP_UPDATE_ENABLED = $previousUpdates
        Pop-Location
        $guard.Dispose()
    }
}
