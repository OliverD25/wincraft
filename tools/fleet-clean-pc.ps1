<#
.SYNOPSIS
Installs the real Fleet on a PC that has none, looks whether it runs, and
removes it again. Made for GitHub's Windows machine (fleet-clean-pc.yml).

.DESCRIPTION
Unlike update-test.ps1 this uses no test instance: the real folders, the real
Start menu and the real single-instance lock. So it refuses to run on a PC
that has Fleet or WinCraft.

Exit code: 0 when every step passed, 1 at the first failure.
#>
[CmdletBinding()]
param([Parameter(Mandatory)][string]$Exe)

$ErrorActionPreference = 'Stop'
$Exe = (Resolve-Path $Exe).Path
$installed = Join-Path $env:LOCALAPPDATA 'Programs\Fleet\fleet.exe'
$data = Join-Path $env:LOCALAPPDATA 'Fleet'
$shortcut = Join-Path $env:APPDATA 'Microsoft\Windows\Start Menu\Programs\Fleet.lnk'

foreach ($app in 'Fleet', 'WinCraft') {
    foreach ($place in "Programs\$app", $app) {
        if (Test-Path (Join-Path $env:LOCALAPPDATA $place)) {
            Write-Host "STOP  $app is on this PC. This check is for a clean one."
            exit 1
        }
    }
}

function Assert([bool]$Ok, [string]$What) {
    if ($Ok) { Write-Host "ok    $What"; return }
    Write-Host "FAIL  $What"
    if (Test-Path "$data\fleet.log") { Get-Content "$data\fleet.log" -Tail 40 }
    exit 1
}

function Get-Fleet { @(Get-Process fleet -ErrorAction SilentlyContinue | Where-Object Path -EQ $installed) }

# The app has no console window, so only Start-Process waits for its end.
function Invoke-Fleet([string]$Program, [string]$Arguments) {
    $out = New-TemporaryFile
    $run = Start-Process $Program $Arguments -Wait -PassThru -RedirectStandardOutput $out
    [pscustomobject]@{ Code = $run.ExitCode; Text = (Get-Content -Raw $out) }
}

Write-Host "Windows $([Environment]::OSVersion.Version), $((Get-Item $Exe).VersionInfo.ProductName) $((Get-Item $Exe).VersionInfo.ProductVersion)"

$scan = Get-Command "$env:ProgramFiles\Windows Defender\MpCmdRun.exe" -ErrorAction SilentlyContinue
if ($scan) {
    & $scan.Source -Scan -ScanType 3 -File $Exe -DisableRemediation | Out-Host
    Write-Host "note  Defender's scan ended with code $LASTEXITCODE (0: nothing found)"
}

# Not with -Wait on a running child: --install starts the app and ends.
$out = New-TemporaryFile
$install = Start-Process $Exe '--install' -PassThru -RedirectStandardOutput $out
Assert ($install.WaitForExit(60000)) '--install ended'
Get-Content $out | Out-Host
Assert (Test-Path $installed) 'the exe is in Programs\Fleet'
Assert (Test-Path $shortcut) 'the Start menu has Fleet'
Start-Sleep -Seconds 5
$first = Get-Fleet
Assert ($first.Count -eq 1) 'Fleet runs'
Start-Sleep -Seconds 40
$still = Get-Fleet
Assert ($still.Count -eq 1 -and $still[0].Id -eq $first[0].Id) "it still runs after 45 seconds, $([int]($still[0].WorkingSet64 / 1MB)) MB"
$describe = Invoke-Fleet $installed 'describe'
Assert ($describe.Code -eq 0 -and $describe.Text.Contains('Fleet')) 'it answers a command from a terminal'
$log = Get-Content -Raw "$data\fleet.log"
Assert (-not ($log -match 'panic')) 'no crash in its log'
($log -split "`n") | Where-Object { $_ -match 'WARN|ERROR' } | Select-Object -First 20 | Out-Host

# GitHub's machine has no graphics driver, so nothing can be drawn there. Then
# Fleet must say so in a message box, and still work and close.
if ($log -match 'the UI thread stopped') {
    $title = (Get-Process -Id $first[0].Id).MainWindowTitle
    Assert ($title -eq 'Fleet') 'no graphics driver here: Fleet says so in a message'
    Write-Host 'note  its windows could not be tried on this machine'
}

$gone = Invoke-Fleet $installed '--uninstall'
$gone.Text | Out-Host
Assert ($gone.Code -eq 0) '--uninstall ended well'
Start-Sleep -Seconds 3
Assert ((Get-Fleet).Count -eq 0) 'Fleet is closed'
Assert (-not (Test-Path $shortcut)) 'the Start menu entry is gone'
Assert (-not (schtasks.exe /Query /FO CSV /NH | Where-Object { $_ -match '\\Fleet' })) 'no logon task is left'
exit 0
