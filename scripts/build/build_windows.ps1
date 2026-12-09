# Compile the Windows payload (Rust binaries, Flutter core DLL, virtual-display
# DLL, Flutter runner bundle) from a tagged worktree.
param(
    [Parameter(Mandatory = $true)][string]$Worktree,
    [string]$BuildName,
    [string]$BuildNumber,
    [string]$Log
)
$ErrorActionPreference = 'Continue'

$worktreePath = (Resolve-Path -LiteralPath $Worktree).Path
$client = Join-Path $worktreePath 'client'
if (!$BuildName -or !$BuildNumber) {
    $tag = (& git -C $worktreePath describe --tags --exact-match 2>$null)
    if (!$tag -or !$tag.StartsWith('v')) { throw "worktree is not at a release tag: '$tag'" }
    $parts = $tag.Substring(1).Split('.')
    if (!$BuildName) { $BuildName = ($parts[0..2] -join '.') }
    if (!$BuildNumber) { $BuildNumber = $parts[3] }
}
if (!$Log) { $Log = Join-Path $env:TEMP "rustdesk-build-$BuildName.$BuildNumber.log" }
New-Item -ItemType Directory -Force -Path (Split-Path $Log) | Out-Null
'' | Set-Content -Path $Log
function Log([string]$m) {
    $line = "$(Get-Date -Format 'yyyy-MM-dd HH:mm:ss') $m"
    Write-Host $line
    Add-Content -Path $Log -Value $line
}

Write-Host "== preflight =="
$tag = (& git -C $worktreePath describe --tags --exact-match 2>$null)
$dirty = (& git -C $worktreePath status --porcelain 2>$null)
if ($dirty) { Write-Host 'PREFLIGHT FAILED: worktree is dirty'; exit 1 }
Write-Host "  worktree         $worktreePath"
Write-Host "  tag              $tag"
Write-Host "  build            $BuildName+$BuildNumber"

