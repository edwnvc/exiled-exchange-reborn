# One-command game data update (PoE2 patch / league launch).
#   .\update-data.ps1                          # full update with current game files + trade API
#   .\update-data.ps1 -IconLeague "New League" # also look up icons for new items in that trade league
#   .\update-data.ps1 -SkipPull                # rebuild from already downloaded data
# Close the game's patcher first: Steam must have finished updating Path of Exile 2.
param(
    [string]$IconLeague = "",
    [switch]$SkipPull
)
# native tools write warnings to stderr; failures are detected by exit code (Check)
$ErrorActionPreference = "Continue"
$root = $PSScriptRoot
$parser = Join-Path $root "dataParser"
$py = Join-Path $env:LOCALAPPDATA "Programs\Python\Python313\python.exe"
if (-not (Test-Path $py)) { $py = "python" }
$log = Join-Path $parser "output\last-run.log"
$sw = [Diagnostics.Stopwatch]::StartNew()

function Step($name) { Write-Host "`n== $name" -ForegroundColor Cyan }
function Check($what) { if ($LASTEXITCODE -ne 0) { throw "$what failed (exit $LASTEXITCODE)" } }

Push-Location $parser
try {
    Step "1/5 Checking dat schema against config.json"
    cmd /c "node check-schema.mjs 2>&1"; Check "Schema check (fix the columns listed above in data/vendor/config.json)"

    Step "2/5 Exporting game files, downloading trade data, building, copying to app"
    $pyArgs = @("src/main.py", "--push")
    if (-not $SkipPull) { $pyArgs += "--pull" }
    if ($IconLeague) { $pyArgs += @("--image-mode", "missing", "--image-league", "`"$IconLeague`"") }
    # cmd keeps python's stderr (logging) out of PowerShell's error stream
    cmd /c "`"$py`" $($pyArgs -join ' ') > `"$log`" 2>&1"
    $pyExit = $LASTEXITCODE
    Get-Content $log | Select-String -Pattern "WARNING|ERROR|Traceback" | ForEach-Object { Write-Host $_.Line -ForegroundColor Yellow }
    if ($pyExit -ne 0) { Get-Content $log -Tail 25; throw "Data build failed (full log: $log)" }
} finally { Pop-Location }

Push-Location (Join-Path $root "renderer")
try {
    Step "3/5 Rebuilding app data indexes"
    cmd /c "npm run make-index-files --silent 2>&1"; Check "make-index-files"

    Step "4/5 Running app tests"
    cmd /c "npx vitest run --reporter=dot 2>&1"; Check "App tests"
} finally { Pop-Location }

Step "5/5 What changed"
git -C $root diff --stat -- renderer/public/data
$missingIcons = (Select-String -Path (Join-Path $root "renderer\public\data\en\items.ndjson") -Pattern "%NOT_FOUND%").Count
Write-Host "Items without icon: $missingIcons"
Write-Host ("`nDone in {0:mm\:ss}. Review the diff, then commit renderer/public/data." -f $sw.Elapsed) -ForegroundColor Green
