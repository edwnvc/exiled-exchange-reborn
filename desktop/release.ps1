# Publishes the built installer as a GitHub release the in-app updater can find.
# Run after a signed build:
#   $env:TAURI_SIGNING_PRIVATE_KEY = Get-Content -Raw "$env:USERPROFILE\.tauri\exiled-exchange-reborn.key"
#   npx @tauri-apps/cli@2 build
#   .\release.ps1 -Notes "what changed"
param([string]$Notes = "")
$ErrorActionPreference = "Stop"
$repo = "edwnvc/exiled-exchange-reborn"
$version = (Get-Content "$PSScriptRoot\tauri.conf.json" -Raw | ConvertFrom-Json).version
$nsis = "$PSScriptRoot\target\release\bundle\nsis"
$src = "$nsis\Exiled Exchange Reborn_${version}_x64-setup.exe"
if (!(Test-Path "$src.sig")) { throw "no signed installer for v$version, build with TAURI_SIGNING_PRIVATE_KEY set" }

# GitHub turns spaces in asset names into dots, keep a fixed name instead
$out = New-Item -ItemType Directory -Force "$nsis\release-$version"
$exe = "ExiledExchangeReborn_${version}_x64-setup.exe"
Copy-Item $src "$out\$exe" -Force
$latest = [ordered]@{
  version   = $version
  notes     = $Notes
  pub_date  = (Get-Date).ToUniversalTime().ToString("yyyy-MM-ddTHH:mm:ssZ")
  platforms = @{
    "windows-x86_64" = @{
      signature = (Get-Content "$src.sig" -Raw).Trim()
      url       = "https://github.com/$repo/releases/download/v$version/$exe"
    }
  }
}
# no BOM: the updater parses this as JSON
[IO.File]::WriteAllText("$out\latest.json", ($latest | ConvertTo-Json -Depth 5))

gh release create "v$version" "$out\$exe" "$out\latest.json" --repo $repo --title "v$version" --notes $Notes --target (git rev-parse HEAD)
