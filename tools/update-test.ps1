<#
.SYNOPSIS
Installs, updates and uninstalls a test copy of one app, WinCraft or Fleet,
against a made-up release page on this PC, and checks every step.

.DESCRIPTION
The steps, in order:
1. install     <app>.exe --install copies the exe, makes the Start menu
               shortcut and starts the copy.
2. damaged     an update whose download does not match its checksum is
               refused and the old version stays. GitHub's API answers "limit
               reached" here, so this also tests the way round it: the
               releases page's redirect, or its feed for an app below 1.0.0.
3. rollback    an update to a program that never says it is healthy is undone
               and the old version runs again.
4. update      the running copy, asked by a second start with --update, updates
               to a good build: the new version runs and the old file is gone.
5. uninstall   <app>.exe --uninstall closes it and removes the shortcut; the
               program and the settings stay.
6. real PC     your own logon tasks, Run values, PATH, Start menu shortcuts,
               Claude Code settings and running WinCraft are as they were.

Everything is a test instance (<APP>_INSTANCE=updtest) with its own
LOCALAPPDATA, APPDATA and USERPROFILE in %LOCALAPPDATA%\Temp\<app>-update-test,
so nothing of yours is read or changed. The copies are started through WMI
(Win32_Process.Create), because an install refuses to run inside another app's
package, and a terminal opened by Claude Desktop is inside one. Only processes
whose exe is in that folder are ever stopped. No internet, no key or click is
sent. A tray icon shows while it runs, about three minutes.

Exit code: 0 when every step passed, 1 at the first failure.

.PARAMETER OldExe
The version that is installed first. Default: target\release\<app>.exe.

.PARAMETER NewExe
The version it updates to. Default: a copy of OldExe with a few bytes added at
its end, which runs the same and has another checksum.

.EXAMPLE
powershell -NoProfile -ExecutionPolicy Bypass -File tools\update-test.ps1 -App fleet
#>
[CmdletBinding()]
param(
    [ValidateSet('wincraft', 'fleet')]
    [string]$App = 'wincraft',
    [string]$OldExe,
    [string]$NewExe,
    # Fleet only: opens the test copy's window before the last update, and
    # checks that it is open again after it, at its place and without taking the
    # keyboard. The window shows on your screen for about half a minute.
    [switch]$Window,
    # Leaves the scratch folder with its logs in place.
    [switch]$Keep
)

$ErrorActionPreference = 'Stop'
$repo = Split-Path -Parent $PSScriptRoot
$name = if ($App -eq 'fleet') { 'Fleet' } else { 'WinCraft' }
$prefix = $App.ToUpperInvariant()
$exeName = "$App.exe"
if (-not $OldExe) { $OldExe = Join-Path $repo "target\release\$exeName" }
if (-not (Test-Path $OldExe)) { Write-Host "No $OldExe. Build it first: cargo build --release"; exit 1 }

$root = Join-Path $env:LOCALAPPDATA "Temp\$App-update-test"
. (Join-Path $PSScriptRoot 'taskbar-watch.ps1')
$programs = Join-Path $root "Programs\$name"
$installed = Join-Path $programs $exeName
$data = Join-Path $root $name
$logFile = Join-Path $data "$App.log"
$shortcut = Join-Path $root "Roaming\Microsoft\Windows\Start Menu\Programs\$name.updtest.lnk"

# "--update" came with these versions; an older -OldExe has the test flag only.
$firstWithFlag = if ($App -eq 'fleet') { '0.6.0' } else { '0.32.0' }
$knowsUpdate = [version](Get-Item $OldExe).VersionInfo.ProductVersion -ge [version]$firstWithFlag
$updateFlag = if ($knowsUpdate) { '--update' } else { '--update-now' }

