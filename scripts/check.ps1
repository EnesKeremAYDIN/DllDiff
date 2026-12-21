param([string]$Cargo = '')
$ErrorActionPreference = 'Stop'
if (-not $Cargo) { $Cargo = Join-Path $PSScriptRoot 'cargo.ps1' }
Push-Location (Split-Path -Parent $PSScriptRoot)
try {
    $checks = @(
        ,@('fmt','--all','--','--check')
        ,@('test','--locked','--all-features')
        ,@('clippy','--locked','--all-targets','--all-features','--','-D','warnings')
        ,@('build','--locked','--release')
    )
    foreach ($argsList in $checks) {
        & $Cargo @argsList
        if ($LASTEXITCODE -ne 0) { throw "Cargo failed: $argsList" }
    }
} finally { Pop-Location }
