$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$exe = Join-Path $root 'release\DllDiff.exe'
if (-not (Test-Path -LiteralPath $exe)) { throw 'Build the release first.' }
$previous = $env:LOCALAPPDATA
$process = $null
try {
    $env:LOCALAPPDATA = Join-Path $root 'target\smoke-local'
    $process = Start-Process -FilePath $exe -WorkingDirectory (Split-Path $exe) -PassThru
    $ready = $false
    for ($i=0; $i -lt 20; $i++) {
        Start-Sleep -Seconds 1
        $process.Refresh()
        if ($process.HasExited) { throw "Release exited with code $($process.ExitCode)" }
        if ($process.MainWindowHandle -ne 0 -and $process.Responding -and $process.MainWindowTitle -eq 'DllDiff') {
            $ready = $true
            break
        }
    }
    if (-not $ready) { throw 'Release did not expose a responsive DllDiff window.' }
    Write-Output "Release smoke test passed. Window: $($process.MainWindowTitle)"
} finally {
    if ($process -and -not $process.HasExited) { Stop-Process -Id $process.Id }
    $env:LOCALAPPDATA = $previous
}
