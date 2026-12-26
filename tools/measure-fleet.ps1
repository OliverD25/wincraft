<#
.SYNOPSIS
Measures how fast Fleet is and how much memory it takes, on invented chats.

.DESCRIPTION
Prints one table and writes the same numbers as JSON:
- the start, and the window that shows (the first time and again);
- a key, a click, a letter and the wheel, until the frame that shows their
  effect was handed to Windows;
- one frame of every tab and every page;
- a changed file, until its row shows it;
- the memory after the start, after use and hidden;
- the processor time while hidden.

It starts a test copy of the exe (FLEET_INSTANCE=measure) with its own
settings and home folders in %LOCALAPPDATA%\Temp\measure-fleet and the chats
of tools\measure-fleet-data.ps1. The copy runs a script in its own window
(src\plugins\fleet\measure). No key or click is sent to Windows, the window
never takes the keyboard, it stands beside the monitors, and it has no taskbar
button: the tool fails when one came. Your own Fleet is not touched. It takes
about 3 minutes; a tray icon comes and goes.

The numbers are not reliable while the PC does something else; the tool looks
for that at the start and at the end, and says so.

Two settings differ from a fresh Fleet: one click only picks a chat, and no
cards show.

.EXAMPLE
powershell -NoProfile -ExecutionPolicy Bypass -File tools\measure-fleet.ps1 -Chats 200
#>
[CmdletBinding()]
param(
    # The fleet.exe to measure; the release build by default.
    [string]$Exe,
    # today: about 30 chats in 6 projects. 200: 200 chats in 25 projects.
    [ValidateSet('today', '200')][string]$Chats = 'today',
    # Where the numbers go; target\measure\fleet-<chats>.json by default.
    [string]$Json,
    # Keeps the window open this many minutes, with files that change all the
    # time, and reads the memory after it.
    [double]$Long = 0,
    # Only the start and the opening, with a corner of the window on the
    # screen: to check that a window beside the monitors is as fast.
    [switch]$OnScreen,
    # For the check of the limits: half a minute hidden, and no run without
    # chats.
    [switch]$Short,
    # Leaves the scratch folder with its log and times.
    [switch]$Keep
)

$ErrorActionPreference = 'Stop'
$repo = Split-Path -Parent $PSScriptRoot
. (Join-Path $PSScriptRoot 'measure-fleet-sums.ps1')
. (Join-Path $PSScriptRoot 'taskbar-watch.ps1')
if (-not $Exe) { $Exe = Join-Path $repo 'target\release\fleet.exe' }
if (-not (Test-Path $Exe)) { Write-Host "There is no $Exe. Run: cargo build --release"; exit 1 }
$Exe = (Resolve-Path $Exe).ProviderPath
if (-not $Json) { $Json = Join-Path $repo "target\measure\fleet-$Chats.json" }
$Json = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($Json)

$root = Join-Path $env:LOCALAPPDATA 'Temp\measure-fleet'
$copy = Join-Path $root 'Programs\Fleet\fleet.exe'
# The long run after them is one more start.
$starts = 4
$busyPercent = 25

Add-Type -TypeDefinition @'
using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Runtime.InteropServices;

public static class FleetProbe {
    [DllImport("kernel32.dll")] static extern bool GetSystemTimes(out long idle, out long kernel, out long user);
    [DllImport("kernel32.dll")] static extern IntPtr OpenThread(uint access, bool inherit, uint id);
    [DllImport("kernel32.dll")] static extern bool CloseHandle(IntPtr handle);
    [DllImport("kernel32.dll")] static extern bool GetThreadTimes(IntPtr thread, out long made, out long ended, out long kernel, out long user);
    [DllImport("kernel32.dll")] static extern int GetThreadDescription(IntPtr thread, out IntPtr text);
    [DllImport("kernel32.dll")] static extern IntPtr LocalFree(IntPtr memory);

    // How busy the whole PC is in this time, in percent.
    public static double Busy(int ms) {
        long idle, kernel, user, idleNow, kernelNow, userNow;
        GetSystemTimes(out idle, out kernel, out user);
        System.Threading.Thread.Sleep(ms);
        GetSystemTimes(out idleNow, out kernelNow, out userNow);
        double all = (kernelNow - kernel) + (userNow - user);
        return all <= 0 ? 0 : 100.0 * (all - (idleNow - idle)) / all;
    }

