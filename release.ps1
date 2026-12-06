$ErrorActionPreference = "Stop"

cargo build --release
if ($LASTEXITCODE -ne 0) { throw "cargo build failed." }

if ($env:BORDERLESS_SIGN_CERT) {
    ./sign.ps1 -Files @("target\release\borderless.exe")
}

./package.ps1

$iscc = "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe"
if (-not (Test-Path $iscc)) {
    $iscc = "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe"
}
if (-not (Test-Path $iscc)) {
    throw "Inno Setup 6 ISCC.exe was not found."
}
& $iscc installer.iss
if ($LASTEXITCODE -ne 0) { throw "Inno Setup compilation failed." }

if ($env:BORDERLESS_SIGN_CERT) {
    ./sign.ps1 -Files @("dist\RustBorderless-0.4.3-setup.exe")
}

Write-Host "Release artifacts are in dist\."
