<#
.SYNOPSIS
Runs "Update all" in test copies of WinCraft and Fleet against made-up release
pages on this PC, and checks what became of both.

.DESCRIPTION
The steps:
1. both new        Fleet runs in the tray. Fleet is updated first, then
                   WinCraft, and one notice says so: Fleet shows none of its
                   own. Both run afterwards.
2. none new        the notice says "up to date", both keep their processes.
3. only Fleet      Fleet is updated, WinCraft keeps its process.
4. Fleet damaged   Fleet's download does not match its checksum: Fleet stays as
                   it is, WinCraft is updated, and the notice says both.
5. Fleet was off   both are updated and Fleet is closed again.
6. went back       the new WinCraft never says that it is healthy: the old one
                   comes back and says that Fleet is updated and WinCraft not.
7. one notice      Fleet's hourly check finds a new version: Fleet shows no
                   notice, WinCraft shows one for both apps. A dry run names
                   both versions.
8. real PC         your own logon tasks, Run values, PATH, Start menu
                   shortcuts, installed exes, Claude Code settings and running
                   apps are as they were.

Steps 6 and 7 mostly wait (the first check comes two minutes after a start), so
they run beside the others, each with its own pair of test copies.

Every pair has a test instance name of its own (<APP>_INSTANCE) and its own
LOCALAPPDATA, APPDATA, USERPROFILE and Claude Code settings in
%LOCALAPPDATA%\Temp\update-all-test, so nothing of yours is read or changed. The
copies are started through WMI, because an update refuses to run inside another
app's package. Only processes whose exe is in that folder are ever stopped. No
internet, no key or click is sent. Tray icons and small panels show while it
runs, about four minutes.

Exit code: 0 when every step passed, 1 at the first failure.

.PARAMETER Old
The folder with wincraft.exe and fleet.exe of the versions to start from. The
WinCraft must know "Update all"; the Fleet may be older. Default: target\release.

.PARAMETER New
The folder with both exes in higher versions, WinCraft 0.36.0 and Fleet 0.17.1
or newer. To make them, raise both versions in Cargo.toml, build into another
folder and put the versions back:
$env:CARGO_TARGET_DIR = 'target\next'; cargo build --release

.EXAMPLE
powershell -NoProfile -ExecutionPolicy Bypass -File tools\update-all-test.ps1 -New target\next\release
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
if (-not $Old) { $Old = Join-Path $repo 'target\release' }
if (-not $New) { $New = Join-Path $repo 'target\next\release' }
$root = Join-Path $env:LOCALAPPDATA 'Temp\update-all-test'
. (Join-Path $PSScriptRoot 'taskbar-watch.ps1')
$names = @{ wincraft = 'WinCraft'; fleet = 'Fleet' }

function Get-Version([string]$Path) { (Get-Item $Path).VersionInfo.FileVersion }
$from = @{}; $to = @{}
foreach ($app in 'wincraft', 'fleet') {
    foreach ($folder in $Old, $New) {
        if (-not (Test-Path (Join-Path $folder "$app.exe"))) { Write-Host "No $folder\$app.exe. See the help of this script."; exit 1 }
    }
    $from[$app] = Get-Version (Join-Path $Old "$app.exe")
    $to[$app] = Get-Version (Join-Path $New "$app.exe")
    if ([version]$to[$app] -le [version]$from[$app]) { Write-Host "$app.exe in $New is not newer than the one in $Old"; exit 1 }
}

# The pairs: the name is the folder and the test instance, the number is the
# first F key of its hotkeys. No pair holds the hotkeys of another one, and
# nobody presses them.
$pairs = @{ updateall = 13; updateback = 17; updatenews = 21 }

