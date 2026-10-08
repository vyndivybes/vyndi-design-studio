$ErrorActionPreference = "Stop"

$pluginRoot = Split-Path -Parent $MyInvocation.MyCommand.Path
$dest = Join-Path $env:APPDATA "OpenCADStudio\plugins\com.vayushastr.vyndi.bicycle"

if (Get-Process OpenCADStudio -ErrorAction SilentlyContinue) {
    throw "Close OpenCADStudio completely before qualifying/installing VYNDI."
}

Push-Location $pluginRoot
try {
    Write-Host "=== VYNDI v0.6.1 qualification ==="
    cargo test --workspace
    if ($LASTEXITCODE -ne 0) {
        throw "cargo test --workspace failed"
    }

    Write-Host "=== VYNDI v0.6.1 release build ==="
    cargo build --release
    if ($LASTEXITCODE -ne 0) {
        throw "cargo build --release failed"
    }

    $dll = Join-Path $pluginRoot "target\release\vyndi_bicycle.dll"
    $manifestTemplate = Join-Path $pluginRoot "plugin.toml"
    $lockPath = Join-Path $pluginRoot "Cargo.lock"

    if (!(Test-Path $dll)) {
        throw "Release DLL not found: $dll"
    }
    if (!(Test-Path $manifestTemplate)) {
        throw "Plugin manifest not found: $manifestTemplate"
    }
    if (!(Test-Path $lockPath)) {
        throw "Cargo.lock not found: $lockPath"
    }

    $rustc = (& rustc --version).Trim()
    $lock = Get-Content $lockPath
    $index = 0..($lock.Count - 1) |
        Where-Object { $lock[$_] -eq 'name = "opencadcodec"' } |
        Select-Object -First 1

    if ($null -eq $index) {
        throw "opencadcodec entry not found in Cargo.lock"
    }

    $sourceLine = $lock[$index..([Math]::Min($index + 12, $lock.Count - 1))] |
        Where-Object { $_ -like 'source = *' } |
        Select-Object -First 1

    if ([string]::IsNullOrWhiteSpace($sourceLine)) {
        throw "opencadcodec source fingerprint not found in Cargo.lock"
    }

    $codecSource = $sourceLine -replace '^source = "', '' -replace '"$', ''
    $manifest = (Get-Content $manifestTemplate -Raw).
        Replace('__RUSTC_VERSION__', $rustc).
        Replace('__ACADRUST_SOURCE__', $codecSource)

    New-Item -ItemType Directory -Force -Path $dest | Out-Null

    $backup = Join-Path $dest "backup-pre-v061"
    New-Item -ItemType Directory -Force -Path $backup | Out-Null
    Copy-Item (Join-Path $dest "plugin.toml") $backup -Force -ErrorAction SilentlyContinue
    Copy-Item (Join-Path $dest "vyndi_bicycle.dll") $backup -Force -ErrorAction SilentlyContinue

    [IO.File]::WriteAllText(
        (Join-Path $dest "plugin.toml"),
        $manifest,
        (New-Object Text.UTF8Encoding($false))
    )
    Copy-Item $dll (Join-Path $dest "vyndi_bicycle.dll") -Force

    Write-Host "=== Installed VYNDI Bicycle v0.6.1 / API v7 ==="
    Write-Host "Plugin directory: $dest"
    Write-Host "Rust: $rustc"
    Write-Host "Codec: $codecSource"
}
finally {
    Pop-Location
}
