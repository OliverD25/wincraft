<#
.SYNOPSIS
Checks that Fleet stays within its limits for time and memory.

.DESCRIPTION
The limits are in tools\fleet-limits.json. This script measures Fleet with
tools\measure-fleet.ps1 and 200 invented chats, and compares:
- of keys, clicks and openings, nine of ten times must be within the limit; a
  time without an answer counts as too long;
- a number that is missing breaks its limit.

A PC that does something else makes Fleet slower, never faster. So a broken
limit is measured again, up to three times, and each limit counts its best
run. A limit that breaks every time is broken.

It also compares the file with the one of Fleet's last release: a limit that
got looser or went away is broken too, unless it says "looser" with the
creator's yes.

One run takes about 3 minutes and shows a tray icon for a moment. The exit
code is 0 when every limit holds and 1 when one is broken.

.EXAMPLE
powershell -NoProfile -ExecutionPolicy Bypass -File tools\fleet-limits.ps1
#>
[CmdletBinding()]
param(
    # The fleet.exe to measure; the release build by default.
    [string]$Exe,
    # The limits; tools\fleet-limits.json by default.
    [string]$Limits,
    # Numbers that measure-fleet.ps1 wrote before: they are judged and
    # nothing is measured.
    [string[]]$Results,
    # The limits to compare the file with; by default those of Fleet's last
    # release tag.
    [string]$Before,
    [ValidateRange(1, 5)][int]$Tries = 3
)

$ErrorActionPreference = 'Stop'
$repo = Split-Path -Parent $PSScriptRoot
. (Join-Path $PSScriptRoot 'measure-fleet-sums.ps1')
$ours = Join-Path $PSScriptRoot 'fleet-limits.json'
if (-not $Limits) { $Limits = $ours }
$file = Get-Content -Raw $Limits | ConvertFrom-Json
$broken = $false

# Windows PowerShell makes an exception of a program's error output while the
# preference is Stop.
function Invoke-Git {
    $ErrorActionPreference = 'Continue'
    $lines = & git -C $repo @args 2>$null
    if ($LASTEXITCODE -eq 0) { $lines }
}

function Show-Broken([string]$Why) {
    $script:broken = $true
    Write-Host "BROKEN  $Why"
}

# --------------------------------------------------------- the file itself
foreach ($limit in $file.limits) {
    if (-not $measureWords.Contains($limit.name)) { Show-Broken "$($limit.name) is no number that measure-fleet.ps1 knows" }
    if (-not ($limit.max -gt 0)) { Show-Broken "$($limit.name) has no limit" }
}
$was = if ($Before) { Get-Content $Before } else {
    $tag = Invoke-Git describe --tags --abbrev=0 --match 'fleet-v*'
    if ($tag) { Invoke-Git show "${tag}:tools/fleet-limits.json" }
}
if ($was) {
    foreach ($old in ($was -join "`n" | ConvertFrom-Json).limits) {
        $now = $file.limits | Where-Object { $_.name -eq $old.name }
        if (-not $now) { Show-Broken "the limit of $($old.name) is gone; the last release had it" }
        elseif ($now.max -gt $old.max -and -not $now.looser) { Show-Broken "$($old.name) got looser, from $($old.max) to $($now.max) $($now.unit), without the creator's yes" }
    }
}

# ------------------------------------------------------------- the numbers
# The time that nine of ten stay within. A time without an answer is endless.
function Get-NineOfTen($Number) {
    if (-not $Number -or @($Number.runs).Count -eq 0) { return [double]::PositiveInfinity }
    $all = @($Number.runs | ForEach-Object { [double]$_ }) + @(1..5000 | Select-Object -First ([int]$Number.missed) | ForEach-Object { [double]::PositiveInfinity })
    $sorted = @($all | Sort-Object)
    $sorted[[int][math]::Ceiling(0.9 * $sorted.Count) - 1]
}

$best = @{}
function Add-Result([string]$Path) {
    $result = Get-Content -Raw $Path | ConvertFrom-Json
    if ($result.chats -ne $file.chats) { throw "$Path was measured with $($result.chats) chats, the limits are for $($file.chats)" }
    foreach ($limit in $file.limits) {
        $value = Get-NineOfTen ($result.numbers | Where-Object { $_.name -eq $limit.name })
        if (-not $best.ContainsKey($limit.name) -or $value -lt $best[$limit.name]) { $best[$limit.name] = $value }
    }
    if ($result.busy) { Write-Host "note  the PC was not at rest: $($result.busy -join ', ')" }
}
function Get-TooHigh { @($file.limits | Where-Object { -not $best.ContainsKey($_.name) -or $best[$_.name] -gt $_.max }) }

if ($Results) {
    $Results | ForEach-Object { Add-Result $_ }
} else {
    # The measuring uses one folder, so two at once do not go.
    $folder = Join-Path $env:LOCALAPPDATA 'Temp\measure-fleet'
    $shell = (Get-Process -Id $PID).Path
    for ($try = 1; $try -le $Tries; $try++) {
        for ($wait = 0; $wait -lt 60 -and (Get-Process fleet -ErrorAction SilentlyContinue | Where-Object { $_.Path -like "$folder\*" }); $wait++) {
            if ($wait -eq 0) { Write-Host 'another measuring runs; waiting for it, 10 minutes at most' }
            Start-Sleep -Seconds 10
        }
        Write-Host "measuring, try $try of $Tries at most"
        $json = Join-Path $repo "target\measure\limits-$try.json"
        if (Test-Path $json) { Remove-Item $json }
        $arguments = @('-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', (Join-Path $PSScriptRoot 'measure-fleet.ps1'), '-Chats', "$($file.chats)", '-Json', $json, '-Short')
        if ($Exe) { $arguments += @('-Exe', $Exe) }
        $ErrorActionPreference = 'Continue'
        $said = & $shell @arguments 2>&1 | ForEach-Object { "$_" }
        $ErrorActionPreference = 'Stop'
        if ($LASTEXITCODE -ne 0) {
            Write-Host "note  this try did not end well: $(@($said | Where-Object { $_ -match '^FAIL|still runs|^There is no' }) -join ' ')"
        } elseif (Test-Path $json) {
            Add-Result $json
        }
        $left = @(Get-TooHigh)
        if (-not $left) { break }
        Write-Host "over the limit so far: $(@($left | ForEach-Object { $_.name }) -join ', ')"
    }
}

# --------------------------------------------------------------- the answer
$form = '{0,-7} {1,-14} {2,9} {3,9} {4,-7} {5}'
Write-Host ($form -f '', 'number', 'now', 'limit', '', 'what')
foreach ($limit in $file.limits) {
    $value = $best[$limit.name]
    $holds = $null -ne $value -and $value -le $limit.max
    if (-not $holds) { $broken = $true }
    $shown = if ($null -eq $value -or [double]::IsInfinity($value)) { 'none' } else { '{0:N0}' -f $value }
    Write-Host ($form -f $(if ($holds) { 'ok' } else { 'BROKEN' }), $limit.name, $shown, $limit.max, $limit.unit, $measureWords[$limit.name])
}
if ($broken) { Write-Host 'Fleet is not within its limits.'; exit 1 }
Write-Host 'Fleet is within all its limits.'
exit 0
