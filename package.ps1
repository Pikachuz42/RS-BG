param(
    [string]$Version = "0.4.1"
)

$ErrorActionPreference = "Stop"
$root = $PSScriptRoot
$dist = Join-Path $root "dist"
$stage = Join-Path $dist "Borderless"

Push-Location $root
try {
    cargo build --release
    if ($LASTEXITCODE -ne 0) {
        throw "cargo build --release failed"
    }

    if (Test-Path $stage) {
        Remove-Item -Recurse -Force $stage
    }
    New-Item -ItemType Directory -Force -Path $stage | Out-Null

    Copy-Item "target\release\borderless.exe" $stage
    Copy-Item "README.md" $stage
    Copy-Item "LICENSE" $stage
    Copy-Item "config.example.toml" $stage
    Copy-Item "screenshot.png" $stage

    $zip = Join-Path $dist "Borderless-$Version-win64.zip"
    if (Test-Path $zip) {
        Remove-Item -Force $zip
    }
    Compress-Archive -Path (Join-Path $stage "*") -DestinationPath $zip

    Write-Host "Portable package: $zip"
    Write-Host "Executable:      $(Join-Path $stage 'borderless.exe')"
}
finally {
    Pop-Location
}
