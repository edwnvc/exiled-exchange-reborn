# Signed release build, then run .\release.ps1 -Notes "what changed".
# Tauri embeds the crate folder path in the exe, so build through a temporary drive letter to keep
# local folder names out of it. Dependency paths are remapped separately, per machine, in
# %USERPROFILE%\.cargo\config.toml: [build] rustflags = ['--remap-path-prefix=<your user folder>=~']
$ErrorActionPreference = "Stop"
$drive = "X:"
if (Test-Path "$drive\") { throw "$drive is in use, pick another letter in build-release.ps1" }
$env:TAURI_SIGNING_PRIVATE_KEY = Get-Content -Raw "$env:USERPROFILE\.tauri\exiled-exchange-reborn.key"
$env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD = ""
$env:PATH += ";$env:USERPROFILE\.cargo\bin"
subst $drive (Split-Path $PSScriptRoot)
try {
    Push-Location "$drive\desktop"
    cmd /c "npx --yes @tauri-apps/cli@2 build 2>&1"
    if ($LASTEXITCODE -ne 0) { throw "tauri build failed (exit $LASTEXITCODE)" }
} finally {
    Pop-Location
    subst $drive /D
}
$exe = [IO.File]::ReadAllBytes("$PSScriptRoot\target\release\exiled-exchange-2.exe")
if ([Text.Encoding]::GetEncoding(28591).GetString($exe).Contains($env:USERNAME)) {
    Write-Warning "the exe still contains your Windows username; check the cargo remap above"
}