    [DllImport("ntdll.dll")] static extern int NtQuerySystemInformation(int what, IntPtr into, int size, out int needed);

    // How often each thread of the process was given a processor, by its
    // number: the thread list of SystemProcessInformation (5), 64 bit.
    public static Dictionary<int, long> Wakes(int pid) {
        var all = new Dictionary<int, long>();
        int size = 1 << 22, needed;
        IntPtr memory = Marshal.AllocHGlobal(size);
        try {
            while (NtQuerySystemInformation(5, memory, size, out needed) != 0) {
                if (size > 1 << 27) return all;
                size *= 2;
                memory = Marshal.ReAllocHGlobal(memory, (IntPtr)size);
            }
            for (long at = memory.ToInt64(); ; ) {
                int next = Marshal.ReadInt32((IntPtr)at), threads = Marshal.ReadInt32((IntPtr)(at + 4));
                if (Marshal.ReadInt64((IntPtr)(at + 0x50)) == pid)
                    for (int one = 0; one < threads; one++) {
                        long thread = at + 0x100 + one * 0x50;
                        all[(int)Marshal.ReadInt64((IntPtr)(thread + 0x30))] = (uint)Marshal.ReadInt32((IntPtr)(thread + 0x40));
                    }
                if (next == 0) return all;
                at += next;
            }
        } finally { Marshal.FreeHGlobal(memory); }
    }

    // The processor time of each thread in ms, by its number and name.
    public static Dictionary<string, double> Threads(int pid) {
        var all = new Dictionary<string, double>();
        foreach (ProcessThread one in Process.GetProcessById(pid).Threads) {
            IntPtr thread = OpenThread(0x0800, false, (uint)one.Id);
            if (thread == IntPtr.Zero) continue;
            long made, ended, kernel, user;
            IntPtr text;
            string name = "";
            if (GetThreadDescription(thread, out text) >= 0) { name = Marshal.PtrToStringUni(text); LocalFree(text); }
            if (GetThreadTimes(thread, out made, out ended, out kernel, out user))
                all[one.Id + " " + (name == "" ? "(no name)" : name)] = (kernel + user) / 10000.0;
            CloseHandle(thread);
        }
        return all;
    }
}
'@

# Not Get-FileHash: Windows PowerShell does not find it when PowerShell 7
# started it, as in tools\check.ps1.
function Get-Sha256([string]$Path) {
    $sha = [Security.Cryptography.SHA256]::Create()
    try { [BitConverter]::ToString($sha.ComputeHash([IO.File]::ReadAllBytes($Path))) -replace '-' } finally { $sha.Dispose() }
}

