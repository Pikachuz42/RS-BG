param(
    [string[]]$Files = @(
        "target\release\borderless.exe",
        "dist\RustBorderless-0.4.3-setup.exe"
    )
)

$ErrorActionPreference = "Stop"

$certificate = $env:BORDERLESS_SIGN_CERT
$password = $env:BORDERLESS_SIGN_PASSWORD
$timestamp = if ($env:BORDERLESS_TIMESTAMP_URL) {
    $env:BORDERLESS_TIMESTAMP_URL
} else {
    "http://timestamp.digicert.com"
}

if (-not $certificate) {
    throw "BORDERLESS_SIGN_CERT is not set. Set it to the path of a PFX certificate."
}
if (-not (Test-Path $certificate)) {
    throw "Signing certificate not found: $certificate"
}

$signTool = Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin\*\x64\signtool.exe" `
    -ErrorAction SilentlyContinue |
    Sort-Object FullName -Descending |
    Select-Object -First 1 -ExpandProperty FullName

if (-not $signTool) {
    $signTool = (Get-Command signtool.exe -ErrorAction SilentlyContinue).Source
}
if (-not $signTool) {
    throw "signtool.exe was not found. Install the Windows SDK signing tools."
}

foreach ($file in $Files) {
    if (-not (Test-Path $file)) {
        throw "File to sign was not found: $file"
    }
    $arguments = @(
        "sign",
        "/fd", "SHA256",
        "/f", $certificate,
        "/tr", $timestamp,
        "/td", "SHA256"
    )
    if ($password) {
        $arguments += @("/p", $password)
    }
    $arguments += (Resolve-Path $file).Path

    Write-Host "Signing $file"
    & $signTool @arguments
    if ($LASTEXITCODE -ne 0) {
        throw "signtool failed for $file (exit $LASTEXITCODE)."
    }
}

Write-Host "Signing complete."
