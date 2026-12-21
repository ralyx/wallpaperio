param(
    [switch]$Minimized,
    [switch]$SmokeTest,
    [switch]$Rebuild
)

$ErrorActionPreference = "Stop"
$ProjectDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$ExePath = Join-Path $ProjectDir "target\release\wallpaperio.exe"

if ($Rebuild -or -not (Test-Path $ExePath)) {
    & (Join-Path $ProjectDir "build.ps1")
}

$ArgsList = @()
if ($Minimized) { $ArgsList += "--minimized" }
if ($SmokeTest) {
    & $ExePath "--smoke-test"
    exit $LASTEXITCODE
}

Start-Process -FilePath $ExePath -ArgumentList $ArgsList -WorkingDirectory $ProjectDir
