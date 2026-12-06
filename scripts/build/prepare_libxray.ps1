param(
    [Parameter(Mandatory = $true)]
    [string]$OutputDirectory,
    [string]$CacheDir = $env:RD_LIBXRAY_CACHE
)

# The REALITY core now runs inside the RustDesk process: Windows loads
# `libXray.dll` through the libXray C ABI instead of launching `xray.exe`.
$ErrorActionPreference = 'Stop'
$cache = if ($CacheDir) { $CacheDir } else { Join-Path $env:TEMP 'rd-libxray-cache' }
$version = 'v26.11.9'
$archive = Join-Path $cache "libxray-windows-x64-$version.zip"
$extract = Join-Path $cache "libxray-windows-x64-$version"
$expectedSha256 = '666A1AF3DCF8079D545B583C41EFE60B25BCD689A8317042CFD748A42B34071E'
$url = "https://github.com/XTLS/libXray/releases/download/$version/libxray-windows-x64.zip"

New-Item -ItemType Directory -Path $cache -Force | Out-Null
New-Item -ItemType Directory -Path $OutputDirectory -Force | Out-Null

if (!(Test-Path -LiteralPath $archive)) {
    Invoke-WebRequest -Uri $url -OutFile $archive -UseBasicParsing
}

$actualSha256 = (Get-FileHash -LiteralPath $archive -Algorithm SHA256).Hash
if ($actualSha256 -ne $expectedSha256) {
    throw "libXray archive SHA256 mismatch: expected $expectedSha256, got $actualSha256"
}

if (Test-Path -LiteralPath $extract) {
    Remove-Item -LiteralPath $extract -Recurse -Force
}
Expand-Archive -LiteralPath $archive -DestinationPath $extract -Force

$dll = Get-ChildItem -LiteralPath $extract -Recurse -File -Filter 'libXray.dll' |
    Select-Object -First 1 -ExpandProperty FullName
if (!$dll) {
    throw "The verified libXray archive does not contain libXray.dll"
}
$bytes = [System.IO.File]::ReadAllBytes($dll)
if ($bytes.Length -lt 2 -or $bytes[0] -ne 0x4D -or $bytes[1] -ne 0x5A) {
    throw "libXray.dll is not a PE image"
}
$peOffset = [System.BitConverter]::ToInt32($bytes, 0x3c)
if ([System.BitConverter]::ToUInt16($bytes, $peOffset + 4) -ne 0x8664) {
    throw "libXray.dll is not an x86-64 PE image"
}
Copy-Item -LiteralPath $dll -Destination (Join-Path $OutputDirectory 'libXray.dll') -Force

# libXray is MIT; Xray-core (compiled into the DLL) is MPL-2.0.
$licenses = @{
    'libXray-LICENSE.txt' = "https://raw.githubusercontent.com/XTLS/libXray/$version/LICENSE"
    'xray-LICENSE.txt'    = "https://raw.githubusercontent.com/XTLS/Xray-core/$version/LICENSE"
}
foreach ($name in $licenses.Keys) {
    $destination = Join-Path $OutputDirectory $name
    $cached = Join-Path $cache $name
    if (!(Test-Path -LiteralPath $cached)) {
        Invoke-WebRequest -Uri $licenses[$name] -OutFile $cached -UseBasicParsing
    }
    Copy-Item -LiteralPath $cached -Destination $destination -Force
}

Write-Host "LIBXRAY CORE READY: $OutputDirectory\libXray.dll ($version)"