$python = 'C:\Program Files\Python312\python.exe'
$vcvars = 'C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Auxiliary\Build\vcvars64.bat'
if (!(Test-Path $vcvars)) { Write-Host "PREFLIGHT FAILED: vcvars missing: $vcvars"; exit 1 }
foreach ($line in (cmd /c "`"$vcvars`" >nul 2>&1 && set")) {
    if ($line -match '^([^=]+)=(.*)$') { [Environment]::SetEnvironmentVariable($Matches[1], $Matches[2], 'Process') }
}
# vcvars64.bat overwrites VCPKG_ROOT with the Visual Studio bundled vcpkg that
# usually has no installed libraries, so locate the build dependencies after it.
$repoRoot = (Resolve-Path (Join-Path $PSScriptRoot '..\..')).Path
$vcpkg = @(
    $env:RUSTDESK_VCPKG_ROOT,
    (Join-Path $repoRoot 'tools\vcpkg'),
    (Join-Path $repoRoot '..\tools\vcpkg'),
    'D:\RD\tools\vcpkg'
) | Where-Object { $_ -and (Test-Path (Join-Path $_ 'installed')) } | Select-Object -First 1
if (!$vcpkg) { Write-Host 'PREFLIGHT FAILED: vcpkg with installed libraries not found'; exit 1 }
$env:VCPKG_ROOT = $vcpkg
$env:VCPKG_DEFAULT_TRIPLET = 'x64-windows-static'
$env:VSLANG = '1033'
$flutterBin = @(
    $env:RUSTDESK_FLUTTER_BIN,
    (Join-Path $repoRoot 'tools\flutter-sdk\bin'),
    (Join-Path $repoRoot '..\tools\flutter-sdk\bin'),
    'D:\RD\tools\flutter-sdk\bin'
) | Where-Object { $_ -and (Test-Path (Join-Path $_ 'flutter.bat')) } | Select-Object -First 1
if (!$flutterBin) { Write-Host 'PREFLIGHT FAILED: Flutter SDK not found'; exit 1 }
$env:PATH = "$flutterBin;" + $env:PATH
$env:FLUTTER_SUPPRESS_ANALYTICS = 'true'
Log "VCPKG_ROOT=$env:VCPKG_ROOT"
Log "FLUTTER_BIN=$flutterBin"

# A stale Flutter build makes the UI blank while the Rust core is new.
Push-Location (Join-Path $client 'flutter')
try {
    Log '== flutter clean =='
    & flutter clean 2>&1 | Select-Object -Last 3 | ForEach-Object { Log $_ }
    Log "clean_exit=$LASTEXITCODE"
    Log '== flutter pub get =='
    & flutter pub get 2>&1 | Select-Object -Last 3 | ForEach-Object { Log $_ }
    Log "pubget_exit=$LASTEXITCODE"
} finally {
    Pop-Location
}

Push-Location $client
try {
    # src/ui/inline.rs is generated, never committed: official build.py runs
    # res/inline-sciter.py first, so a fresh tag worktree has no such file.
    Log '== generate src/ui/inline.rs =='
    & $python 'res\inline-sciter.py' 2>&1 | Select-Object -Last 3 | ForEach-Object { Log $_ }
    Log "inline_exit=$LASTEXITCODE"

    Log '== cargo build (bins: inline,vram,hwcodec) =='
    & cargo build --release --features inline,vram,hwcodec --bins *>&1 | Select-Object -Last 6 | ForEach-Object { Log $_ }
    Log "bins_exit=$LASTEXITCODE"

    # flutter_rust_bridge output is gitignored: a fresh tag worktree has no
    # src/bridge_generated.rs, so the flutter lib build needs codegen first.
    if (!(Test-Path (Join-Path $client 'src\bridge_generated.rs')) -or !(Test-Path (Join-Path $client 'src\bridge_generated.io.rs')) -or !(Test-Path (Join-Path $client 'flutter\lib\generated_bridge.dart'))) {
        # ffigen runs through lutter pub run, which needs the package config.
        Push-Location (Join-Path $client 'flutter')
        try { & flutter pub get 2>&1 | Select-Object -Last 2 | ForEach-Object { Log $_ } } finally { Pop-Location }
        Log "pubget_exit=$LASTEXITCODE"
        Log '== flutter_rust_bridge codegen =='
        & flutter_rust_bridge_codegen --rust-input ./src/flutter_ffi.rs --dart-output ./flutter/lib/generated_bridge.dart 2>&1 | Select-Object -Last 4 | ForEach-Object { Log $_ }
        Log "codegen_exit=$LASTEXITCODE"
    }
    Log '== cargo build (lib: flutter,inline,vram,hwcodec) =='
    & cargo build --release --lib --features flutter,inline,vram,hwcodec *>&1 | Select-Object -Last 6 | ForEach-Object { Log $_ }
    Log "lib_exit=$LASTEXITCODE"

    Log '== cargo build (-p dylib_virtual_display) =='
    & cargo build --release -p dylib_virtual_display *>&1 | Select-Object -Last 4 | ForEach-Object { Log $_ }
    Log "vdisplay_exit=$LASTEXITCODE"

    foreach ($f in @('target\release\librustdesk.dll', 'target\release\dylib_virtual_display.dll')) {
        if (!(Test-Path (Join-Path $client $f))) { Log "STOP: $f missing"; exit 1 }
    }

    Log "== flutter build windows ($BuildName+$BuildNumber) =="
    Push-Location (Join-Path $client 'flutter')
    try {
        & flutter build windows --release --build-name $BuildName --build-number $BuildNumber *>&1 | Select-Object -Last 6 | ForEach-Object { Log $_ }
        Log "flutter_exit=$LASTEXITCODE"
    } finally { Pop-Location }

    $exe = Join-Path $client 'flutter\build\windows\x64\runner\Release\rustdesk.exe'
    if (!(Test-Path $exe)) { Log 'STOP: flutter runner exe missing'; exit 1 }
    $v = (Get-Item $exe).VersionInfo
    Log ("runner version=" + ("{0}.{1}.{2}.{3}" -f $v.FileMajorPart, $v.FileMinorPart, $v.FileBuildPart, $v.FilePrivatePart))
} finally {
    Pop-Location
}
Log 'WINDOWS_BUILD_DONE'
