# This integration test owns the installation only on a fresh GitHub-hosted VM.
$ErrorActionPreference = "Stop"
if ($env:RUNNER_ENVIRONMENT -ne 'github-hosted' -or $env:RUNNER_OS -ne 'Windows') {
    throw "Use a clean GitHub-hosted Windows runner for the install/uninstall test."
}
$target = Join-Path (Split-Path -Parent $PSScriptRoot) "target"
$package = (Resolve-Path "$target\release\Wallpaperio-x64.msi").Path
$installed = Join-Path ([Environment]::GetFolderPath("LocalApplicationData")) "WallpaperioApp\wallpaperio.exe"
$menu = [Environment]::GetFolderPath("Programs")
$links = @{"Wallpaperio.lnk" = "--show"; "Wallpaperio Compact.lnk" = "--compact"}
if (Test-Path -LiteralPath $installed) { throw "Wallpaperio already installed" }

function Invoke-WallpaperioMsi([string] $operation) {
    $log = Join-Path $target "msi-$operation.log"
    $process = Start-Process -FilePath "msiexec.exe" -WindowStyle Hidden -Wait -PassThru -ArgumentList @(
        "/$operation", ('"{0}"' -f $package), "/qn", "/norestart", "/L*v", ('"{0}"' -f $log)
    )
    if ($process.ExitCode -ne 0) {
        Select-String -Path $log -Pattern "Return value 3|Error [0-9]+" -Context 5,1
        throw "MSI /$operation failed with exit code $($process.ExitCode)"
    }
}

Invoke-WallpaperioMsi "i"
try {
    if ((Get-FileHash -LiteralPath $installed).Hash -ne (Get-FileHash "$target\release\wallpaperio.exe").Hash) {
        throw "The installed binary differs from the portable release."
    }
    $shell = New-Object -ComObject WScript.Shell
    foreach ($name in $links.Keys) {
        $path = Join-Path $menu $name
        if (!(Test-Path -LiteralPath $path)) { throw "Missing shortcut $name" }
        $link = $shell.CreateShortcut($path)
        if ($link.TargetPath -ne $installed -or $link.Arguments -ne $links[$name]) {
            throw "Wrong target or arguments for $name"
        }
    }
    if (Get-Process -Name wallpaperio -ErrorAction SilentlyContinue) { throw "Quiet setup launched the app" }
} finally {
    Invoke-WallpaperioMsi "x"
}
if (Test-Path -LiteralPath $installed) { throw "Uninstall left the binary installed" }
foreach ($name in $links.Keys) {
    if (Test-Path -LiteralPath (Join-Path $menu $name)) { throw "Uninstall left $name behind" }
}
Write-Host "Verified installation, binary hash, both Start menu shortcuts, quiet mode and uninstall."
