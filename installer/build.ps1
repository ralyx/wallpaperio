$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
$target = Join-Path $root "target"
$exe = (Resolve-Path (Join-Path $target "release\wallpaperio.exe")).Path
$version = (Select-String -Path "$root\Cargo.toml" -Pattern '^version = "([0-9.]+)"').Matches[0].Groups[1].Value
$zip = Join-Path $target "wix.zip"
$wix = Join-Path $target "wix"
if (!(Test-Path -LiteralPath $zip)) {
    Invoke-WebRequest -Uri "https://github.com/wixtoolset/wix3/releases/download/wix3141rtm/wix314-binaries.zip" -OutFile $zip
}
if ((Get-FileHash -LiteralPath $zip).Hash -ne "6AC824E1642D6F7277D0ED7EA09411A508F6116BA6FAE0AA5F2C7DAA2FF43D31") {
    throw "Unexpected WiX package checksum"
}
Expand-Archive -LiteralPath $zip -DestinationPath $wix -Force
# Generate the wizard page from the actual project license.
$license = Join-Path $target "License.rtf"
$body = (Get-Content -LiteralPath "$root\LICENSE" -Raw).Replace('\','\\').Replace('{','\{').Replace('}','\}')
$body = $body -replace '\r?\n', '\par '
Set-Content -LiteralPath $license -Encoding ascii -Value ("{\rtf1\ansi\deff0{\fonttbl{\f0 Segoe UI;}}\f0\fs18 " + $body + "}")
& "$wix\candle.exe" "-dLicense=$license" -nologo -arch x64 "-dVersion=$version" "-dBinary=$exe" -out "$target\Wallpaperio.wixobj" "$PSScriptRoot\Wallpaperio.wxs"
if ($LASTEXITCODE) { throw "WiX compilation failed" }
& "$wix\light.exe" -nologo -ext "$wix\WixUIExtension.dll" -cultures:en-us -out "$target\release\Wallpaperio-x64.msi" "$target\Wallpaperio.wixobj"
if ($LASTEXITCODE) { throw "MSI linking failed" }
