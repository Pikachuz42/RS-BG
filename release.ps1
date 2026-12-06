$ErrorActionPreference = "Stop"

$version = (Select-String -Path Cargo.toml -Pattern '^version = "([^"]+)"').Matches.Groups[1].Value
if (-not $version) { throw "Could not read the version from Cargo.toml." }

cargo build --release
if ($LASTEXITCODE -ne 0) { throw "cargo build failed." }

if ($env:BORDERLESS_SIGN_CERT) {
    ./sign.ps1 -Files @("target\release\borderless.exe")
}

./package.ps1 -Version $version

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
    ./sign.ps1 -Files @("dist\RustBorderless-$version-setup.exe")
}

$artifacts = @(
    "dist\RustBorderless-$version-setup.exe",
    "dist\RustBorderless-$version-win64.zip"
)
$lines = foreach ($file in $artifacts) {
    if (-not (Test-Path $file)) { throw "Missing release artifact: $file" }
    $hash = (Get-FileHash $file -Algorithm SHA256).Hash.ToLowerInvariant()
    "$hash  $(Split-Path $file -Leaf)"
}
$lines | Set-Content "dist\SHA256SUMS.txt" -Encoding ascii

Write-Host "Release artifacts are in dist\ (including SHA256SUMS.txt)."