function Get-Folder([string]$Pair) { Join-Path $root $Pair }
function Get-ExePath([string]$Pair, [string]$App) { Join-Path $root "$Pair\Programs\$($names[$App])\$App.exe" }
function Get-Copies([string]$Pair, [string]$App) {
    $under = if ($Pair) { "$root\$Pair\" } else { "$root\" }
    @(Get-CimInstance Win32_Process | Where-Object {
            $_.ExecutablePath -and $_.ExecutablePath.StartsWith($under, [StringComparison]::OrdinalIgnoreCase) -and
            $_.ExecutablePath -like "*\$App*.exe" })
}
# The app itself, not a command to it nor the old exe that waits for the new one.
function Get-Running([string]$Pair, [string]$App) {
    @(Get-Copies $Pair $App | Where-Object {
            $_.ExecutablePath -eq (Get-ExePath $Pair $App) -and $_.CommandLine -and $_.CommandLine -notmatch ' (cmd|--quit|--claude-hook)\b' })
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

# Runs a copy with its own environment, from WMI. Gives the files its output
# and its exit code go to.
function Start-Copy([string]$Pair, [string]$App, [string]$Arguments) {
    $own = Get-Folder $Pair
    $id = [guid]::NewGuid().ToString('N').Substring(0, 8)
    $run = [pscustomobject]@{ Out = "$own\run-$id.txt"; Code = "$own\run-$id.code" }
    $cmd = "$own\run-$id.cmd"
    $lines = @('@echo off',
        "set LOCALAPPDATA=$own", "set APPDATA=$own\Roaming", "set USERPROFILE=$own\Home",
        "set CLAUDE_CONFIG_DIR=$own\Home\.claude", "set CODEX_HOME=$own\Home\.codex")
    foreach ($one in 'wincraft', 'fleet') {
        $page = if ($one -eq 'fleet') { 'releases.atom' } else { 'releases/latest' }
        $prefix = $one.ToUpperInvariant()
        $lines += "set ${prefix}_INSTANCE=$Pair", "set ${prefix}_INSTALL_DIR=",
        "set ${prefix}_RELEASES_URL=$base/$Pair/$one/api", "set ${prefix}_RELEASES_PAGE_URL=$base/$Pair/$one/$page"
    }
    $lines += "`"$(Get-ExePath $Pair $App)`" $Arguments <nul >`"$($run.Out)`" 2>&1", ">`"$($run.Code)`" echo %errorlevel%"
    Set-Content -Path $cmd -Encoding ascii -Value $lines
    $hidden = New-CimInstance -ClassName Win32_ProcessStartup -ClientOnly -Property @{ ShowWindow = [uint16]0 }
    $made = Invoke-CimMethod Win32_Process -MethodName Create -Arguments @{
        CommandLine = "cmd.exe /c `"$cmd`""; ProcessStartupInformation = $hidden }
    if ($made.ReturnValue -ne 0) { throw "WMI could not start $App (result $($made.ReturnValue))" }
    $run
}

function Get-Output($Run, [int]$Seconds = 20) {
    Wait-Until $Seconds 'a command to end' { Test-Path $Run.Code }
    Start-Sleep -Milliseconds 100
    [string](Get-Content $Run.Out -Raw)
}

# ------------------------------------------------------------------ the logs
$logAt = @{}
function Get-LogPath([string]$Pair, [string]$App) { Join-Path $root "$Pair\$($names[$App])\$App.log" }
function Get-Log([string]$Pair, [string]$App) {
    # The app holds its log open for writing, so it is read with sharing.
    $path = Get-LogPath $Pair $App
    if (-not (Test-Path $path)) { return '' }
    $stream = [IO.File]::Open($path, 'Open', 'Read', 'ReadWrite,Delete')
    try {
        # An app that started again began a new log.
        if ($stream.Length -lt [long]$script:logAt["$Pair $App"]) { $script:logAt["$Pair $App"] = 0L }
        [void]$stream.Seek([long]$script:logAt["$Pair $App"], 'Begin')
        (New-Object IO.StreamReader($stream, [Text.Encoding]::UTF8)).ReadToEnd()
    } finally { $stream.Dispose() }
}
# From here on only new lines of this pair count.
function Reset-Log([string]$Pair) {
    foreach ($app in 'wincraft', 'fleet') {
        $path = Get-LogPath $Pair $app
        $script:logAt["$Pair $app"] = if (Test-Path $path) { (Get-Item $path).Length } else { 0L }
    }
}
function Wait-Log([string]$Pair, [string]$App, [string]$Text, [int]$Seconds = 20) {
    Wait-Until $Seconds "`"$Text`" in $($names[$App])'s log" { (Get-Log $Pair $App).Contains($Text) }
}
# The notices about updates a copy would have shown: a test copy writes them
# into its log only. The one at the very first start is about something else.
function Get-Notices([string]$Pair, [string]$App) {
    @((Get-Log $Pair $App) -split "`r?`n" | Where-Object { $_ -match 'update notice: (.*)$' } |
            ForEach-Object { $Matches[1] } | Where-Object { $_ -notmatch 'is now an app of its own' })
}

# Fleet after its part of a run: the notice at the end is WinCraft's alone.
function Assert-FleetQuiet([string]$Pair) {
    $said = @(Get-Notices $Pair 'fleet') -join ' | '
    Assert ($said -eq 'left to WinCraft, which runs Update all') "Fleet's own notice: $said"
}

# ------------------------------------------------------------- the two apps
function Start-App([string]$Pair, [string]$App) {
    Reset-Log $Pair
    $null = Start-Copy $Pair $App ''
    Wait-Log $Pair $App 'is running'
}
function Stop-App([string]$Pair, [string]$App) {
    if (@(Get-Copies $Pair $App).Count -eq 0) { return }
    $null = Get-Output (Start-Copy $Pair $App '--quit')
    Wait-Until 20 "$App to close" { @(Get-Copies $Pair $App).Count -eq 0 }
}
# Puts the version of this folder in place of the stopped app's.
function Set-Exe([string]$Pair, [string]$App, [string]$Folder) {
    $exe = Get-ExePath $Pair $App
    Stop-App $Pair $App
    Get-ChildItem (Split-Path $exe) | Remove-Item -Force
    Copy-Item (Join-Path $Folder "$App.exe") $exe
}

function New-Pair([string]$Pair, [string]$Folder) {
    $own = Get-Folder $Pair
    $key = { param($at) "Win+Ctrl+Alt+Shift+F$($pairs[$Pair] + $at)" }
    New-Item -ItemType Directory -Force "$own\Home\.claude", "$own\Roaming" | Out-Null
    foreach ($app in 'wincraft', 'fleet') {
        $data = Join-Path $own $names[$app]
        New-Item -ItemType Directory -Force "$data\plugins", (Split-Path (Get-ExePath $Pair $app)) | Out-Null
        Copy-Item (Join-Path $Folder "$app.exe") (Get-ExePath $Pair $app)
        Set-Content "$data\plugins\fleet.json" ("{`"hotkeys`": {`"open`": `"$(& $key 0)`", " +
            "`"token_mark`": `"$(& $key 1)`", `"answer_on_card`": `"$(& $key 2)`"}}") -Encoding ascii
        # A download ahead would be one more thing under way.
        Set-Content "$data\config.json" ("{`"start_with_windows`": false, `"palette_hotkey`": `"$(& $key 3)`", " +
            '"updates": {"check_daily": true, "download_ahead": false}}') -Encoding ascii
    }
    # Fleet's very first start opens its window, over the user's work.
    Set-Content "$own\Fleet\plugins\fleet.started.json" '{}' -Encoding ascii
    foreach ($plugin in (Get-Content (Join-Path $repo 'plugins.json') -Raw | ConvertFrom-Json).plugins) {
        if ($plugin.id -ne 'fleet') {
            Set-Content "$own\WinCraft\plugins\$($plugin.id).json" '{"enabled": false}' -Encoding ascii
        }
    }
}

# What GitHub has for one app of one pair. -SumsOf is the file the checksum is
# of, when it is not the file that is sent.
function Set-Release([string]$Pair, [string]$App, [string]$Tag, [string]$Exe, [string]$SumsOf) {
    if (-not $SumsOf) { $SumsOf = $Exe }
    $server["$Pair/$App"] = @{ Tag = $Tag; Exe = [IO.File]::ReadAllBytes($Exe)
        Sums = "$((Get-Hash $SumsOf).ToLowerInvariant())  $App.exe`r`n" }
}
function Set-NewReleases([string]$Pair) {
    foreach ($app in 'wincraft', 'fleet') { Set-Release $Pair $app "v$($to[$app])" (Join-Path $New "$app.exe") }
}

# The command an agent runs; the palette's "Update all" does the same.
function Start-UpdateAll([string]$Pair) {
    Reset-Log $Pair
    $reply = Get-Output (Start-Copy $Pair 'wincraft' 'cmd run wincraft.update-all') | ConvertFrom-Json
    Assert $reply.ok "Update all said: $($reply | ConvertTo-Json -Compress -Depth 5)"
}
# Waits for the notice at the end, and checks that it is the only one.
function Wait-Notice([string]$Pair, [string]$Text, [int]$Seconds = 150) {
    Wait-Until $Seconds "the notice `"$Text`"" { @(Get-Notices $Pair 'wincraft').Count -gt 0 }
    Start-Sleep -Seconds 1
    $said = @(Get-Notices $Pair 'wincraft') -join ' | '
    Assert ($said -eq $Text) "WinCraft said `"$said`" and not `"$Text`""
    Assert (@(Get-ChildItem "$(Get-Folder $Pair)\WinCraft" -Filter 'update-all*').Count -eq 0) 'the file of the run is still there'
}
function Assert-Installed([string]$Pair, [string]$App, [string]$Folder) {
    Assert ((Get-Hash (Get-ExePath $Pair $App)) -eq (Get-Hash (Join-Path $Folder "$App.exe"))) "$App.exe is not the one from $Folder"
}
function Get-Id([string]$Pair, [string]$App) {
    $running = @(Get-Running $Pair $App)
    Assert ($running.Count -eq 1) "$($running.Count) copies of $App run"
    $running[0].ProcessId
}

# ------------------------------------------------------ the made-up GitHub
# A small web server on 127.0.0.1 in a thread of this script: /<pair>/<app>/...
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
            $null, $pair, $app, $rest = $path -split '/', 4
            $release = $server["$pair/$app"]
            $tag = $release.Tag
            $here = "$base/$pair/$app"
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

$pairNow = 'updateall'
function Invoke-Step([string]$Pair, [string]$Step, [scriptblock]$Work) {
    $timer = [Diagnostics.Stopwatch]::StartNew()
    $script:pairNow = $Pair
    try { $said = & $Work } catch {
        Write-Host ("FAIL  {0,-15} {1,5:N0}s  {2}" -f $Step, $timer.Elapsed.TotalSeconds, $_)
        throw
    }
    Write-Host ("ok    {0,-15} {1,5:N0}s  {2}" -f $Step, $timer.Elapsed.TotalSeconds, ($said -join ' '))
}

# ------------------------------------------------------------------ the test
if (@(Get-Copies '' '').Count) { Write-Host "A test copy still runs from $root. Close it first."; $listener.Stop(); exit 1 }
if (Test-Path $root) { Remove-Item -Recurse -Force $root }
New-Pair 'updateall' $Old
New-Pair 'updateback' $Old
New-Pair 'updatenews' $New

# A program that starts and then says nothing, as a hanging build would.
$silent = Join-Path $root 'silent.bin'
$silentCode = Join-Path $root 'silent.cs'
Set-Content $silentCode 'static class Silent { static void Main() { System.Threading.Thread.Sleep(600000); } }' -Encoding ascii
& "$env:WINDIR\Microsoft.NET\Framework64\v4.0.30319\csc.exe" /nologo /target:winexe "/out:$silent" $silentCode | Out-Host
if (-not (Test-Path $silent)) { Write-Host 'csc.exe could not build the silent program'; $listener.Stop(); exit 1 }

$before = Get-RealPc
$shell = [PowerShell]::Create().AddScript($serve).AddArgument($listener).AddArgument($server).AddArgument($asked).AddArgument($base)
$null = $shell.BeginInvoke()
$failed = $false
$watch = Start-TaskbarWatch $root
Write-Host "WinCraft $($from.wincraft) to $($to.wincraft), Fleet $($from.fleet) to $($to.fleet)"
try {
    Invoke-Step 'updatenews' 'start' {
        # Fleet starts first, so its check comes first: two minutes from now.
        Set-Release 'updatenews' 'wincraft' 'v99.0.1' $silent
        Set-Release 'updatenews' 'fleet' 'v99.0.2' $silent
        Start-App 'updatenews' 'fleet'
        Set-NewReleases 'updateback'
        Set-Release 'updateback' 'wincraft' 'v99.0.3' $silent
        Start-App 'updateback' 'fleet'
        Start-App 'updateback' 'wincraft'
        Start-UpdateAll 'updateback'
        Set-NewReleases 'updateall'
        Start-App 'updateall' 'fleet'
        Start-App 'updateall' 'wincraft'
        Start-App 'updatenews' 'wincraft'
        'three pairs of test copies run'
    }
    Invoke-Step 'updateall' 'both new' {
        $ids = (Get-Id 'updateall' 'fleet'), (Get-Id 'updateall' 'wincraft')
        Start-UpdateAll 'updateall'
        Wait-Notice 'updateall' "Updated: WinCraft $($to.wincraft), Fleet $($to.fleet)"
        $log = Get-Log 'updateall' 'wincraft'
        $fleetAt = $log.IndexOf("asks Fleet $($from.fleet) to update itself")
        $ownAt = $log.IndexOf("downloading v$($to.wincraft)")
        Assert ($fleetAt -ge 0 -and $ownAt -gt $fleetAt) 'Fleet was not first'
        foreach ($app in 'wincraft', 'fleet') {
            Assert-Installed 'updateall' $app $New
            Assert ($ids -notcontains (Get-Id 'updateall' $app)) "$app did not restart"
        }
        Assert (-not (Test-Path (Join-Path (Split-Path (Get-ExePath 'updateall' 'fleet')) 'fleet.old.exe'))) 'the notice came before Fleet was sure to stay'
        Assert-FleetQuiet 'updateall'
        'Fleet first, then WinCraft; one notice; both run'
    }
    Invoke-Step 'updateall' 'none new' {
        $ids = "$(Get-Id 'updateall' 'fleet') $(Get-Id 'updateall' 'wincraft')"
        Start-UpdateAll 'updateall'
        Wait-Notice 'updateall' "WinCraft and Fleet are up to date ($($to.wincraft) and $($to.fleet))" 20
        Assert ("$(Get-Id 'updateall' 'fleet') $(Get-Id 'updateall' 'wincraft')" -eq $ids) 'an app restarted'
        'both keep their processes'
    }
    Invoke-Step 'updateall' 'only Fleet' {
        Set-Exe 'updateall' 'fleet' $Old
        Start-App 'updateall' 'fleet'
        $own = Get-Id 'updateall' 'wincraft'
        Start-UpdateAll 'updateall'
        Wait-Notice 'updateall' "Updated: Fleet $($to.fleet). WinCraft is up to date."
        Assert-Installed 'updateall' 'fleet' $New
        $null = Get-Id 'updateall' 'fleet'
        Assert ((Get-Id 'updateall' 'wincraft') -eq $own) 'WinCraft restarted'
        Assert-FleetQuiet 'updateall'
        'Fleet is new and runs, WinCraft keeps its process'
    }
    Invoke-Step 'updateall' 'Fleet damaged' {
        foreach ($app in 'wincraft', 'fleet') { Set-Exe 'updateall' $app $Old }
        Set-Release 'updateall' 'fleet' "v$($to.fleet)" $silent (Join-Path $New 'fleet.exe')
        foreach ($app in 'fleet', 'wincraft') { Start-App 'updateall' $app }
        $fleet = Get-Id 'updateall' 'fleet'
        Start-UpdateAll 'updateall'
        Wait-Notice 'updateall' "WinCraft is updated to $($to.wincraft). Fleet could not be updated: the download did not match its checksum, so it was deleted."
        Assert-Installed 'updateall' 'wincraft' $New
        Assert-Installed 'updateall' 'fleet' $Old
        Assert ((Get-Id 'updateall' 'fleet') -eq $fleet) 'Fleet restarted'
        Assert (@(Get-ChildItem (Split-Path (Get-ExePath 'updateall' 'fleet'))).Count -eq 1) 'the damaged download was kept'
        'WinCraft is new, Fleet stays as it was'
    }
    Invoke-Step 'updateall' 'Fleet was off' {
        foreach ($app in 'wincraft', 'fleet') { Set-Exe 'updateall' $app $Old }
        Set-NewReleases 'updateall'
        Start-App 'updateall' 'wincraft'
        Start-UpdateAll 'updateall'
        Wait-Notice 'updateall' "Updated: WinCraft $($to.wincraft), Fleet $($to.fleet)"
        foreach ($app in 'wincraft', 'fleet') { Assert-Installed 'updateall' $app $New }
        Wait-Until 20 'Fleet to close again' { @(Get-Copies 'updateall' 'fleet').Count -eq 0 }
        $null = Get-Id 'updateall' 'wincraft'
        'both are new, and Fleet is closed again'
    }
    Invoke-Step 'updateback' 'went back' {
        Wait-Notice 'updateback' "Fleet is updated to $($to.fleet). WinCraft could not be updated: 99.0.3 did not start properly, so $($from.wincraft) is back."
        Assert-Installed 'updateback' 'wincraft' $Old
        Assert-Installed 'updateback' 'fleet' $New
        foreach ($app in 'wincraft', 'fleet') { $null = Get-Id 'updateback' $app }
        'the old WinCraft is back and says that Fleet is updated'
    }
    Invoke-Step 'updatenews' 'one notice' {
        Wait-Log 'updatenews' 'fleet' 'update notice: left to WinCraft' 150
        Wait-Notice 'updatenews' 'WinCraft 99.0.1 and Fleet 99.0.2 are available. Click here to update both.' 20
        $reply = Get-Output (Start-Copy 'updatenews' 'wincraft' 'cmd run wincraft.update-all --dry-run') | ConvertFrom-Json
        $plan = @($reply.changes | Where-Object { $_.entity -eq 'app' } | ForEach-Object { "$($_.id) $($_.from) to $($_.to)" }) -join ', '
        Assert ($plan -eq "fleet $($to.fleet) to 99.0.2, wincraft $($to.wincraft) to 99.0.1") "the dry run said: $plan"
        # WinCraft's own first check comes a moment later and says nothing more.
        Wait-Log 'updatenews' 'wincraft' 'update check (Timer)' 60
        Start-Sleep -Seconds 2
        Assert (@(Get-Notices 'updatenews' 'wincraft').Count -eq 1) 'WinCraft said it twice'
        $fleet = @(Get-Notices 'updatenews' 'fleet') -join ' | '
        Assert ($fleet -eq 'left to WinCraft') "Fleet said: $fleet"
        "Fleet was quiet, WinCraft named both; a dry run said: $plan"
    }
} catch {
    $failed = $true
    foreach ($app in 'wincraft', 'fleet') {
        Write-Host "      the end of $($names[$app])'s log ($pairNow):"
        (Get-Log $pairNow $app) -split "`r?`n" | Select-Object -Last 25 | ForEach-Object { Write-Host "      $_" }
    }
    Write-Host "      asked: $(($asked | Select-Object -Last 12) -join ', ')"
} finally {
    Get-Copies '' '' | ForEach-Object { Stop-Process -Id $_.ProcessId -Force -ErrorAction SilentlyContinue }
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
    Write-Host "ok    real PC                 unchanged: $($before.Keys -join ', ')"
}
Start-Sleep -Seconds 1
$left = @(Get-Copies '' '').Count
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