function Get-Copies {
    @(Get-Process fleet -ErrorAction SilentlyContinue | Where-Object { $_.Path -and $_.Path.StartsWith("$root\", [StringComparison]::OrdinalIgnoreCase) })
}

function Get-OwnApps {
    @(Get-Process fleet, wincraft -ErrorAction SilentlyContinue | Where-Object { $_.Path -like "$env:LOCALAPPDATA\Programs\*" -and ((Get-Date) - $_.StartTime).TotalSeconds -gt 10 } | ForEach-Object { $_.Id } | Sort-Object) -join ', '
}

function Wait-Until([int]$Seconds, [string]$What, [scriptblock]$Condition) {
    $timer = [Diagnostics.Stopwatch]::StartNew()
    while (-not (& $Condition)) {
        if ($timer.Elapsed.TotalSeconds -gt $Seconds) { throw "waited $Seconds seconds for $What" }
        Start-Sleep -Milliseconds 50
    }
}

# What keeps the PC busy now, in words; empty when it is at rest.
function Get-Busy {
    $builds = @(Get-Process cargo, rustc, link, cl, msbuild -ErrorAction SilentlyContinue | ForEach-Object { $_.ProcessName } | Sort-Object -Unique)
    if ($builds) { "a build runs ($($builds -join ', '))" }
    $busy = [FleetProbe]::Busy(2000)
    if ($busy -gt $busyPercent) { 'the processor is {0:N0} % busy' -f $busy }
}

# Runs the copy with its own environment, from WMI, so it is not inside the
# package of the app this terminal belongs to.
function Start-Copy([string]$Arguments, [string]$Data) {
    $cmd = Join-Path $root ("run-" + [guid]::NewGuid().ToString('N').Substring(0, 8) + '.cmd')
    Set-Content -Path $cmd -Encoding ascii -Value @('@echo off', 'set FLEET_INSTANCE=measure', 'set FLEET_DEBUG=',
        "set LOCALAPPDATA=$root\Local", "set APPDATA=$Data\Roaming", "set USERPROFILE=$Data\Home",
        "set CLAUDE_CONFIG_DIR=$Data\Home\.claude", "set CODEX_HOME=$Data\Home\.codex", 'set FLEET_INSTALL_DIR=',
        'set FLEET_RELEASES_URL=http://127.0.0.1:9/', 'set FLEET_RELEASES_PAGE_URL=http://127.0.0.1:9/',
        "start `"`" `"$copy`" $Arguments")
    $hidden = New-CimInstance -ClassName Win32_ProcessStartup -ClientOnly -Property @{ ShowWindow = [uint16]0 }
    $made = Invoke-CimMethod Win32_Process -MethodName Create -Arguments @{
        CommandLine = "cmd.exe /c `"$cmd`""; ProcessStartupInformation = $hidden }
    if ($made.ReturnValue -ne 0) { throw "WMI could not start Fleet (result $($made.ReturnValue))" }
}

function Stop-Copy([string]$Data) {
    # On a PC with little memory left a process does not always start.
    foreach ($try in 1, 2) {
        Start-Copy '--quit' $Data
        try { Wait-Until 12 'the test copy to close' { @(Get-Copies).Count -eq 0 }; return } catch { }
    }
    Write-Host 'the test copy did not quit when asked, so it was ended'
    Get-Copies | ForEach-Object { Stop-Process -Id $_.Id -Force }
}

# ---------------------------------------------------------------- one run
$script:times = ''
function Get-Lines {
    if (-not (Test-Path $script:times)) { return @() }
    $stream = [IO.File]::Open($script:times, 'Open', 'Read', 'ReadWrite,Delete')
    try { (New-Object IO.StreamReader($stream)).ReadToEnd() -split "`n" } finally { $stream.Dispose() }
}
function Wait-Phase([string]$Name, [int]$Seconds) {
    Wait-Until $Seconds "the phase $Name" {
        if (@(Get-Copies).Count -eq 0 -and $script:began.Elapsed.TotalSeconds -gt 10) { throw 'the test copy is gone; its log is in ' + "$root\Local\Fleet" }
        (Get-Lines) -contains "{`"phase`":`"$Name`"}"
    }
}
function Start-Run([string]$Plan, [string]$Name, [string]$Data) {
    $script:times = Join-Path $root "$Name.txt"
    $script:began = [Diagnostics.Stopwatch]::StartNew()
    Start-Copy "--measure=${Plan}:$script:times" $Data
    Wait-Phase 'running' 30
    # A PC that is very busy does not tell the path of a process at once.
    Wait-Until 10 'the test copy' { @(Get-Copies).Count -gt 0 }
    @(Get-Copies)[0]
}

$numbers = New-Object Collections.ArrayList
$samples = @{}
function Add-Memory($Process, [string]$Name) {
    $Process.Refresh()
    foreach ($one in @(@($Name, $Process.PrivateMemorySize64), @("$Name.set", $Process.WorkingSet64))) {
        if (-not $samples.ContainsKey($one[0])) { $samples[$one[0]] = @() }
        $samples[$one[0]] += $one[1] / 1MB
    }
}

# ------------------------------------------------------- the files change
$changedAt = @{}
$changes = 0
function Get-ChatId([int]$Chat) { [MeasureData]::Id($Chat) }
# As the Claude app writes a session file: whole, in one step.
function Set-Session([int]$Chat, [scriptblock]$Edit) {
    $path = Join-Path $data "Roaming\Claude\claude-code-sessions\account\space\local_$(Get-ChatId $Chat).json"
    $text = & $Edit ([IO.File]::ReadAllText($path))
    [IO.File]::WriteAllText("$path.new", $text)
    [IO.File]::Replace("$path.new", $path, [NullString]::Value)
}
function Get-UnixMs { ([DateTime]::UtcNow - [DateTime]'1970-01-01').TotalMilliseconds }
# A chat goes on: a line in its transcript and new times in its session file.
function Step-Chat {
    $script:changes++
    $chat = (0, 6, 10, 1)[$script:changes % 4]
    $id = Get-ChatId $chat
    $log = Get-ChildItem (Join-Path $data 'Home\.claude\projects') -Directory | ForEach-Object { Join-Path $_.FullName "$id.jsonl" } | Where-Object { Test-Path $_ } | Select-Object -First 1
    $stamp = [DateTime]::UtcNow.ToString("yyyy-MM-dd'T'HH:mm:ss.fff'Z'")
    [IO.File]::AppendAllText($log, '{"parentUuid":"p","isSidechain":false,"message":{"model":"claude-opus-5-5","id":"msg_more_' + $script:changes +
        '","type":"message","role":"assistant","content":[{"type":"text","text":"Step ' + $script:changes + ' is ready."}],"usage":{"input_tokens":3,"cache_creation_input_tokens":500,"cache_read_input_tokens":90000,"output_tokens":300}},"requestId":"m","type":"assistant","uuid":"m' +
        $script:changes + '","timestamp":"' + $stamp + "`"}`n")
    $now = [long](Get-UnixMs)
    Set-Session $chat { param($text) $text -replace '"lastActivityAt":\d+', "`"lastActivityAt`":$now" }
}
function Step-For([double]$Seconds, [double]$Every) {
    $timer = [Diagnostics.Stopwatch]::StartNew()
    $at = 0
    while ($timer.Elapsed.TotalSeconds -lt $Seconds) {
        if ($timer.Elapsed.TotalSeconds -ge $at * $Every) { Step-Chat; $at++ }
        Start-Sleep -Milliseconds 100
    }
}

# The processor time of the threads since `before`, by name.
function Get-ThreadWork($Before, $After) {
    $by = @{}
    foreach ($key in $After.Keys) {
        $was = if ($Before.ContainsKey($key)) { $Before[$key] } else { 0 }
        $name = $key.Substring($key.IndexOf(' ') + 1)
        $by[$name] += $After[$key] - $was
    }
    $by
}

# ------------------------------------------------------------------ the test
if (@(Get-Copies).Count) { Write-Host "A test copy still runs from $root. Close it first."; exit 1 }
$ownApps = Get-OwnApps
$busy = @(Get-Busy)
if ($busy) { Write-Host "NOT RELIABLE: $($busy -join ', ')." }
if (Test-Path $root) { Remove-Item -Recurse -Force $root }
New-Item -ItemType Directory -Force (Split-Path $copy), "$root\Local\Fleet\plugins", "$root\None\Home\.claude\projects", "$root\None\Roaming\Claude\claude-code-sessions" | Out-Null
Copy-Item $Exe $copy
Set-Content "$root\Local\Fleet\config.json" '{"start_with_windows": false, "palette_hotkey": "Win+Ctrl+Alt+Shift+F23"}' -Encoding ascii
# Fleet's very first start opens its window, over the user's work.
Set-Content "$root\Local\Fleet\plugins\fleet.started.json" '{}' -Encoding ascii
Set-Content "$root\Local\Fleet\plugins\fleet.json" ('{"hotkeys": {"open": "Win+Ctrl+Alt+Shift+F22", "token_mark": "Win+Ctrl+Alt+Shift+F21", "answer_on_card": "Win+Ctrl+Alt+Shift+F20"}, ' +
    '"settings": {"open_with": "Double-click", "notify": false, "answer_from_card": false, "animate_marks": "Always"}}') -Encoding ascii
$data = Join-Path $root 'Data'
$size = if ($Chats -eq '200') { 200, 25 } else { 30, 6 }
& (Join-Path $PSScriptRoot 'measure-fleet-data.ps1') -Root $data -Chats $size[0] -Projects $size[1]

$all = New-Object Collections.ArrayList
$work = @{}
$log = ''
$failed = $false
$timer = [Diagnostics.Stopwatch]::StartNew()
$watch = Start-TaskbarWatch $root
try {
    $words = if ($OnScreen) { 'first,corner' } else { 'first' }
    for ($run = 1; $run -le $starts; $run++) {
        Write-Host "start $run of $starts"
        $process = Start-Run $words "start-$run" $data
        Wait-Phase 'settled' 40
        Start-Sleep -Milliseconds 200
        Add-Memory $process 'memory.start'
        Wait-Phase 'used' 40
        Add-Memory $process 'memory.shown'
        [void]$all.AddRange(@(ConvertFrom-Times (Get-Lines)))
        Stop-Copy $data
    }
    if (-not $OnScreen) {
        Write-Host 'keys, clicks and pages'
        $process = Start-Run 'whole' 'whole' $data
        Wait-Phase 'refresh' 100
        Write-Host 'files that change'
        $before = [FleetProbe]::Threads($process.Id)
        $began = [Diagnostics.Stopwatch]::StartNew()
        foreach ($change in 1..5) {
            # Not in step with Fleet's own look every few seconds.
            Start-Sleep -Milliseconds (400, 1300, 2100, 900, 2700)[$change - 1]
            $changedAt[$change] = Get-UnixMs
            Set-Session 0 { param($text) $text -replace '"title":"[^"]*"', "`"title`":`"Changed file $change`"" }
            Wait-Until 20 "change $change to show" { (Get-Lines) -match "`"changed`":$change[,}]" }
        }
        Wait-Phase 'refreshed' 20
        $minutes = $began.Elapsed.TotalMinutes
        $work.refresh = Get-ThreadWork $before ([FleetProbe]::Threads($process.Id))
        Wait-Phase 'used' 20
        Add-Memory $process 'memory.used'
        if ($Long -gt 0) {
            Write-Host "$Long minutes with files that keep changing"
            Step-For ($Long * 60) 2
            Add-Memory $process 'memory.long'
        }
        Set-Content ([IO.Path]::ChangeExtension($script:times, 'go')) '' -Encoding ascii
        Wait-Phase 'hidden' 10
        Start-Sleep -Seconds 3
        Write-Host $(if ($Short) { 'half a minute hidden' } else { 'one minute hidden' })
        $before = [FleetProbe]::Threads($process.Id)
        $wakes = [FleetProbe]::Wakes($process.Id)
        $process.Refresh()
        $cpu = $process.TotalProcessorTime.TotalMilliseconds
        $began = [Diagnostics.Stopwatch]::StartNew()
        Step-For $(if ($Short) { 30 } else { 60 }) 6
        $process.Refresh()
        $hidden = $began.Elapsed.TotalMinutes
        $cpu = ($process.TotalProcessorTime.TotalMilliseconds - $cpu) / $hidden
        $work.hidden = Get-ThreadWork $before ([FleetProbe]::Threads($process.Id))
        $after = [FleetProbe]::Wakes($process.Id)
        $woke = ($after.Keys | ForEach-Object { $after[$_] - $(if ($wakes.ContainsKey($_)) { $wakes[$_] } else { 0 }) } | Measure-Object -Sum).Sum / $hidden
        Add-Memory $process 'memory.hidden'
        [void]$all.AddRange(@(ConvertFrom-Times (Get-Lines)))
        Stop-Copy $data
        $log = [IO.File]::ReadAllText("$root\Local\Fleet\fleet.log")
    }
    if (-not $OnScreen -and -not $Short) {
        Write-Host 'no chats at all'
        $process = Start-Run 'first,none' 'none' "$root\None"
        Wait-Phase 'settled' 40
        Start-Sleep -Milliseconds 200
        $process.Refresh()
        $noneStart = $process.PrivateMemorySize64 / 1MB
        Wait-Phase 'used' 40
        $process.Refresh()
        $noneShown = $process.PrivateMemorySize64 / 1MB
        Stop-Copy "$root\None"
    }
} catch {
    $failed = $true
    Write-Host "FAIL  $_"
} finally {
    Get-Copies | ForEach-Object { Stop-Process -Id $_.Id -Force -ErrorAction SilentlyContinue }
    $came = @(Stop-TaskbarWatch $watch)
}
if (Test-TaskbarWatch $came) { $failed = $true }

# --------------------------------------------------------------- the numbers
foreach ($number in @(Get-Numbers $all)) { [void]$numbers.Add($number) }
$rows = @($all | Where-Object { $_.changed })
if ($rows) {
    $waits = @($rows | Where-Object { $_.at } | ForEach-Object { $_.at - $changedAt[[int]$_.changed] })
    [void]$numbers.Add((New-Number 'refresh.row' 'ms' $waits ($rows.Count - $waits.Count)))
}
foreach ($pair in @(@('refresh.sessions', 'read 1 changed Claude session files of \d+ in (\d+) ms'), @('refresh.tokens', 'Fleet stats: a pass over \d+ files took (\d+) ms'))) {
    $found = @([regex]::Matches($log, $pair[1]) | ForEach-Object { [double]$_.Groups[1].Value })
    if ($found) { [void]$numbers.Add((New-Number $pair[0] 'ms' $found)) }
}
# Everything but drawing and this measuring itself.
if ($work.refresh) {
    $readers = ($work.refresh.Keys | Where-Object { $_ -notin 'wincraft-ui', 'fleet-measure', '(no name)' } | ForEach-Object { $work.refresh[$_] } | Measure-Object -Sum).Sum
    [void]$numbers.Add((New-Number 'refresh.cpu' 'ms/min' @($readers / $minutes)))
}
foreach ($name in $samples.Keys) { [void]$numbers.Add((New-Number $name 'MB' $samples[$name])) }
if ($noneShown) {
    [void]$numbers.Add((New-Number 'memory.none.start' 'MB' @($noneStart)))
    [void]$numbers.Add((New-Number 'memory.none.shown' 'MB' @($noneShown)))
}
if ($hidden) {
    [void]$numbers.Add((New-Number 'hidden.cpu' 'ms/min' @($cpu)))
    [void]$numbers.Add((New-Number 'hidden.wakes' '1/min' @($woke)))
}
$names = @($measureWords.Keys)
$numbers = @($numbers | Sort-Object { $names.IndexOf($_.name) })

$busy += @(Get-Busy | Where-Object { $_ -notin $busy })
$window = $all | Where-Object { $_.fact -eq 'window' } | Select-Object -Last 1
$tabs = $all | Where-Object { $_.fact -eq 'tabs' } | Select-Object -Last 1
if ($tabs) { Write-Host "measured with $($tabs.open) open tabs" }
$system = Get-CimInstance Win32_OperatingSystem
$result = [ordered]@{
    measured = (Get-Date).ToString('yyyy-MM-dd HH:mm')
    exe = [ordered]@{ version = (Get-Item $Exe).VersionInfo.ProductVersion; sha256 = Get-Sha256 $Exe }
    chats = $size[0]
    tabs = $tabs.open
    reliable = -not $busy -and -not $failed
    busy = @($busy)
    window = [ordered]@{ width = $window.width; height = $window.height; scale = $window.scale; on_screen = [bool]$OnScreen }
    pc = [ordered]@{
        processor = (Get-CimInstance Win32_Processor | Select-Object -First 1).Name.Trim()
        threads = [Environment]::ProcessorCount
        memory_gb = [math]::Round($system.TotalVisibleMemorySize / 1MB)
        graphics = @(Get-CimInstance Win32_VideoController | ForEach-Object { $_.Name })
        windows = $system.BuildNumber
    }
    numbers = $numbers
    threads = [ordered]@{ refresh_ms = $work.refresh; hidden_ms = $work.hidden }
}
New-Item -ItemType Directory -Force (Split-Path $Json) | Out-Null
[IO.File]::WriteAllText($Json, ($result | ConvertTo-Json -Depth 6))

Write-Host ''
Write-Host ("Fleet {0}, {1} chats, window {2} x {3} px at {4:N0} %, measured in {5:N0} s" -f $result.exe.version, $size[0], $window.width, $window.height, (100 * $window.scale), $timer.Elapsed.TotalSeconds)
Format-Numbers $numbers | ForEach-Object { Write-Host $_ }
foreach ($part in 'refresh', 'hidden') {
    if ($work[$part]) {
        $top = $work[$part].GetEnumerator() | Sort-Object Value -Descending | Select-Object -First 6 | ForEach-Object { '{0} {1:N0}' -f $_.Key, $_.Value }
        Write-Host "processor time by thread, $part, ms: $($top -join ', ')"
    }
}
if ($busy) { Write-Host "NOT RELIABLE: $($busy -join ', ')." }
Write-Host "written: $Json"

if ((Get-OwnApps) -ne $ownApps) { Write-Host "note: your own apps were restarted meanwhile ($ownApps, now $(Get-OwnApps))" }
if ($Keep -or $failed) {
    Write-Host "the scratch folder is left: $root"
} else {
    Start-Sleep -Milliseconds 500
    Remove-Item -Recurse -Force $root -ErrorAction SilentlyContinue
}
if ($failed) { exit 1 }
exit 0
