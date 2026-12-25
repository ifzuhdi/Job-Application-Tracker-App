# Tests the app and builds the Windows installer, the same way here and on GitHub.
#   powershell -ExecutionPolicy Bypass -File scripts\build-release.ps1
# Needs Rust (rustup) and the Visual Studio C++ build tools. Versions are fixed: Rust by
# src-tauri\rust-toolchain.toml, libraries by Cargo.lock, the Tauri tool below and the model
# runner by the checksum in src-tauri\build.rs.
$ErrorActionPreference = 'Stop'
$tauriCli = '2.13.1'

function Invoke-Step($name, $command) {
    Write-Host "== $name"
    & $command
    if ($LASTEXITCODE -ne 0) { throw "$name failed (exit code $LASTEXITCODE)." }
}

Push-Location (Join-Path $PSScriptRoot '..\src-tauri')
try {
    $installed = cargo install --list | Select-String -SimpleMatch "tauri-cli v$($tauriCli):"
    if (-not $installed) {
        Invoke-Step "Install tauri-cli $tauriCli" { cargo install tauri-cli --version "=$tauriCli" --locked }
    }
    Invoke-Step 'Tests' { cargo test --workspace --locked }
    Invoke-Step 'Installer' { cargo tauri build -- --locked }
    Get-ChildItem 'target\release\bundle\nsis\*-setup.exe' | Sort-Object LastWriteTime | Select-Object -Last 1 | ForEach-Object {
        "Installer: $($_.FullName)"
        "SHA-256:   $((Get-FileHash $_.FullName -Algorithm SHA256).Hash.ToLower())"
    }
}
finally { Pop-Location }
