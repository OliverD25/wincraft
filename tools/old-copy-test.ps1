<#
.SYNOPSIS
Runs old test copies of Fleet and WinCraft where a newer version ran before,
and checks that they say so and that their buttons put it right.

.DESCRIPTION
The steps:
1. not old         a first start with empty data, a newer version, the same one
                   again from another folder, and a version put back by a
                   failed update: none of them says that it is old.
2. Fleet, open     an old Fleet runs from Downloads next to the newer installed
                   one: it says so, and WinCraft sees it too. "Open the
                   installed one" does that with no download.
3. Fleet removed   its installed exe goes away, and WinCraft sees that.
4. Fleet, damaged  "Install the newest", and the download does not match its
                   checksum: the old copy keeps running.
5. Fleet, install  the same with a good download: the old copy closes, and the
                   installed newest one runs.
6. WinCraft asks   the buttons of WinCraft's own notices do the same for an old
                   Fleet and for a removed one.
7. WinCraft, open and WinCraft, install: steps 2 and 5 for an old WinCraft.
8. real PC         your own logon tasks, Run values, PATH, Start menu
                   shortcuts, installed exes, Claude Code settings and running
                   apps are as they were.

Everything is a test instance (<APP>_INSTANCE=oldcopy) with its own
LOCALAPPDATA, APPDATA and USERPROFILE in %LOCALAPPDATA%\Temp\old-copy-test.
"Downloads" is a folder in there, not yours. The new versions come from a
made-up release page on this PC. A test copy shows no strip's window and no
notice: the flag --press-old-copy does what their button does, and the logs
tell the rest. The copies are started through WMI, as in update-test.ps1. Only
processes whose exe is in that folder are ever stopped. No key or click is
sent. Two tray icons show while it runs, under two minutes.

Exit code: 0 when every step passed, 1 at the first failure.

.PARAMETER Old
The folder with wincraft.exe and fleet.exe in lower versions than -New, built
from the same code or later code than the red strip. To make them, lower both
versions in Cargo.toml, build into another folder and put the versions back:
$env:CARGO_TARGET_DIR = 'target\older'; cargo build --release

.PARAMETER New
The folder with both exes to test. Default: target\release.

.EXAMPLE
powershell -NoProfile -ExecutionPolicy Bypass -File tools\old-copy-test.ps1 -Old target\older\release
#>
[CmdletBinding()]
param(
    [string]$Old,
    [string]$New,
    # Leaves the scratch folder with its logs in place.
    [switch]$Keep
)

$ErrorActionPreference = 'Stop'
$repo = Split-Path -Parent $PSScriptRoot
if (-not $Old) { $Old = Join-Path $repo 'target\older\release' }
if (-not $New) { $New = Join-Path $repo 'target\release' }
$root = Join-Path $env:LOCALAPPDATA 'Temp\old-copy-test'
. (Join-Path $PSScriptRoot 'taskbar-watch.ps1')
$names = @{ wincraft = 'WinCraft'; fleet = 'Fleet' }

$from = @{}; $to = @{}
foreach ($app in 'wincraft', 'fleet') {
    foreach ($folder in $Old, $New) {
        if (-not (Test-Path (Join-Path $folder "$app.exe"))) { Write-Host "No $folder\$app.exe. See the help of this script."; exit 1 }
    }
    $from[$app] = (Get-Item (Join-Path $Old "$app.exe")).VersionInfo.FileVersion
    $to[$app] = (Get-Item (Join-Path $New "$app.exe")).VersionInfo.FileVersion
    if ([version]$from[$app] -ge [version]$to[$app]) { Write-Host "$app.exe in $Old is not older than the one in $New"; exit 1 }
}

