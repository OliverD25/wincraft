<#
.SYNOPSIS
Writes down how much memory your own Fleet takes, over a day.

.DESCRIPTION
Every few minutes one line goes into a CSV file: the time, Fleet's version and
process number, the memory it reserved and has in use, its handles, its
threads, and its processor time so far. It only reads these numbers from
Windows: Fleet is not asked, changed, started or stopped. A test copy (any
fleet.exe outside the install folder) is left out. When Fleet does not run,
nothing is written and the script goes on.

.EXAMPLE
powershell -NoProfile -ExecutionPolicy Bypass -File tools\watch-fleet-memory.ps1 -Hours 24
#>
[CmdletBinding()]
param(
    [double]$Hours = 24,
    [double]$Minutes = 5,
    # Lines are added to it; target\measure\day.csv by default.
    [string]$Csv
)

$ErrorActionPreference = 'Stop'
$repo = Split-Path -Parent $PSScriptRoot
if (-not $Csv) { $Csv = Join-Path $repo 'target\measure\day.csv' }
New-Item -ItemType Directory -Force (Split-Path $Csv) | Out-Null
if (-not (Test-Path $Csv)) { Set-Content $Csv 'time,version,process,hours_up,reserved_mb,in_use_mb,handles,threads,cpu_s' -Encoding ascii }

$installed = Join-Path $env:LOCALAPPDATA 'Programs\Fleet\fleet.exe'
$invariant = [Globalization.CultureInfo]::InvariantCulture
$until = (Get-Date).AddHours($Hours)
while ($true) {
    # The hook's short calls of the same exe are gone within a second.
    $fleet = Get-Process fleet -ErrorAction SilentlyContinue |
        Where-Object { $_.Path -eq $installed -and ((Get-Date) - $_.StartTime).TotalSeconds -gt 10 } |
        Sort-Object StartTime | Select-Object -First 1
    if ($fleet) {
        $values = (Get-Date).ToString('yyyy-MM-dd HH:mm'), $fleet.MainModule.FileVersionInfo.ProductVersion, $fleet.Id,
            [math]::Round(((Get-Date) - $fleet.StartTime).TotalHours, 2), [math]::Round($fleet.PrivateMemorySize64 / 1MB, 1),
            [math]::Round($fleet.WorkingSet64 / 1MB, 1), $fleet.HandleCount, $fleet.Threads.Count, [math]::Round($fleet.TotalProcessorTime.TotalSeconds, 1)
        Add-Content $Csv (($values | ForEach-Object { [Convert]::ToString($_, $invariant) }) -join ',') -Encoding ascii
    }
    if ((Get-Date).AddMinutes($Minutes) -gt $until) { break }
    Start-Sleep -Seconds ($Minutes * 60)
}
