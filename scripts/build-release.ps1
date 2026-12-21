param([string]$Cargo = '')
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
if (-not $Cargo) { $Cargo = Join-Path $PSScriptRoot 'cargo.ps1' }
$version = [regex]::Match((Get-Content (Join-Path $root 'Cargo.toml') -Raw), '(?m)^version\s*=\s*"([^"]+)"').Groups[1].Value
if (-not $version) { throw 'Package version not found' }
Push-Location $root
try {
    & $Cargo build --locked --release --target x86_64-pc-windows-msvc
    if ($LASTEXITCODE -ne 0) { throw 'Release build failed' }
    $folder = Join-Path $root 'release'
    [IO.Directory]::CreateDirectory($folder) | Out-Null
    Copy-Item 'target\x86_64-pc-windows-msvc\release\dlldiff.exe' (Join-Path $folder 'DllDiff.exe') -Force
    foreach ($name in @('README.md','LICENSE','CHANGELOG.md')) {
        Copy-Item (Join-Path $root $name) (Join-Path $folder $name) -Force
    }
    [IO.Directory]::CreateDirectory((Join-Path $folder 'assets')) | Out-Null
    Copy-Item (Join-Path $root 'assets\screenshots') (Join-Path $folder 'assets') -Recurse -Force
    Copy-Item (Join-Path $root 'docs') $folder -Recurse -Force
    $exe = Join-Path $folder 'DllDiff.exe'
    $hash = (Get-FileHash $exe -Algorithm SHA256).Hash.ToLowerInvariant()
    [IO.File]::WriteAllText((Join-Path $folder 'SHA256SUMS.txt'),"$hash  DllDiff.exe" + [Environment]::NewLine)
    Compress-Archive -Path (Join-Path $folder 'DllDiff.exe'),(Join-Path $folder 'README.md'),(Join-Path $folder 'LICENSE'),(Join-Path $folder 'CHANGELOG.md'),(Join-Path $folder 'SHA256SUMS.txt'),(Join-Path $folder 'assets'),(Join-Path $folder 'docs') -DestinationPath (Join-Path $folder "DllDiff-v$version-win-x64.zip") -Force
    Write-Output "Release ready in $folder"
} finally { Pop-Location }
