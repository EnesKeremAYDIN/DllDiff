# Use the project-local Rust toolchain when present, otherwise use cargo on PATH.
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$local = Join-Path $root '.tools\cargo\bin\cargo.exe'
$previousRustup = $env:RUSTUP_HOME
$previousCargo = $env:CARGO_HOME
$code = 1
try {
    if (Test-Path -LiteralPath $local) {
        $env:RUSTUP_HOME = Join-Path $root '.tools\rustup'
        $env:CARGO_HOME = Join-Path $root '.tools\cargo'
        $binary = $local
    } else {
        $binary = (Get-Command cargo.exe -ErrorAction Stop).Source
    }
    & $binary @args
    $code = $LASTEXITCODE
} finally {
    $env:RUSTUP_HOME = $previousRustup
    $env:CARGO_HOME = $previousCargo
}
exit $code
