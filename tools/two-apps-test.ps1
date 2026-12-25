<#
.SYNOPSIS
Runs test copies of WinCraft and Fleet side by side and checks that they
share one hook and one chat list.

.DESCRIPTION
The steps, in order:
1. only WinCraft   its chat list is off, as after an update: it says so once,
                   holds the list's open key, and a question goes to Claude
                   Code at once.
2. list on         the switch "Show the chat list in WinCraft" brings the list
                   back at once: WinCraft holds a question and the hook gets
                   the answer. Then the switch goes off again.
3. Fleet second    WinCraft frees the open key, Fleet takes the hotkeys without
                   a "taken" notice, a question is held once, by Fleet.
4. copy            Fleet takes WinCraft's groups, favorites, settings and
                   theme over, and WinCraft's files stay as they are.
5. numbers         QuickJump is switched on: Fleet has its places, a favorite
                   changed in Fleet moves them, a restart of WinCraft or of
                   Fleet moves none, and they go with QuickJump.
6. Fleet killed    while it holds a question: the question goes to Claude Code,
                   and WinCraft has the open key again, but no list.
7. killed, list on the same with the switch on: WinCraft's list comes back and
                   holds the same question. Then the switch goes off again.
8. Fleet quits     while it holds a question: Claude Code asks it itself, and
                   WinCraft has the open key again.
9. program gone    the hook names WinCraft's exe and that file is gone: Fleet
                   says so, changes nothing by itself, and its button Repair
                   connects Fleet. Agents may not press "Move to Fleet".
10. only Fleet     it holds a question of its own hook.
11. WinCraft second it starts with its list off; Fleet still holds.
12. updated Fleet  a Fleet that an update started says so itself, but not while
                   WinCraft's "Update all" runs: then WinCraft says it. No
                   program is replaced.
13. real PC        your own logon tasks, Run values, PATH, Start menu
                   shortcuts, Claude Code settings and running apps are as
                   they were.

Both are test instances with the same name (<APP>_INSTANCE=pairtest), so they
find each other and never your own apps. They have their own LOCALAPPDATA,
APPDATA, USERPROFILE and Claude Code settings in
%LOCALAPPDATA%\Temp\two-apps-test. The hook events are made up; the answers
are written the way the card writes them. No key is sent, and one click, as a
message to the test copy's own notice. Only processes whose exe is in that folder are ever stopped. Two tray icons and a
few cards show while it runs, about a minute.

Exit code: 0 when every step passed, 1 at the first failure.

.EXAMPLE
powershell -NoProfile -ExecutionPolicy Bypass -File tools\two-apps-test.ps1
#>
[CmdletBinding()]
param(
    # The folder with both exes.
    [string]$From,
    # Leaves the scratch folder with its logs in place.
    [switch]$Keep
)

$ErrorActionPreference = 'Stop'
$repo = Split-Path -Parent $PSScriptRoot
if (-not $From) { $From = Join-Path $repo 'target\release' }
$root = Join-Path $env:LOCALAPPDATA 'Temp\two-apps-test'
. (Join-Path $PSScriptRoot 'taskbar-watch.ps1')
$claude = Join-Path $root 'Home\.claude'
$names = @{ wincraft = 'WinCraft'; fleet = 'Fleet' }
$openKeys = 'Win+Ctrl+Alt+Shift+F22'
# Nobody answers there.
$releases = 'http://127.0.0.1:9/'

function Get-ExePath([string]$App) { Join-Path $root "Programs\$($names[$App])\$App.exe" }
function Get-Holds([string]$App) { Join-Path $root "$($names[$App])\claude-hook\holds" }