if ($Window) {
    Add-Type -Namespace UpdTest -Name Win -MemberDefinition @'
[StructLayout(LayoutKind.Sequential)] public struct Rect { public int L, T, R, B; }
delegate bool Each(IntPtr window, IntPtr data);
[DllImport("user32.dll")] static extern bool EnumWindows(Each each, IntPtr data);
[DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr window, out uint process);
[DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr window);
[DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr window, out Rect rect);
[DllImport("user32.dll")] static extern IntPtr GetForegroundWindow();
public static uint Front() { uint id; GetWindowThreadProcessId(GetForegroundWindow(), out id); return id; }
public static string Biggest(uint process) {
    string found = ""; long most = 40000;
    EnumWindows((window, data) => {
        uint id; Rect r; GetWindowThreadProcessId(window, out id);
        if (id == process && IsWindowVisible(window) && GetWindowRect(window, out r)) {
            long area = (long)(r.R - r.L) * (r.B - r.T);
            if (area > most) { most = area; found = r.L + "," + r.T + " " + (r.R - r.L) + "x" + (r.B - r.T); }
        }
        return true;
    }, IntPtr.Zero);
    return found;
}
'@
}

# ---------------------------------------------------------------- processes
function Get-Copies {
    @(Get-CimInstance Win32_Process | Where-Object {
            $_.ExecutablePath -and $_.ExecutablePath.StartsWith("$root\", [StringComparison]::OrdinalIgnoreCase) })
}

function Get-Hash([string]$path) {
    if (Test-Path $path) { (Get-FileHash $path -Algorithm SHA256).Hash } else { '' }
}

# What this script must not change, as text to compare. A call from a Claude
# Code hook is a process of the app too, and ends by itself, so it is left out;
# in its first moment it has no command line yet.
function Get-RealPc {
    $values = {
        param($key, $filter)
        # A new PC has no Run key until the first program asks for one.
        if (-not (Test-Path $key)) { return }
        (Get-Item $key).Property | Where-Object { $_ -match $filter } |
            ForEach-Object { "$_=" + (Get-Item $key).GetValue($_, '', 'DoNotExpandEnvironmentNames') }
    }
    $menu = Join-Path $env:APPDATA 'Microsoft\Windows\Start Menu\Programs'
    $claude = if ($env:CLAUDE_CONFIG_DIR) { $env:CLAUDE_CONFIG_DIR } else { Join-Path $env:USERPROFILE '.claude' }
    [ordered]@{
        'logon tasks'          = @(schtasks.exe /Query /FO CSV /NH | Where-Object { $_ -match '\\(WinCraft|Fleet)[^\\]*"' } |
                ForEach-Object { ($_ -split '","')[0].Trim('"') } | Sort-Object -Unique) -join '; '
        'Run values'           = @(& $values 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run' '^(WinCraft|Fleet)') -join '; '
        'PATH'                 = @(& $values 'HKCU:\Environment' '^Path$') -join '; '
        'Start menu shortcuts' = @(Get-ChildItem $menu -Filter *.lnk | Where-Object { $_.Name -match '^(WinCraft|Fleet)' } |
                ForEach-Object { "$($_.Name) $(Get-Hash $_.FullName)" }) -join '; '
        'installed exes'       = @('WinCraft\wincraft.exe', 'Fleet\fleet.exe' |
                ForEach-Object { "$_ $(Get-Hash (Join-Path $env:LOCALAPPDATA "Programs\$_"))" }) -join '; '
        'Claude Code settings' = Get-Hash (Join-Path $claude 'settings.json')
        'running apps'         = @(Get-CimInstance Win32_Process -Filter "Name='wincraft.exe' OR Name='fleet.exe'" |
                Where-Object { $_.CommandLine -and $_.CommandLine -notmatch ' --(claude-hook|waiting|answered)\b' -and
                    # What runs from the Temp folder is a test copy, of this script or of another one.
                    "$($_.ExecutablePath)" -notlike "$env:LOCALAPPDATA\Temp\*" } | ForEach-Object { $_.ProcessId } | Sort-Object) -join '; '
    }
}

# Runs the test copy with its own environment, from WMI. -Wait gives back its
# output and exit code.
function Start-Copy([string]$Exe, [string]$Arguments, [switch]$Wait) {
    $id = [guid]::NewGuid().ToString('N').Substring(0, 8)
    $cmd = Join-Path $root "run-$id.cmd"
    $out = Join-Path $root "run-$id.txt"
    $code = Join-Path $root "run-$id.code"
    $lines = @('@echo off',
        "set ${prefix}_INSTANCE=updtest",
        "set ${prefix}_RELEASES_URL=$base/api",
        "set ${prefix}_RELEASES_PAGE_URL=$base/$(if ($App -eq 'fleet') { 'releases.atom' } else { 'releases/latest' })",
        "set ${prefix}_INSTALL_DIR=",
        "set LOCALAPPDATA=$root",
        "set APPDATA=$root\Roaming",
        "set USERPROFILE=$root\Home",
        "set CLAUDE_CONFIG_DIR=$root\Home\.claude")
    if ($Wait) {
        $lines += "start `"`" /b /wait `"$Exe`" $Arguments > `"$out`" 2>&1"
        $lines += ">`"$code`" echo %errorlevel%"
    } else {
        $lines += "start `"`" `"$Exe`" $Arguments"
    }
    Set-Content -Path $cmd -Value $lines -Encoding ascii
    $hidden = New-CimInstance -ClassName Win32_ProcessStartup -ClientOnly -Property @{ ShowWindow = [uint16]0 }
    $made = Invoke-CimMethod Win32_Process -MethodName Create -Arguments @{
        CommandLine = "cmd.exe /c `"$cmd`""; ProcessStartupInformation = $hidden }
    if ($made.ReturnValue -ne 0) { throw "WMI could not start $Exe (result $($made.ReturnValue))" }
    if (-not $Wait) { return }
    Wait-Until 40 "$exeName $Arguments to end" { Test-Path $code }
    Start-Sleep -Milliseconds 200
    [pscustomobject]@{ Code = [int](Get-Content $code -Raw).Trim(); Text = (Get-Content $out -Raw) }
}

function Wait-Until([int]$Seconds, [string]$What, [scriptblock]$Condition) {
    $timer = [Diagnostics.Stopwatch]::StartNew()
    while (-not (& $Condition)) {
        if ($timer.Elapsed.TotalSeconds -gt $Seconds) { throw "waited $Seconds seconds for $What" }
        Start-Sleep -Milliseconds 500
    }
}

function Assert([bool]$Condition, [string]$What) {
    if (-not $Condition) { throw $What }
}

function Test-Log([string]$Text) {
    # The app holds the log open for writing, so it is read with sharing.
    if (-not (Test-Path $logFile)) { return $false }
    $stream = [IO.File]::Open($logFile, 'Open', 'Read', 'ReadWrite,Delete')
    try { (New-Object IO.StreamReader($stream)).ReadToEnd().Contains($Text) } finally { $stream.Dispose() }
}

function Stop-Copy {
    $null = Start-Copy $installed '--quit' -Wait
    Wait-Until 20 "the test copy to close" { @(Get-Copies).Count -eq 0 }
}

# The copy installs a version it knows without asking again. The made-up GitHub
# takes the last one away, so the stopped copy has to forget it.
function Clear-Known {
    $file = Join-Path $data 'config.json'
    $config = Get-Content $file -Raw | ConvertFrom-Json
    if (-not $config.updates) { return }
    $config.updates.latest = ''
    $config.updates.last_check = 0
    [IO.File]::WriteAllText($file, ($config | ConvertTo-Json -Depth 20))
}

# Offers one release and starts the installed copy with --update, which checks
# and installs at once. With -Running the copy runs already and a second start
# asks it, as "Update Fleet" in WinCraft's palette does.
function Start-Update([string]$Tag, [string]$Serve, [string]$Sums, [switch]$Limited, [switch]$Running) {
    Stop-Copy
    Clear-Known
    $server.Tag = $Tag
    $server.Exe = [IO.File]::ReadAllBytes($Serve)
    $server.Sums = "$((Get-Hash $Sums).ToLowerInvariant())  $exeName`r`n"
    $server.Limited = [bool]$Limited
    $server.Asked.Clear()
    if ($Running) {
        Start-Copy $installed ''
        Wait-Until 20 'the installed copy to run' { @(Get-Running '').Count -eq 1 }
        Start-Sleep -Seconds 2
        if ($Window) { Open-Window }
    }
    Start-Copy $installed $updateFlag
}

# A second start shows the window of the copy that runs.
function Open-Window {
    Start-Copy $installed ''
    Wait-Until 20 'the window to open' { [UpdTest.Win]::Biggest(@(Get-Copies)[0].ProcessId) }
    Start-Sleep -Seconds 2
    $script:placed = [UpdTest.Win]::Biggest(@(Get-Copies)[0].ProcessId)
}

function Get-Running([string]$Argument) {
    @(Get-Copies | Where-Object { $_.ExecutablePath -eq $installed -and $_.CommandLine -like "*$Argument*" })
}

# ------------------------------------------------------ the made-up GitHub
# A small web server on 127.0.0.1 in a thread of this script. $server is what
# it offers now; no tag means that nothing is published.
$server = [hashtable]::Synchronized(@{
        Tag = ''; Exe = [byte[]]@(); Sums = ''; Limited = $false; ExeName = $exeName; List = ($App -eq 'fleet')
        Asked = [Collections.ArrayList]::Synchronized((New-Object Collections.ArrayList)) })
$listener = New-Object Net.Sockets.TcpListener([Net.IPAddress]::Loopback, 0)
$listener.Start()
$base = "http://127.0.0.1:$($listener.LocalEndpoint.Port)"
$serve = {
    param($listener, $server, $base)
    while ($true) {
        try { $client = $listener.AcceptTcpClient() } catch { return }
        try {
            $client.ReceiveTimeout = 5000
            $stream = $client.GetStream()
            $reader = New-Object IO.StreamReader($stream, [Text.Encoding]::ASCII)
            $verb, $path = ($reader.ReadLine() -split ' ')[0, 1]
            while ($reader.ReadLine()) { }
            [void]$server.Asked.Add("$verb $path")
            $status = '200 OK'; $extra = ''; $body = [byte[]]@()
            $utf8 = [Text.Encoding]::UTF8
            $tag = $server.Tag
            $files = "$base/releases/download/$tag"
            if (-not $tag) { $status = '404 Not Found' }
            elseif ($path -eq '/api' -and $server.Limited) { $status = '403 Forbidden'; $extra = "retry-after: 60`r`n" }
            elseif ($path -eq '/api') {
                $release = [ordered]@{ tag_name = $tag; body = 'A made-up release.'; html_url = "$base/releases/tag/$tag"; draft = $false
                    prerelease = $server.List
                    assets = @($server.ExeName, 'SHA256SUMS.txt' | ForEach-Object { @{ name = $_; browser_download_url = "$files/$_" } }) }
                $older = [ordered]@{ tag_name = 'v0.0.1'; prerelease = $true; assets = @() }
                $json = if ($server.List) { ConvertTo-Json -Depth 5 @($older, $release) } else { ConvertTo-Json -Depth 5 $release }
                $body = $utf8.GetBytes($json)
            }
            elseif ($path -eq '/releases/latest') { $status = '302 Found'; $extra = "Location: $base/releases/tag/$tag`r`n" }
            elseif ($path -eq '/releases.atom') {
                $body = $utf8.GetBytes("<feed><link href=`"$base/releases`"/><entry><link href=`"$base/releases/tag/v0.0.1`"/></entry>" +
                    "<entry><link href=`"$base/releases/tag/$tag`"/></entry></feed>")
            }
            elseif ($path -eq "/releases/download/$tag/$($server.ExeName)") { $body = $server.Exe }
            elseif ($path -eq "/releases/download/$tag/SHA256SUMS.txt") { $body = $utf8.GetBytes($server.Sums) }
            else { $status = '404 Not Found' }
            $head = $utf8.GetBytes("HTTP/1.1 $status`r`n${extra}Content-Length: $($body.Length)`r`nConnection: close`r`n`r`n")
            $stream.Write($head, 0, $head.Length)
            if ($verb -ne 'HEAD') { $stream.Write($body, 0, $body.Length) }
            $stream.Flush()
        } catch { [void]$server.Asked.Add("server error: $_") } finally { $client.Dispose() }
    }
}

function Invoke-Step([string]$Step, [scriptblock]$Work) {
    $timer = [Diagnostics.Stopwatch]::StartNew()
    try { $said = & $Work } catch {
        Write-Host ("FAIL  {0,-10} {1,5:N0}s  {2}" -f $Step, $timer.Elapsed.TotalSeconds, $_)
        throw
    }
    Write-Host ("ok    {0,-10} {1,5:N0}s  {2}" -f $Step, $timer.Elapsed.TotalSeconds, ($said -join ' '))
}

# ---------------------------------------------------------------- the test
if (@(Get-Copies).Count) { Write-Host "A test copy still runs from $root. Close it first."; exit 1 }
if (Test-Path $root) { Remove-Item -Recurse -Force $root }
$downloads = Join-Path $root 'Downloads'
New-Item -ItemType Directory -Force $downloads, (Join-Path $data 'plugins'), (Join-Path $root 'Home\.claude'), (Join-Path $root 'Roaming') | Out-Null
# Fleet's very first start opens its window, which would come up over the
# user's work. This note says it ran before.
# The old file names are on purpose: an older -OldExe reads them, and a newer
# one moves them, so each run also tries the move.
if ($App -eq 'fleet') { Set-Content (Join-Path $data 'plugins\claude_deck.started.json') '{}' -Encoding ascii }
$source = Join-Path $downloads $exeName
Copy-Item $OldExe $source
$oldHash = Get-Hash $source

# WinCraft runs with no plugin. The deck is all of Fleet and cannot be off, so
# it gets hotkeys that nobody presses: the usual ones may be in use.
if ($App -eq 'wincraft') {
    foreach ($plugin in (Get-Content (Join-Path $repo 'plugins.json') -Raw | ConvertFrom-Json).plugins) {
        Set-Content (Join-Path $data "plugins\$($plugin.id).json") '{"enabled": false}' -Encoding ascii
    }
    # An older exe given with -OldExe knows the Fleet tool by its old name.
    Set-Content (Join-Path $data 'plugins\claude_deck.json') '{"enabled": false}' -Encoding ascii
} else {
    Set-Content (Join-Path $data 'plugins\claude_deck.json') ('{"hotkeys": {"open": "Win+Ctrl+Alt+Shift+F22", ' +
        '"token_mark": "Win+Ctrl+Alt+Shift+F21", "answer_on_card": "Win+Ctrl+Alt+Shift+F20"}}') -Encoding ascii
}
# No logon task, and a palette hotkey that nobody presses.
Set-Content (Join-Path $data 'config.json') '{"start_with_windows": false, "palette_hotkey": "Win+Ctrl+Alt+Shift+F23"}' -Encoding ascii

$good = Join-Path $root 'new.bin'
if ($NewExe) {
    Copy-Item $NewExe $good
} else {
    Copy-Item $source $good
    Add-Content $good -Value 'a newer build' -Encoding ascii
}
$bad = Join-Path $root 'bad.bin'
$bytes = [IO.File]::ReadAllBytes($good)
$bytes[$bytes.Length - 1] = $bytes[$bytes.Length - 1] -bxor 1
[IO.File]::WriteAllBytes($bad, $bytes)

# A program that starts and then says nothing, as a hanging build would.
$silent = Join-Path $root 'silent.bin'
$silentCode = Join-Path $root 'silent.cs'
Set-Content $silentCode 'static class Silent { static void Main() { System.Threading.Thread.Sleep(600000); } }' -Encoding ascii
& "$env:WINDIR\Microsoft.NET\Framework64\v4.0.30319\csc.exe" /nologo /target:winexe "/out:$silent" $silentCode | Out-Host
if (-not (Test-Path $silent)) { Write-Host 'csc.exe could not build the silent program'; exit 1 }

$before = Get-RealPc
$shell = [PowerShell]::Create().AddScript($serve).AddArgument($listener).AddArgument($server).AddArgument($base)
$null = $shell.BeginInvoke()
$failed = $false
$watch = Start-TaskbarWatch $root
Write-Host "$name $((Get-Item $OldExe).VersionInfo.ProductVersion) from $OldExe"
try {
    Invoke-Step 'install' {
        $ran = Start-Copy $source '--install' -Wait
        Assert ($ran.Code -eq 0) "--install ended with $($ran.Code): $($ran.Text)"
        Assert ((Get-Hash $installed) -eq $oldHash) "$installed is not the exe that was installed"
        Assert (Test-Path $shortcut) "no shortcut at $shortcut"
        Wait-Until 20 'the installed copy to run' { @(Get-Running '').Count -eq 1 -and (Test-Log 'is running') }
        "in Programs\$name, shortcut $(Split-Path -Leaf $shortcut), running"
    }
    Invoke-Step 'damaged' {
        Start-Update 'v99.0.1' $bad $good -Limited
        Wait-Until 40 'the refusal in the log' { Test-Log 'does not match its checksum' }
        Assert ((Get-Hash $installed) -eq $oldHash) 'the installed exe changed'
        Assert (@(Get-Running $updateFlag).Count -eq 1) 'the old version does not run any more'
        Assert (-not (Test-Path (Join-Path $programs "$App.new.exe"))) 'the damaged download was kept'
        "refused, the old version still runs; asked: $($server.Asked -join ', ')"
    }
    Invoke-Step 'rollback' {
        Start-Update 'v99.0.2' $silent $silent
        Wait-Until 40 'the silent program to be in place' { (Get-Hash $installed) -eq (Get-Hash $silent) }
        Wait-Until 90 'the old version to come back' { @(Get-Running '--update-failed').Count -eq 1 }
        Assert ((Get-Hash $installed) -eq $oldHash) 'the old exe is not back in place'
        Assert (Test-Log 'did not report healthy within 60 seconds and was ended') 'the log does not say why'
        Wait-Until 20 'the update to be tidied up' { @(Get-ChildItem $programs).Count -eq 1 }
        'the silent program was ended, the old version is back and runs'
    }
    Invoke-Step 'update' {
        Start-Update 'v99.0.3' $good $good -Running:$knowsUpdate
        Wait-Until 40 'the new version to run' { @(Get-Running '--updated-from').Count -eq 1 }
        Wait-Until 60 'the healthy signal' { Test-Log 'v99.0.3 reported healthy; the old version ends here' }
        Assert ((Get-Hash $installed) -eq (Get-Hash $good)) 'the installed exe is not the new one'
        Wait-Until 40 'the old file to go' { -not (Test-Path (Join-Path $programs "$App.old.exe")) }
        Assert (@(Get-Running '').Count -eq 1) 'not exactly one copy runs'
        if ($Window) {
            $new = @(Get-Copies)[0].ProcessId
            Wait-Until 20 'the window to come back' { [UpdTest.Win]::Biggest($new) }
            Start-Sleep -Seconds 1
            $back = [UpdTest.Win]::Biggest($new)
            Assert ($back -eq $placed) "the window was at $placed and came back at $back"
            Assert ([UpdTest.Win]::Front() -ne $new) 'the window took the keyboard'
            "the window is back at $back, without the keyboard;"
        }
        "$((Get-Item $installed).VersionInfo.ProductVersion) runs and is healthy; asked: $($server.Asked -join ', ')"
    }
    Invoke-Step 'uninstall' {
        $ran = Start-Copy $installed '--uninstall' -Wait
        Assert ($ran.Code -eq 0) "--uninstall ended with $($ran.Code): $($ran.Text)"
        Wait-Until 20 'the copy to close' { @(Get-Copies).Count -eq 0 }
        Assert (-not (Test-Path $shortcut)) 'the shortcut is still there'
        Assert ((Test-Path $installed) -and (Test-Path (Join-Path $data 'config.json'))) 'the program or the settings are gone'
        'closed, no shortcut, program and settings left in place'
    }
} catch {
    $failed = $true
    Write-Host "      asked: $($server.Asked -join ', ')"
    if (Test-Path $logFile) { Get-Content $logFile -Tail 15 | ForEach-Object { Write-Host "      $_" } }
} finally {
    Get-Copies | ForEach-Object { Stop-Process -Id $_.ProcessId -Force -ErrorAction SilentlyContinue }
    $came = @(Stop-TaskbarWatch $watch)
    $listener.Stop()
    $shell.Dispose()
}
if (Test-TaskbarWatch $came) { $failed = $true }

$after = Get-RealPc
$changed = @($before.Keys | Where-Object { $before[$_] -ne $after[$_] })
if ($changed) {
    $failed = $true
    foreach ($what in $changed) { Write-Host "FAIL  real PC           $what changed: '$($before[$what])' is now '$($after[$what])'" }
} else {
    Write-Host "ok    real PC           unchanged: $($before.Keys -join ', ')"
}

if ($Keep -or $failed) {
    Write-Host "the scratch folder is left: $root"
} else {
    Start-Sleep -Seconds 1
    Remove-Item -Recurse -Force $root -ErrorAction SilentlyContinue
}
if ($failed) { exit 1 }
exit 0
