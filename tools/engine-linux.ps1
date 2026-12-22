<#
.SYNOPSIS
Runs the deck engine's tests and clippy on Linux, in WSL.

.DESCRIPTION
The engine (crates\deck-engine) must build without Windows. This script runs
`cargo test -p deck-engine` and clippy on it in WSL. The build goes to
~/.cache/wincraft-engine-target in WSL, never to the Windows target folder.
The WSL toolchain is the one rust-toolchain.toml pins; rustup installs it
there for the user when it is missing.

One line is printed per step. The exit code is 0 when both passed, else 1.

.EXAMPLE
powershell -NoProfile -ExecutionPolicy Bypass -File tools\engine-linux.ps1
#>
[CmdletBinding()]
param()

$ErrorActionPreference = 'Continue'
$root = Split-Path -Parent $PSScriptRoot
if ($root -notmatch '^([A-Za-z]):\\(.*)$') {
    Write-Host "FAIL  path         $root is not on a drive letter"
    exit 1
}
$wslRoot = '/mnt/' + $Matches[1].ToLower() + '/' + ($Matches[2] -replace '\\', '/')
if ($wslRoot.Contains("'")) {
    Write-Host "FAIL  path         a quote in the folder name is not supported"
    exit 1
}

$failed = $false
$steps = [ordered]@{
    test   = 'cargo test -p deck-engine'
    clippy = 'cargo clippy -p deck-engine --all-targets -- -D warnings'
}
foreach ($name in $steps.Keys) {
    $timer = [Diagnostics.Stopwatch]::StartNew()
    # Single quotes keep $HOME for bash; the command itself has none.
    $command = "cd '$wslRoot' && export CARGO_TARGET_DIR=`$HOME/.cache/wincraft-engine-target && $($steps[$name])"
    $output = & wsl.exe -e bash -lc $command 2>&1 | ForEach-Object { "$_" }
    $code = $LASTEXITCODE
    $seconds = [math]::Round($timer.Elapsed.TotalSeconds, 1)
    if ($code -eq 0) {
        $summary = @($output | Where-Object { $_ -match '^test result:' }) -join '; '
        Write-Host ("ok    {0,-12} {1,6}s  {2}" -f $name, $seconds, $summary)
    } else {
        Write-Host ("FAIL  {0,-12} {1,6}s  (exit {2})" -f $name, $seconds, $code)
        $output | Select-Object -Last 15 | ForEach-Object { Write-Host "      $_" }
        $failed = $true
    }
}
if ($failed) { exit 1 }
exit 0
