<#
.SYNOPSIS
Says which app needs a release because the program behind the hook changed.

.DESCRIPTION
One entry in Claude Code's settings (and one in Codex's) serves both apps, and
it runs the exe of the app that was connected first. So a change in what the
hook does reaches a user only when that app is updated, and for some users
that is WinCraft, for others Fleet. On 2026-12-24 a fix went out with Fleet
alone and did nothing on a PC whose hook was WinCraft's.

This compares the hook's files with the newest tag of each app (v* and
fleet-v*) and prints one line per app. It changes nothing.

Exit code: 0, also when a release is due; 1 when git gives no answer.

.EXAMPLE
powershell -NoProfile -ExecutionPolicy Bypass -File tools\hook-check.ps1
#>
[CmdletBinding()]
param()

$ErrorActionPreference = 'Stop'
Set-Location (Split-Path -Parent $PSScriptRoot)

# What runs in the hook's process, and the files between it and the app.
$engine = 'crates/deck-engine/src'
$files = @(
    "$engine/hook.rs", "$engine/hook", "$engine/hold.rs", "$engine/agent/hook.rs",
    "$engine/claude/hook.rs", "$engine/claude/hook", "$engine/codex/hook.rs",
    'src/core/claude_hook.rs', 'src/core/codex_hook.rs', 'src/core/claude_hold.rs')
foreach ($file in $files) {
    if (-not (Test-Path $file)) { Write-Host "FAIL  hook-check: $file is gone; correct the list in this script"; exit 1 }
}

$due = @()
foreach ($app in @(@{ Name = 'WinCraft'; Tags = 'v[0-9]*' }, @{ Name = 'Fleet'; Tags = 'fleet-v[0-9]*' })) {
    $tag = git describe --tags --abbrev=0 --match $app.Tags HEAD
    if ($LASTEXITCODE -ne 0 -or -not $tag) { Write-Host "FAIL  hook-check: no tag of $($app.Name) here (git fetch --tags)"; exit 1 }
    $changed = @(git -c core.safecrlf=false diff --name-only $tag -- $files | Where-Object { $_ -notmatch 'tests\.rs$' })
    if ($LASTEXITCODE -ne 0) { Write-Host "FAIL  hook-check: git diff $tag"; exit 1 }
    if ($changed.Count) {
        $due += $app.Name
        Write-Host "note  hook        $($app.Name): the hook changed since ${tag}: $($changed -join ', ')"
    } else {
        Write-Host "ok    hook        $($app.Name): the hook is the one of $tag"
    }
}
if ($due.Count) {
    Write-Host "note  hook        Release $($due -join ' and '): a PC can run the hook of either app."
}
exit 0
