$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$names = @('LOCALAPPDATA','DLLDIFF_DATA_DIR','DLLDIFF_CAPTURE','DLLDIFF_CAPTURE_OLD','DLLDIFF_CAPTURE_NEW','DLLDIFF_CAPTURE_DETAILS','DLLDIFF_CAPTURE_WIDE','DLLDIFF_CAPTURE_PAGE','DLLDIFF_CAPTURE_THEME')
$previous = @{}
foreach ($name in $names) { $previous[$name] = [Environment]::GetEnvironmentVariable($name,'Process') }
Push-Location $root
try {
    Remove-Item Env:DLLDIFF_CAPTURE_PAGE,Env:DLLDIFF_CAPTURE_THEME -ErrorAction SilentlyContinue
    [IO.Directory]::CreateDirectory((Join-Path $root 'assets\screenshots')) | Out-Null
    $env:LOCALAPPDATA = Join-Path $root 'target\capture-local'
    $env:DLLDIFF_DATA_DIR = Join-Path $root ('target\capture-state-' + [Guid]::NewGuid().ToString('N'))
    $env:DLLDIFF_CAPTURE_OLD = (Resolve-Path 'examples\fixtures\old.dll').Path
    $env:DLLDIFF_CAPTURE_NEW = (Resolve-Path 'examples\fixtures\new.dll').Path
    $env:DLLDIFF_CAPTURE_DETAILS = '1'
    $env:DLLDIFF_CAPTURE_WIDE = '1'
    $env:DLLDIFF_CAPTURE = Join-Path $root 'assets\screenshots\comparison.png'
    & .\scripts\cargo.ps1 run --locked --features screenshots
    if ($LASTEXITCODE -ne 0) { throw 'Comparison capture failed' }
    Remove-Item Env:DLLDIFF_CAPTURE_OLD,Env:DLLDIFF_CAPTURE_NEW,Env:DLLDIFF_CAPTURE_DETAILS,Env:DLLDIFF_CAPTURE_WIDE -ErrorAction SilentlyContinue
    $env:DLLDIFF_CAPTURE = Join-Path $root 'assets\screenshots\dashboard.png'
    & .\scripts\cargo.ps1 run --locked --features screenshots
    if ($LASTEXITCODE -ne 0) { throw 'Dashboard capture failed' }
} finally {
    Pop-Location
    foreach ($name in $names) { [Environment]::SetEnvironmentVariable($name,$previous[$name],'Process') }
}
