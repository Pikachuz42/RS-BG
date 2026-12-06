param(
    [string]$Version = "0.4.3"
)

$ErrorActionPreference = "Stop"
$root = $PSScriptRoot
$dist = Join-Path $root "dist"
$stage = Join-Path $dist "RustBorderless"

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
    Copy-Item "SECURITY.md" $stage
    Copy-Item "CONTRIBUTING.md" $stage
    Copy-Item "CODE_OF_CONDUCT.md" $stage
    Copy-Item "THIRD_PARTY_NOTICES.md" $stage
    Copy-Item "config.example.toml" $stage
    Copy-Item "screenshot.png" $stage

    $zip = Join-Path $dist "RustBorderless-$Version-win64.zip"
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