function Get-Installed([string]$App) { Join-Path $root "Programs\$($names[$App])\$App.exe" }
function Get-Download([string]$App) { Join-Path $root "Downloads\$App.exe" }
function Get-NewCopy([string]$App) { Join-Path $root "Newer\$App.exe" }
function Get-Copies([string]$App) {
    @(Get-CimInstance Win32_Process | Where-Object {
            $_.ExecutablePath -and $_.ExecutablePath.StartsWith("$root\", [StringComparison]::OrdinalIgnoreCase) -and
            (Split-Path -Leaf $_.ExecutablePath) -like "$App*.exe*" })
}
# The one copy of the app that runs is this exe.
function Test-Runs([string]$App, [string]$Exe) {
    $copies = @(Get-Copies $App)
    $copies.Count -eq 1 -and $copies[0].ExecutablePath -eq $Exe
}

function Get-Hash([string]$path) {
    if (Test-Path $path) { (Get-FileHash $path -Algorithm SHA256).Hash } else { '' }
}

# What this script must not change, as text to compare (as update-test.ps1).
function Get-RealPc {
    $values = {
        param($key, $filter)
        if (-not (Test-Path $key)) { return }
        (Get-Item $key).Property | Where-Object { $_ -match $filter } |
            ForEach-Object { "$_=" + (Get-Item $key).GetValue($_, '', 'DoNotExpandEnvironmentNames') }
    }
    $menu = Join-Path $env:APPDATA 'Microsoft\Windows\Start Menu\Programs'
    $real = if ($env:CLAUDE_CONFIG_DIR) { $env:CLAUDE_CONFIG_DIR } else { Join-Path $env:USERPROFILE '.claude' }
    [ordered]@{
        'logon tasks'          = @(schtasks.exe /Query /FO CSV /NH | Where-Object { $_ -match '\\(WinCraft|Fleet)[^\\]*"' } |
                ForEach-Object { ($_ -split '","')[0].Trim('"') } | Sort-Object -Unique) -join '; '
        'Run values'           = @(& $values 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run' '^(WinCraft|Fleet)') -join '; '
        'PATH'                 = @(& $values 'HKCU:\Environment' '^Path$') -join '; '
        'Start menu shortcuts' = @(Get-ChildItem $menu -Filter *.lnk | Where-Object { $_.Name -match '^(WinCraft|Fleet)' } |
                ForEach-Object { "$($_.Name) $(Get-Hash $_.FullName)" }) -join '; '
        'installed exes'       = @('WinCraft\wincraft.exe', 'Fleet\fleet.exe' |
                ForEach-Object { "$_ $(Get-Hash (Join-Path $env:LOCALAPPDATA "Programs\$_"))" }) -join '; '
        'Claude Code settings' = Get-Hash (Join-Path $real 'settings.json')
        'running apps'         = @(Get-CimInstance Win32_Process -Filter "Name='wincraft.exe' OR Name='fleet.exe'" |
                Where-Object { $_.CommandLine -and $_.CommandLine -notmatch ' --(claude-hook|waiting|answered)\b' -and
                    # What runs from the Temp folder is a test copy, of this script or of another one.
                    "$($_.ExecutablePath)" -notlike "$env:LOCALAPPDATA\Temp\*" -and
                    # A short call of a command line is no running app.
                    ((Get-Date) - $_.CreationDate).TotalSeconds -gt 10 } | ForEach-Object { $_.ProcessId } | Sort-Object) -join '; '
    }
}

function Wait-Until([int]$Seconds, [string]$What, [scriptblock]$Condition) {
    $timer = [Diagnostics.Stopwatch]::StartNew()
    while (-not (& $Condition)) {
        if ($timer.Elapsed.TotalSeconds -gt $Seconds) { throw "waited $Seconds seconds for $What" }
        Start-Sleep -Milliseconds 300
    }
}

function Assert([bool]$Condition, [string]$What) {
    if (-not $Condition) { throw $What }
}

# Runs a copy with its own environment, from WMI. -Wait gives back its exit code.
function Start-Copy([string]$Exe, [string]$Arguments, [switch]$Wait) {
    $id = [guid]::NewGuid().ToString('N').Substring(0, 8)
    $cmd = "$root\run-$id.cmd"; $code = "$root\run-$id.code"
    $lines = @('@echo off',
        "set LOCALAPPDATA=$root", "set APPDATA=$root\Roaming", "set USERPROFILE=$root\Home",
        "set CLAUDE_CONFIG_DIR=$root\Home\.claude", "set CODEX_HOME=$root\Home\.codex")
    foreach ($one in 'wincraft', 'fleet') {
        $page = if ($one -eq 'fleet') { 'releases.atom' } else { 'releases/latest' }
        $prefix = $one.ToUpperInvariant()
        $lines += "set ${prefix}_INSTANCE=oldcopy", "set ${prefix}_INSTALL_DIR=",
        "set ${prefix}_RELEASES_URL=$base/$one/api", "set ${prefix}_RELEASES_PAGE_URL=$base/$one/$page"
    }
    $lines += "`"$Exe`" $Arguments <nul >`"$root\run-$id.txt`" 2>&1", ">`"$code`" echo %errorlevel%"
    Set-Content -Path $cmd -Encoding ascii -Value $lines
    $hidden = New-CimInstance -ClassName Win32_ProcessStartup -ClientOnly -Property @{ ShowWindow = [uint16]0 }
    $made = Invoke-CimMethod Win32_Process -MethodName Create -Arguments @{
        CommandLine = "cmd.exe /c `"$cmd`""; ProcessStartupInformation = $hidden }
    if ($made.ReturnValue -ne 0) { throw "WMI could not start $Exe (result $($made.ReturnValue))" }
    if (-not $Wait) { return }
    Wait-Until 40 "$Exe $Arguments to end" { (Test-Path $code) -and (Get-Item $code).Length }
    [int](Get-Content $code -Raw).Trim()
}

function Get-LogPath([string]$App) { Join-Path $root "$($names[$App])\$App.log" }
function Get-Log([string]$App) {
    # The app holds its log open for writing, so it is read with sharing.
    $path = Get-LogPath $App
    if (-not (Test-Path $path)) { return '' }
    $stream = [IO.File]::Open($path, 'Open', 'Read', 'ReadWrite,Delete')
    try { (New-Object IO.StreamReader($stream, [Text.Encoding]::UTF8)).ReadToEnd() } finally { $stream.Dispose() }
}
function Wait-Log([string]$App, [string]$Text, [int]$Seconds = 20) {
    Wait-Until $Seconds "`"$Text`" in $($names[$App])'s log" { (Get-Log $App).Contains($Text) }
}

# ------------------------------------------------------------- the two apps
function Stop-App([string]$App) {
    if (@(Get-Copies $App).Count -eq 0) { return }
    $null = Start-Copy (Get-NewCopy $App) '--quit' -Wait
    Wait-Until 20 "$App to close" { @(Get-Copies $App).Count -eq 0 }
}
# Starts this exe with a log of its own, so what the log says is of this start.
function Start-App([string]$App, [string]$Exe, [string]$Arguments = '') {
    Stop-App $App
    Remove-Item (Get-LogPath $App) -ErrorAction SilentlyContinue
    Start-Copy $Exe $Arguments
    Wait-Log $App 'is running'
}
function Install-App([string]$App, [string]$Exe) {
    Stop-App $App
    Remove-Item (Get-LogPath $App) -ErrorAction SilentlyContinue
    $code = Start-Copy $Exe '--install' -Wait
    Assert ($code -eq 0) "$Exe --install ended with $code"
    Wait-Until 20 "the installed $App to run" { (Test-Runs $App (Get-Installed $App)) -and (Get-Log $App).Contains('is running') }
}
# The newest version of both is installed and ran once; Fleet is closed again.
function Reset-Apps {
    foreach ($app in 'fleet', 'wincraft') { Install-App $app (Get-NewCopy $app) }
    Stop-App 'fleet'
}
# Neither copy says that it is old, and WinCraft sees no old Fleet.
function Assert-NotOld([string]$When) {
    # WinCraft looks when Fleet says hello.
    Start-Sleep -Milliseconds 1500
    foreach ($app in 'wincraft', 'fleet') {
        foreach ($bad in 'This is an old', 'was here before', 'is gone from its folder') {
            Assert (-not (Get-Log $app).Contains($bad)) "${When}: $app says `"$bad`""
        }
    }
}
function Get-OldLine([string]$App) { "old copy: This is an old $($names[$App]): $($from[$App]). You used $($to[$App]) before." }
$seenOld = "old copy: Fleet $($from.fleet) runs from Downloads, and $($to.fleet) was here before"

# The exe goes away while the app runs, as an antivirus program does it.
function Remove-Installed([string]$App) {
    $exe = Get-Installed $App
    Move-Item $exe "$exe.gone" -Force
    Stop-App $App
    Remove-Item "$exe.gone"
}
# -Damaged: the checksum is of another file.
function Set-Release([string]$App, [switch]$Damaged) {
    $exe = Join-Path $New "$App.exe"
    $sum = Get-Hash $(if ($Damaged) { Join-Path $Old "$App.exe" } else { $exe })
    $server[$App] = @{ Tag = "v$($to[$App])"; Exe = [IO.File]::ReadAllBytes($exe); Sums = "$($sum.ToLowerInvariant())  $App.exe`r`n" }
}
function Get-Downloads([string]$App) { @($asked | Where-Object { $_ -match "/$App/releases/download/.*\.exe$" }).Count }
# The old copy is gone, the installed newest one runs, and it came with this
# many downloads.
function Wait-Newest([string]$App, [int]$Downloads) {
    Wait-Until 40 "the installed $App to run alone" { Test-Runs $App (Get-Installed $App) }
    Wait-Log $App "$($names[$App]) $($to[$App]) is running"
    Assert ((Get-Hash (Get-Installed $App)) -eq (Get-Hash (Join-Path $New "$App.exe"))) "the installed $App.exe is not the newest"
    Assert ((Get-Downloads $App) -eq $Downloads) "$App.exe was downloaded $(Get-Downloads $App) times"
    Assert-NotOldSelf $App
}
function Assert-NotOldSelf([string]$App) {
    Assert (-not (Get-Log $App).Contains('This is an old')) "the newest $App says that it is old"
}

Add-Type -Namespace OldCopyTest -Name Win -MemberDefinition @"
[StructLayout(LayoutKind.Sequential)] public struct Rect { public int L, T, R, B; }
delegate bool Each(IntPtr window, IntPtr data);
[DllImport("user32.dll")] static extern bool EnumWindows(Each each, IntPtr data);
[DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr window, out uint process);
[DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr window);
[DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr window, out Rect rect);
public static int Shown(uint process) {
    int count = 0;
    EnumWindows((window, data) => {
        uint id; Rect r; GetWindowThreadProcessId(window, out id);
        if (id == process && IsWindowVisible(window) && GetWindowRect(window, out r) && (r.R - r.L) > 60 && (r.B - r.T) > 30) count++;
        return true;
    }, IntPtr.Zero);
    return count;
}
"@

# ------------------------------------------------------ the made-up GitHub
# A small web server on 127.0.0.1 in a thread of this script: /<app>/...
$server = [hashtable]::Synchronized(@{})
$asked = [Collections.ArrayList]::Synchronized((New-Object Collections.ArrayList))
$listener = New-Object Net.Sockets.TcpListener([Net.IPAddress]::Loopback, 0)
$listener.Start()
$base = "http://127.0.0.1:$($listener.LocalEndpoint.Port)"
$serve = {
    param($listener, $server, $asked, $base)
    while ($true) {
        try { $client = $listener.AcceptTcpClient() } catch { return }
        try {
            $client.ReceiveTimeout = 5000
            $stream = $client.GetStream()
            $reader = New-Object IO.StreamReader($stream, [Text.Encoding]::ASCII)
            $verb, $path = ($reader.ReadLine() -split ' ')[0, 1]
            while ($reader.ReadLine()) { }
            [void]$asked.Add("$verb $path")
            $status = '200 OK'; $extra = ''; $body = [byte[]]@()
            $utf8 = [Text.Encoding]::UTF8
            $null, $app, $rest = $path -split '/', 3
            $release = $server[$app]
            $tag = $release.Tag
            $here = "$base/$app"
            $files = "$here/releases/download/$tag"
            if (-not $release) { $status = '404 Not Found' }
            elseif ($rest -eq 'api') {
                $one = [ordered]@{ tag_name = $tag; body = 'A made-up release.'; html_url = "$here/releases/tag/$tag"; draft = $false
                    assets = @("$app.exe", 'SHA256SUMS.txt' | ForEach-Object { @{ name = $_; browser_download_url = "$files/$_" } }) }
                $older = [ordered]@{ tag_name = 'v0.0.1'; prerelease = $true; assets = @() }
                $json = if ($app -eq 'fleet') { ConvertTo-Json -Depth 5 @($older, $one) } else { ConvertTo-Json -Depth 5 $one }
                $body = $utf8.GetBytes($json)
            }
            elseif ($rest -eq 'releases/latest') { $status = '302 Found'; $extra = "Location: $here/releases/tag/$tag`r`n" }
            elseif ($rest -eq 'releases.atom') { $body = $utf8.GetBytes("<feed><entry><link href=`"$here/releases/tag/$tag`"/></entry></feed>") }
            elseif ($rest -eq "releases/download/$tag/$app.exe") { $body = $release.Exe }
            elseif ($rest -eq "releases/download/$tag/SHA256SUMS.txt") { $body = $utf8.GetBytes($release.Sums) }
            else { $status = '404 Not Found' }
            $head = $utf8.GetBytes("HTTP/1.1 $status`r`n${extra}Content-Length: $($body.Length)`r`nConnection: close`r`n`r`n")
            $stream.Write($head, 0, $head.Length)
            if ($verb -ne 'HEAD') { $stream.Write($body, 0, $body.Length) }
            $stream.Flush()
        } catch { [void]$asked.Add("server error: $_") } finally { $client.Dispose() }
    }
}

function Invoke-Step([string]$Step, [scriptblock]$Work) {
    $timer = [Diagnostics.Stopwatch]::StartNew()
    $asked.Clear()
    try {
        $said = & $Work
        foreach ($copy in Get-Copies '') {
            Assert ([OldCopyTest.Win]::Shown($copy.ProcessId) -eq 0) "$($copy.ExecutablePath) shows a window"
        }
    } catch {
        Write-Host ("FAIL  {0,-18} {1,5:N0}s  {2}" -f $Step, $timer.Elapsed.TotalSeconds, $_)
        throw
    }
    Write-Host ("ok    {0,-18} {1,5:N0}s  {2}" -f $Step, $timer.Elapsed.TotalSeconds, ($said -join ' '))
}

# ------------------------------------------------------------------ the test
if (@(Get-Copies '').Count) { Write-Host "A test copy still runs from $root. Close it first."; $listener.Stop(); exit 1 }
if (Test-Path $root) { Remove-Item -Recurse -Force $root }
New-Item -ItemType Directory -Force "$root\Home\.claude", "$root\Roaming", "$root\Downloads", "$root\Newer" | Out-Null
foreach ($app in 'wincraft', 'fleet') {
    $data = Join-Path $root $names[$app]
    New-Item -ItemType Directory -Force "$data\plugins" | Out-Null
    Copy-Item (Join-Path $Old "$app.exe") (Get-Download $app)
    Copy-Item (Join-Path $New "$app.exe") (Get-NewCopy $app)
    # No logon task, no check by itself, and hotkeys that nobody presses.
    Set-Content "$data\plugins\fleet.json" ('{"hotkeys": {"open": "Win+Ctrl+Alt+Shift+F22", ' +
        '"token_mark": "Win+Ctrl+Alt+Shift+F21", "answer_on_card": "Win+Ctrl+Alt+Shift+F20"}}') -Encoding ascii
    Set-Content "$data\config.json" ('{"start_with_windows": false, "palette_hotkey": "Win+Ctrl+Alt+Shift+F23", ' +
        '"updates": {"check_daily": false, "download_ahead": false}}') -Encoding ascii
    Set-Release $app
}
# Fleet's very first start opens its window, over the user's work.
Set-Content "$root\Fleet\plugins\fleet.started.json" '{}' -Encoding ascii
foreach ($plugin in (Get-Content (Join-Path $repo 'plugins.json') -Raw | ConvertFrom-Json).plugins) {
    if ($plugin.id -ne 'fleet') {
        Set-Content "$root\WinCraft\plugins\$($plugin.id).json" '{"enabled": false}' -Encoding ascii
    }
}

$before = Get-RealPc
$shell = [PowerShell]::Create().AddScript($serve).AddArgument($listener).AddArgument($server).AddArgument($asked).AddArgument($base)
$null = $shell.BeginInvoke()
$failed = $false
$watch = Start-TaskbarWatch $root
Write-Host "old: WinCraft $($from.wincraft), Fleet $($from.fleet); newest: WinCraft $($to.wincraft), Fleet $($to.fleet)"
try {
    Invoke-Step 'not old' {
        foreach ($app in 'wincraft', 'fleet') { Install-App $app (Get-Download $app) }
        Assert-NotOld 'a first start'
        foreach ($app in 'wincraft', 'fleet') { Install-App $app (Get-NewCopy $app) }
        Assert-NotOld 'a newer version'
        foreach ($app in 'wincraft', 'fleet') { Start-App $app (Get-NewCopy $app) }
        Assert-NotOld 'the same version from another folder'
        foreach ($app in 'wincraft', 'fleet') {
            Stop-App $app
            Copy-Item (Get-Download $app) (Get-Installed $app) -Force
            Start-App $app (Get-Installed $app) "--update-failed $($to[$app])"
        }
        Assert-NotOld 'put back by a failed update'
        foreach ($app in 'wincraft', 'fleet') { Start-App $app (Get-Installed $app) }
        Assert-NotOld 'put back, and started again'
        'a first start, a newer version, the same one again, and one put back say nothing'
    }
    Invoke-Step 'Fleet, open' {
        Reset-Apps
        Start-App 'fleet' (Get-Download 'fleet')
        Wait-Log 'fleet' (Get-OldLine 'fleet')
        Wait-Log 'wincraft' $seenOld
        Start-App 'fleet' (Get-Download 'fleet') '--press-old-copy'
        Wait-Newest 'fleet' 0
        'it knew that it is old, WinCraft saw it, and the installed one runs, with no download'
    }
    Invoke-Step 'Fleet removed' {
        Remove-Installed 'fleet'
        Wait-Log 'wincraft' 'old copy: Fleet is gone from its folder' 30
        'WinCraft saw it'
    }
    Invoke-Step 'Fleet, damaged' {
        Set-Release 'fleet' -Damaged
        Start-App 'fleet' (Get-Download 'fleet') '--press-old-copy'
        Wait-Log 'fleet' 'old copy: the newest version was not downloaded'
        Start-Sleep -Seconds 1
        Assert (Test-Runs 'fleet' (Get-Download 'fleet')) 'the old copy does not run any more'
        Assert (-not (Test-Path (Get-Installed 'fleet'))) 'the damaged download was installed'
        Set-Release 'fleet'
        'refused, and the old copy still runs'
    }
    Invoke-Step 'Fleet, install' {
        Start-App 'fleet' (Get-Download 'fleet') '--press-old-copy'
        Wait-Newest 'fleet' 1
        Assert (-not (Test-Path "$root\Fleet\renew")) 'the download was kept'
        Assert (Test-Path "$root\Fleet\before-old-version\config.json") "the newer version's settings were not kept"
        'downloaded, installed, the old copy closed and the newest one runs'
    }
    Invoke-Step 'WinCraft asks' {
        Start-App 'wincraft' (Get-Installed 'wincraft') '--press-old-copy'
        Start-App 'fleet' (Get-Download 'fleet')
        Wait-Log 'wincraft' $seenOld
        Wait-Newest 'fleet' 0
        Remove-Installed 'fleet'
        Start-App 'fleet' (Get-Download 'fleet')
        Wait-Newest 'fleet' 1
        Assert (-not (Get-Log 'wincraft').Contains('is gone from its folder')) 'WinCraft told of the removal too'
        Remove-Installed 'fleet'
        Wait-Log 'wincraft' 'old copy: Fleet is gone from its folder' 30
        Wait-Newest 'fleet' 2
        'opened the installed Fleet, replaced the old one, and installed a removed one'
    }
    Invoke-Step 'WinCraft, open' {
        Start-App 'wincraft' (Get-Download 'wincraft')
        Wait-Log 'wincraft' (Get-OldLine 'wincraft')
        Start-App 'wincraft' (Get-Download 'wincraft') '--press-old-copy'
        Wait-Newest 'wincraft' 0
        'it knew that it is old, and the installed one runs, with no download'
    }
    Invoke-Step 'WinCraft, install' {
        Remove-Installed 'wincraft'
        Start-App 'wincraft' (Get-Download 'wincraft') '--press-old-copy'
        Wait-Newest 'wincraft' 1
        Assert (-not (Test-Path "$root\WinCraft\renew")) 'the download was kept'
        'downloaded, installed, the old copy closed and the newest one runs'
    }
} catch {
    $failed = $true
    foreach ($app in 'wincraft', 'fleet') {
        Write-Host "      the end of $($names[$app])'s log:"
        (Get-Log $app) -split "`r?`n" | Select-Object -Last 25 | ForEach-Object { Write-Host "      $_" }
    }
    Write-Host "      asked: $(($asked | Select-Object -Last 12) -join ', ')"
} finally {
    Get-Copies '' | ForEach-Object { Stop-Process -Id $_.ProcessId -Force -ErrorAction SilentlyContinue }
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
    Write-Host "ok    real PC                    unchanged: $($before.Keys -join ', ')"
}
Start-Sleep -Seconds 1
$left = @(Get-Copies '').Count
if ($left) {
    $failed = $true
    Write-Host "FAIL  $left test copies still run"
}

if ($Keep -or $failed) {
    Write-Host "the scratch folder is left: $root"
} else {
    Remove-Item -Recurse -Force $root -ErrorAction SilentlyContinue
}
if ($failed) { exit 1 }
exit 0