function Get-Copies([string]$App) {
    @(Get-CimInstance Win32_Process | Where-Object {
            $_.ExecutablePath -and $_.ExecutablePath.StartsWith("$root\", [StringComparison]::OrdinalIgnoreCase) -and
            $_.ExecutablePath -like "*\$App*.exe" })
}

function Get-Hash([string]$path) {
    if (Test-Path $path) { (Get-FileHash $path -Algorithm SHA256).Hash } else { '' }
}

# What this script must not change, as text to compare (as update-test.ps1).
function Get-RealPc {
    $values = {
        param($key, $filter)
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
        Start-Sleep -Milliseconds 100
    }
}

function Assert([bool]$Condition, [string]$What) {
    if (-not $Condition) { throw $What }
}

# Runs one of the copies with its own environment, from WMI, so it is not
# inside the package of the app this terminal belongs to. Gives the files its
# output and its exit code go to.
function Start-Copy([string]$App, [string]$Arguments, [string]$Stdin) {
    $id = [guid]::NewGuid().ToString('N').Substring(0, 8)
    $run = [pscustomobject]@{ Out = Join-Path $root "run-$id.txt"; Code = Join-Path $root "run-$id.code" }
    $cmd = Join-Path $root "run-$id.cmd"
    $from = 'nul'
    if ($Stdin) {
        $from = Join-Path $root "run-$id.json"
        [IO.File]::WriteAllText($from, $Stdin)
    }
    Set-Content -Path $cmd -Encoding ascii -Value @('@echo off',
        'set WINCRAFT_INSTANCE=pairtest', 'set FLEET_INSTANCE=pairtest',
        "set LOCALAPPDATA=$root", "set APPDATA=$root\Roaming", "set USERPROFILE=$root\Home",
        "set CLAUDE_CONFIG_DIR=$claude", "set CODEX_HOME=$root\Home\.codex",
        'set WINCRAFT_INSTALL_DIR=', 'set FLEET_INSTALL_DIR=',
        "set WINCRAFT_RELEASES_URL=$releases", "set FLEET_RELEASES_URL=$releases",
        "set WINCRAFT_RELEASES_PAGE_URL=$releases", "set FLEET_RELEASES_PAGE_URL=$releases",
        "`"$(Get-ExePath $App)`" $Arguments <`"$from`" >`"$($run.Out)`" 2>&1",
        ">`"$($run.Code)`" echo %errorlevel%")
    $hidden = New-CimInstance -ClassName Win32_ProcessStartup -ClientOnly -Property @{ ShowWindow = [uint16]0 }
    $made = Invoke-CimMethod Win32_Process -MethodName Create -Arguments @{
        CommandLine = "cmd.exe /c `"$cmd`""; ProcessStartupInformation = $hidden }
    if ($made.ReturnValue -ne 0) { throw "WMI could not start $App (result $($made.ReturnValue))" }
    $run
}

# Waits until that run ended, and gives its output.
function Get-Output($Run, [int]$Seconds = 20) {
    Wait-Until $Seconds "a command to end" { Test-Path $Run.Code }
    Start-Sleep -Milliseconds 100
    [string](Get-Content $Run.Out -Raw)
}

# ------------------------------------------------------------------ the logs
$logAt = @{ wincraft = 0L; fleet = 0L }
function Get-Log([string]$App) {
    # The app holds its log open for writing, so it is read with sharing.
    $path = Join-Path $root "$($names[$App])\$App.log"
    if (-not (Test-Path $path)) { return '' }
    $stream = [IO.File]::Open($path, 'Open', 'Read', 'ReadWrite,Delete')
    try {
        # An app that started again began a new log.
        if ($stream.Length -lt $script:logAt[$App]) { $script:logAt[$App] = 0L }
        [void]$stream.Seek($script:logAt[$App], 'Begin')
        (New-Object IO.StreamReader($stream)).ReadToEnd()
    } finally { $stream.Dispose() }
}
# From here on only new lines count.
function Reset-Log {
    foreach ($app in 'wincraft', 'fleet') {
        $path = Join-Path $root "$($names[$app])\$app.log"
        $script:logAt[$app] = if (Test-Path $path) { (Get-Item $path).Length } else { 0L }
    }
}
function Wait-Log([string]$App, [string]$Text, [int]$Seconds = 20) {
    Wait-Until $Seconds "`"$Text`" in $($names[$App])'s log" { (Get-Log $App).Contains($Text) }
}

# ------------------------------------------------------------- the two apps
function Start-App([string]$App) {
    $null = Start-Copy $App '--hold-any-time'
    Wait-Log $App 'is running'
}
function Stop-App([string]$App) {
    $null = Get-Output (Start-Copy $App '--quit')
    Wait-Until 20 "$App to close" { @(Get-Copies $App).Count -eq 0 }
}
# The deck in WinCraft's plugin list, as an agent sees it.
function Get-Deck {
    $reply = Get-Output (Start-Copy 'wincraft' 'plugin list') | ConvertFrom-Json
    $reply.data.plugins | Where-Object { $_.id -eq 'fleet' }
}

# The user's switch "Show the chat list in WinCraft", as an agent sets it.
function Set-List([string]$Value) {
    $reply = Get-Output (Start-Copy 'wincraft' "setting set wincraft.chat_list_in_wincraft $Value") | ConvertFrom-Json
    Assert $reply.ok "the switch said: $($reply | ConvertTo-Json -Compress)"
}
$fleetRuns = 'fleet: the list is off here, the other app runs'
$fleetEnded = 'fleet: the list is off here, the other app does not run'

# ------------------------------------------------------ the button of a notice
Add-Type -Namespace PairTest -Name Win -MemberDefinition @'
[StructLayout(LayoutKind.Sequential)] public struct RECT { public int L, T, R, B; }
delegate bool Each(IntPtr hwnd, IntPtr l);
[DllImport("user32.dll")] static extern bool EnumWindows(Each each, IntPtr l);
[DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr hwnd, out uint pid);
[DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetClassNameW(IntPtr hwnd, System.Text.StringBuilder text, int most);
[DllImport("user32.dll")] static extern IntPtr SetThreadDpiAwarenessContext(IntPtr context);
[DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr hwnd, out RECT rect);
[DllImport("user32.dll")] static extern bool PostMessageW(IntPtr hwnd, uint msg, IntPtr w, IntPtr l);
// The window of this process whose class has this word in its name.
public static IntPtr Find(uint process, string word) {
    IntPtr found = IntPtr.Zero;
    EnumWindows((hwnd, l) => {
        uint pid; GetWindowThreadProcessId(hwnd, out pid);
        var name = new System.Text.StringBuilder(256);
        if (pid == process && GetClassNameW(hwnd, name, 256) > 0 && name.ToString().Contains(word)) { found = hwnd; return false; }
        return true;
    }, IntPtr.Zero);
    return found;
}
// A click on the button at the right end of a notice (src/core/notice.rs: 500
// wide with 16 of shadow on each side, the button 14 from the edge).
public static void PressButton(IntPtr notice) {
    SetThreadDpiAwarenessContext((IntPtr)(-4));
    RECT r; GetWindowRect(notice, out r);
    double scale = (r.R - r.L) / 532.0;
    int x = (int)(r.R - r.L - (16 + 14 + 20) * scale), y = (r.B - r.T) / 2;
    PostMessageW(notice, 0x0202, IntPtr.Zero, (IntPtr)((y << 16) | x));
}
'@

# ------------------------------------------------- the entry and the events
function Set-Owner([string]$App) {
    $exe = (Get-ExePath $App) -replace '\\', '/'
    $hooks = [ordered]@{}
    foreach ($name in 'PreToolUse', 'PermissionRequest', 'Notification', 'PostToolUse', 'UserPromptSubmit', 'Stop') {
        $hooks[$name] = @(@{ hooks = @(@{ type = 'command'; command = "`"$exe`" --claude-hook"; timeout = 3700 }) })
    }
    Set-Content (Join-Path $claude 'settings.json') (@{ hooks = $hooks } | ConvertTo-Json -Depth 8) -Encoding ascii
}

function Start-Question([string]$App, [string]$Id) {
    $colours = @('Red', 'Blue' | ForEach-Object { @{ label = $_; description = '' } })
    $ask = @{ hook_event_name = 'PreToolUse'; session_id = 'pair-session'; cwd = "$root\Project"; tool_name = 'AskUserQuestion'
        tool_use_id = $Id; tool_input = @{ questions = @(@{ question = "Which colour, $($Id)?"; header = 'Colour'; options = $colours; multiSelect = $false }) } }
    Start-Copy $App '--claude-hook' (ConvertTo-Json $ask -Depth 8 -Compress)
}

# Answers a held question as the card does, and checks what Claude Code gets:
# the text the app wrote for the hook, which can be the other app's.
function Complete-Question($Run, [string]$Owner, [string]$Id) {
    $text = '{"hookSpecificOutput":{"writtenBy":"the app with the card"}}'
    $reply = @{ reply = 'answers'; answers = @(, @("Which colour, $($Id)?", 'Blue')); print = $text }
    $folder = Get-Holds $Owner
    Assert (Test-Path "$folder\$Id.ask.json") "the question is not in $folder"
    [IO.File]::WriteAllText("$folder\$Id.reply.json", (ConvertTo-Json $reply -Depth 5 -Compress))
    $said = Get-Output $Run
    Assert ("$said".Trim() -eq $text) "the hook printed: $said"
    Wait-Until 5 'the request to be taken away' { -not (Test-Path "$folder\$Id.ask.json") }
}

function Assert-HeldBy([string]$App, [string]$Id) {
    Wait-Log $App "(${Id})"
    $other = if ($App -eq 'fleet') { 'wincraft' } else { 'fleet' }
    Assert (-not (Get-Log $other).Contains("claude hold: $Id")) "$other was asked to hold $Id too"
}

function Invoke-Step([string]$Step, [scriptblock]$Work) {
    $timer = [Diagnostics.Stopwatch]::StartNew()
    Reset-Log
    try { $said = & $Work } catch {
        Write-Host ("FAIL  {0,-15} {1,5:N1}s  {2}" -f $Step, $timer.Elapsed.TotalSeconds, $_)
        throw
    }
    Write-Host ("ok    {0,-15} {1,5:N1}s  {2}" -f $Step, $timer.Elapsed.TotalSeconds, ($said -join ' '))
}

# ------------------------------------------------------------------ the test
if (@(Get-Copies '').Count) { Write-Host "A test copy still runs from $root. Close it first."; exit 1 }
if (Test-Path $root) { Remove-Item -Recurse -Force $root }
New-Item -ItemType Directory -Force $claude, "$root\Roaming", "$root\Project" | Out-Null
foreach ($app in 'wincraft', 'fleet') {
    $exe = Get-ExePath $app
    $plugins = Join-Path $root "$($names[$app])\plugins"
    New-Item -ItemType Directory -Force (Split-Path $exe), $plugins | Out-Null
    # Fleet's very first start opens its window, over the user's work.
    if ($app -eq 'fleet') { Set-Content (Join-Path $plugins 'fleet.started.json') '{}' -Encoding ascii }
    Copy-Item (Join-Path $From "$app.exe") $exe
    # The same hotkeys in both, which nobody presses.
    Set-Content "$plugins\fleet.json" ("{`"hotkeys`": {`"open`": `"$openKeys`", " +
        '"token_mark": "Win+Ctrl+Alt+Shift+F21", "answer_on_card": "Win+Ctrl+Alt+Shift+F20"}}') -Encoding ascii
    Set-Content (Join-Path $root "$($names[$app])\config.json") '{"start_with_windows": false, "palette_hotkey": "Win+Ctrl+Alt+Shift+F23"}' -Encoding ascii
}
foreach ($plugin in (Get-Content (Join-Path $repo 'plugins.json') -Raw | ConvertFrom-Json).plugins) {
    if ($plugin.id -ne 'fleet') {
        Set-Content (Join-Path $root "WinCraft\plugins\$($plugin.id).json") '{"enabled": false}' -Encoding ascii
    }
}
# QuickJump comes on in one step only, with hotkeys nobody presses.
Set-Content (Join-Path $root 'WinCraft\plugins\quick_jump.json') ('{"enabled": false, "hotkeys": ' +
    '{"jump": "Win+Ctrl+Alt+Shift+F19", "pin": "Win+Ctrl+Alt+Shift+F18"}}') -Encoding ascii
Set-Owner 'wincraft'
# What WinCraft's deck has that Fleet can copy.
Set-Content (Join-Path $root 'WinCraft\plugins\fleet.list.json') ('{"version": 1, "favorites_ready": true, "groups": ' +
    '[{"id": "g1", "name": "My group", "keep": true, "chats": ["made-up-chat"]}], "notes": {"made-up-chat": "a note"}}') -Encoding ascii
$path = Join-Path $root 'WinCraft\plugins\fleet.json'
Set-Content $path ((Get-Content $path -Raw) -replace '^\{', '{"settings": {"favorites": "made-up-chat"}, ') -Encoding ascii
$path = Join-Path $root 'WinCraft\config.json'
Set-Content $path ((Get-Content $path -Raw) -replace '^\{', '{"theme": "paper", ') -Encoding ascii

$before = Get-RealPc
$failed = $false
$watch = Start-TaskbarWatch $root
Write-Host "both exes from $From"
try {
    Invoke-Step 'only WinCraft' {
        Start-App 'wincraft'
        Wait-Log 'wincraft' 'is now an app of its own'
        $log = Get-Log 'wincraft'
        Assert (-not $log.Contains('fleet enabled')) "WinCraft's list ran"
        Assert ($log.Contains("registered $openKeys")) "WinCraft did not get $openKeys"
        $deck = Get-Deck
        Assert ($deck.on -and $deck.list_off -and -not $deck.run_by) "WinCraft says about its list: $($deck | ConvertTo-Json -Compress)"
        $said = Get-Output (Start-Question 'wincraft' 'toolu_0')
        Assert (-not "$said".Trim()) "the hook printed: $said"
        Assert (-not (Get-Log 'wincraft').Contains('(toolu_0)')) 'WinCraft held a question with its list off'
        'the list is off and says so, and the question went to Claude Code'
    }
    Invoke-Step 'list on' {
        Set-List 'on'
        Wait-Log 'wincraft' 'fleet came back'
        Assert (-not (Get-Deck).list_off) 'the list still says that it is off'
        $asked = Start-Question 'wincraft' 'toolu_1'
        Assert-HeldBy 'wincraft' 'toolu_1'
        Complete-Question $asked 'wincraft' 'toolu_1'
        Set-List 'off'
        Wait-Log 'wincraft' $fleetEnded
        'held and answered, and the list is off again'
    }
    Invoke-Step 'Fleet second' {
        Start-App 'fleet'
        Wait-Log 'wincraft' $fleetRuns
        $deck = Get-Deck
        Assert ($deck.on -and $deck.run_by -eq 'Fleet') "WinCraft says about its deck: $($deck | ConvertTo-Json -Compress)"
        Assert ((Get-Log 'fleet').Contains("registered $openKeys")) "Fleet did not get $openKeys"
        Assert (-not (Get-Log 'fleet').Contains('could not register')) 'a hotkey was still taken when Fleet started'
        $asked = Start-Question 'wincraft' 'toolu_2'
        Assert-HeldBy 'fleet' 'toolu_2'
        Complete-Question $asked 'wincraft' 'toolu_2'
        "WinCraft freed its key, Fleet has the hotkeys and held the question of WinCraft's hook"
    }
    Invoke-Step 'copy' {
        $files = 'plugins\fleet.list.json', 'plugins\fleet.json', 'config.json'
        $hashes = { ($files | ForEach-Object { Get-Hash (Join-Path $root "WinCraft\$_") }) -join ' ' }
        $choice = Join-Path $root 'Fleet\plugins\fleet.copy.json'
        Assert ((Get-Content $choice -Raw) -match '"asked"') 'Fleet does not offer to copy'
        $theirs = & $hashes
        $reply = Get-Output (Start-Copy 'fleet' 'setting press fleet.copy_from_wincraft') | ConvertFrom-Json
        Assert $reply.ok "the button said: $($reply | ConvertTo-Json -Compress)"
        Wait-Log 'fleet' 'copied from WinCraft: 1 group, 1 favorite, 1 note,'
        Assert ((Get-Content $choice -Raw) -match '"copied"') 'Fleet still offers to copy'
        $list = Get-Content (Join-Path $root 'Fleet\plugins\fleet.list.json') -Raw | ConvertFrom-Json
        Assert ($list.groups[0].name -eq 'My group') 'the group is not there'
        $theme = Get-Output (Start-Copy 'fleet' 'setting get fleet.theme') | ConvertFrom-Json
        Assert ($theme.data.value -match 'paper') "the theme is $($theme.data.value)"
        $favorites = Get-Output (Start-Copy 'fleet' 'setting get fleet.favorites') | ConvertFrom-Json
        Assert ($favorites.data.value -eq 'made-up-chat') "the favorites are $($favorites.data.value)"
        Assert ((& $hashes) -eq $theirs) "WinCraft's files changed"
        "group, favorite, note and theme are there, WinCraft's files did not change"
    }
    Invoke-Step 'numbers' {
        # "1 made-up-chat, 2 other-chat", as Fleet's command line tells it.
        $places = {
            $reply = Get-Output (Start-Copy 'fleet' 'pins list') | ConvertFrom-Json
            ($reply.data.pins | ForEach-Object { "$($_.place) $($_.chat)" }) -join ', '
        }
        $null = Get-Output (Start-Copy 'wincraft' 'plugin on quick_jump')
        Wait-Log 'fleet' "WinCraft's Quick access places are here"
        Wait-Until 20 'the favorite to take the free number 1' { (& $places) -eq '1 made-up-chat' }
        $null = Get-Output (Start-Copy 'fleet' 'setting set fleet.favorites "other-chat|made-up-chat"')
        $wanted = '1 other-chat, 2 made-up-chat'
        Wait-Until 20 'the numbers to follow the favorites' { (& $places) -eq $wanted }
        # WinCraft's own list, off here, still has the old favorites.
        Stop-App 'wincraft'
        Wait-Log 'fleet' 'the Quick access places are gone with their app'
        Reset-Log
        Start-App 'wincraft'
        Wait-Log 'fleet' "WinCraft's Quick access places are here"
        Stop-App 'fleet'
        Wait-Log 'wincraft' $fleetEnded
        Reset-Log
        Start-App 'fleet'
        Wait-Log 'fleet' "WinCraft's Quick access places are here"
        Start-Sleep -Seconds 3
        $now = & $places
        Assert ($now -eq $wanted) "after the restarts the places are: $now"
        $null = Get-Output (Start-Copy 'wincraft' 'plugin off quick_jump')
        $reply = Get-Output (Start-Copy 'fleet' 'pins list') | ConvertFrom-Json
        Assert (-not $reply.ok) 'the places are there with QuickJump off'
        'the numbers follow a favorite changed in Fleet, and no restart moves them'
    }
    Invoke-Step 'Fleet killed' {
        $asked = Start-Question 'wincraft' 'toolu_3'
        Assert-HeldBy 'fleet' 'toolu_3'
        Get-Copies 'fleet' | ForEach-Object { Stop-Process -Id $_.ProcessId -Force }
        $said = Get-Output $asked
        Assert (-not "$said".Trim()) "the hook printed: $said"
        Wait-Log 'wincraft' $fleetEnded
        Assert ((Get-Log 'wincraft').Contains("registered $openKeys")) "WinCraft did not get $openKeys back"
        Assert (-not (Get-Log 'wincraft').Contains('fleet came back')) 'the list came back though it is off'
        Assert (-not (Get-Deck).run_by) 'the deck still says that Fleet runs it'
        'the question went to Claude Code, and WinCraft has the open key again'
    }
    Invoke-Step 'killed, list on' {
        Set-List 'on'
        Start-App 'fleet'
        Wait-Log 'wincraft' 'fleet stepped back'
        $asked = Start-Question 'wincraft' 'toolu_7'
        Assert-HeldBy 'fleet' 'toolu_7'
        Reset-Log
        Get-Copies 'fleet' | ForEach-Object { Stop-Process -Id $_.ProcessId -Force }
        $timer = [Diagnostics.Stopwatch]::StartNew()
        Wait-Log 'wincraft' 'fleet came back'
        Wait-Log 'wincraft' '(toolu_7)'
        $took = $timer.Elapsed.TotalSeconds
        Assert ((Get-Log 'wincraft').Contains("registered $openKeys")) "WinCraft did not get $openKeys back"
        Complete-Question $asked 'wincraft' 'toolu_7'
        Assert (-not (Get-Deck).run_by) 'the deck still says that Fleet runs it'
        Set-List 'off'
        Wait-Log 'wincraft' $fleetEnded
        'WinCraft held the same question {0:N1} seconds later, and it was answered' -f $took
    }
    Invoke-Step 'Fleet quits' {
        Start-App 'fleet'
        Wait-Log 'wincraft' $fleetRuns
        $asked = Start-Question 'wincraft' 'toolu_4'
        Assert-HeldBy 'fleet' 'toolu_4'
        Stop-App 'fleet'
        $said = Get-Output $asked
        Assert (-not "$said".Trim()) "the hook printed: $said"
        Wait-Log 'wincraft' $fleetEnded
        'the question went to Claude Code, WinCraft has the open key again'
    }
    Invoke-Step 'program gone' {
        Stop-App 'wincraft'
        $exe = Get-ExePath 'wincraft'
        $file = Join-Path $claude 'settings.json'
        $asBefore = Get-Content $file -Raw
        Move-Item $exe "$exe.gone"
        Start-App 'fleet'
        Wait-Log 'fleet' 'the program of the Claude Code hook is gone' 45
        $process = @(Get-Copies 'fleet')[0].ProcessId
        Wait-Until 5 'the notice' { [PairTest.Win]::Find($process, 'LinkNotice') -ne [IntPtr]::Zero }
        Assert ((Get-Content $file -Raw) -eq $asBefore) 'Fleet changed the settings by itself'
        [PairTest.Win]::PressButton([PairTest.Win]::Find($process, 'LinkNotice'))
        Wait-Until 10 'Repair to connect Fleet' { (Get-Content $file -Raw) -match 'fleet\.exe' }
        $now = Get-Content $file -Raw
        Assert ($now -notmatch 'wincraft\.exe') 'the old program is still in the settings'
        Assert ((Get-Content "$file.fleet-backup" -Raw) -eq $asBefore) 'the backup is not the file of before'
        Assert ([PairTest.Win]::Find($process, 'LinkNotice') -eq [IntPtr]::Zero) 'the notice stayed'
        $asked = Start-Question 'fleet' 'toolu_repaired'
        Assert-HeldBy 'fleet' 'toolu_repaired'
        Complete-Question $asked 'fleet' 'toolu_repaired'
        Move-Item "$exe.gone" $exe
        Set-Owner 'wincraft'
        $asBefore = Get-Content $file -Raw
        $reply = Get-Output (Start-Copy 'fleet' 'setting press fleet./claude_code_connection') | ConvertFrom-Json
        Assert ($reply.ok -eq $false) 'an agent may press "Move to Fleet"'
        Assert ("$($reply | ConvertTo-Json -Depth 6 -Compress)" -match 'ask the user to press it') "the button is not there: $($reply | ConvertTo-Json -Depth 6 -Compress)"
        Assert ((Get-Content $file -Raw) -eq $asBefore) 'an agent changed the settings'
        Stop-App 'fleet'
        'Fleet said so, Repair connected it and it held a question; an agent cannot move the connection'
    }
    Invoke-Step 'only Fleet' {
        Set-Owner 'fleet'
        Start-App 'fleet'
        $asked = Start-Question 'fleet' 'toolu_5'
        Assert-HeldBy 'fleet' 'toolu_5'
        Complete-Question $asked 'fleet' 'toolu_5'
        'held and answered'
    }
    Invoke-Step 'WinCraft second' {
        Start-App 'wincraft'
        Assert ((Get-Log 'wincraft').Contains($fleetRuns)) 'WinCraft did not see Fleet'
        Assert (-not (Get-Log 'wincraft').Contains('is now an app of its own')) 'the notice came a second time'
        Assert (-not (Get-Log 'wincraft').Contains('fleet enabled')) "WinCraft's deck ran for a moment"
        Assert ((Get-Deck).run_by -eq 'Fleet') 'WinCraft does not say that Fleet runs the deck'
        $asked = Start-Question 'fleet' 'toolu_6'
        Assert-HeldBy 'fleet' 'toolu_6'
        Complete-Question $asked 'fleet' 'toolu_6'
        $saved = Get-Content (Join-Path $root 'WinCraft\plugins\fleet.json') -Raw | ConvertFrom-Json
        Assert ($saved.enabled -ne $false) "the switch of WinCraft's deck changed"
        Stop-App 'fleet'
        Wait-Log 'wincraft' $fleetEnded
        Assert ((Get-Log 'wincraft').Contains("registered $openKeys")) "WinCraft did not get $openKeys"
        Stop-App 'wincraft'
        "its list never started, Fleet held the question, and WinCraft got the open key when Fleet quit"
    }
    Invoke-Step 'updated Fleet' {
        # A page that takes the call and never answers keeps "Update all" busy.
        $silent = New-Object Net.Sockets.TcpListener ([Net.IPAddress]::Loopback, 0)
        $silent.Start()
        try {
            $script:releases = "http://127.0.0.1:$($silent.LocalEndpoint.Port)/"
            Start-App 'wincraft'
            Reset-Log
            $null = Start-Copy 'fleet' '--hold-any-time --updated-from 0.0.1'
            Wait-Log 'fleet' 'update notice: Updated to'
            Stop-App 'fleet'
            $reply = Get-Output (Start-Copy 'wincraft' 'cmd run wincraft.update-all') | ConvertFrom-Json
            Assert $reply.ok "Update all said: $($reply | ConvertTo-Json -Compress -Depth 5)"
            Wait-Log 'wincraft' 'update all: WinCraft'
            Reset-Log
            $null = Start-Copy 'fleet' '--hold-any-time --updated-from 0.0.1'
            Wait-Log 'fleet' 'update notice: left to WinCraft, which runs Update all'
            Wait-Log 'fleet' 'is running'
            Assert (-not (Get-Log 'fleet').Contains('Updated to')) 'Fleet said it too'
            Stop-App 'fleet'
            Stop-App 'wincraft'
        } finally { $silent.Stop() }
        'it said so itself, and left it to WinCraft while Update all ran'
    }
} catch {
    $failed = $true
    foreach ($app in 'wincraft', 'fleet') {
        Write-Host "      the end of $($names[$app])'s log:"
        (Get-Log $app) -split "`r?`n" | Select-Object -Last 15 | ForEach-Object { Write-Host "      $_" }
    }
} finally {
    Get-Copies '' | ForEach-Object { Stop-Process -Id $_.ProcessId -Force -ErrorAction SilentlyContinue }
    $came = @(Stop-TaskbarWatch $watch)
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

if ($Keep -or $failed) {
    Write-Host "the scratch folder is left: $root"
} else {
    Start-Sleep -Seconds 1
    Remove-Item -Recurse -Force $root -ErrorAction SilentlyContinue
}
if ($failed) { exit 1 }
exit 0
