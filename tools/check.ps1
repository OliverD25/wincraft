<#
.SYNOPSIS
Every check a change must pass before it is pushed, in the order CI would
run them, stopping at the first one that fails.

.DESCRIPTION
1. cargo fmt --all --check
   and tools\agent-gaps.txt against origin/main: it may only get shorter
2. cargo test --workspace (WINCRAFT_INSTANCE and FLEET_INSTANCE removed,
   scratch LOCALAPPDATA)
3. cargo clippy --workspace --all-targets -- -D warnings
4. cargo build --release --locked, with -D warnings, into target\verify, then
   a look at both exes, wincraft.exe and fleet.exe: each must say its own
   name and its own version from Cargo.toml, and nothing on the list
   tools\fleet-parts.txt may be in fleet.exe (tools\fleet-parts.ps1)
5. cargo llvm-cov, failing under the line coverage in tools\coverage-floor.txt
   (skipped with a note when cargo-llvm-cov is not installed)
6. tools\fleet-limits.ps1: Fleet with 200 chats within its limits for time
   and memory. About 3 minutes, up to 9 on a busy PC; a tray icon shows for a
   moment. -SkipLimits leaves it out, for a PC slower than the one the limits
   were measured on; the release script measures in any case
7. tools\smoke.ps1, only with -Smoke (it shows tray icons for a moment)

Three levels:
-Fast   steps 1 and 2 only, and step 2 runs just the tests of the modules
        changed since the last commit (all tests when the change is wide or
        touches main.rs, build.rs or Cargo.toml). A few seconds; use it
        while working.
-Quick  steps 1 to 3, every test. The pre-push hook runs this.
(none)  every step. Run it once, before a release.

One line is printed per step, with its time.
The exit code is 0 when every step passed and 1 at the first failure.

.EXAMPLE
powershell -NoProfile -ExecutionPolicy Bypass -File tools\check.ps1 -Quick
#>
[CmdletBinding()]
param(
    [switch]$Fast,
    [switch]$Quick,
    [switch]$Smoke,
    [switch]$SkipLimits
)

$ErrorActionPreference = 'Continue'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

# One folder per run: two checks at once (another clone, a worktree) would
# otherwise write the same log files and fail with "file in use".
$scratch = Join-Path ([IO.Path]::GetTempPath()) "wincraft-check\$PID"
New-Item -ItemType Directory -Force -Path $scratch | Out-Null
$covTarget = if ($env:WINCRAFT_COV_TARGET) { $env:WINCRAFT_COV_TARGET } else { 'target/cov' }

# Cargo never removes old incremental files, the ones that make the next build
# faster: one worktree had 386 GB of them on 2026-12-28. What no build wrote
# to for a day goes; Cargo makes it again when it needs it.
Get-ChildItem 'target/debug/incremental', "$covTarget/debug/incremental", 'target/release/incremental' -Directory -ErrorAction SilentlyContinue |
    Where-Object { $_.LastWriteTime -lt (Get-Date).AddDays(-1) } |
    Remove-Item -Recurse -Force -Confirm:$false -ErrorAction SilentlyContinue

$total = [Diagnostics.Stopwatch]::StartNew()
$failed = $false

# Runs one step as a command line. $Env holds the environment changes for it;
# $null removes a variable. The previous values come back afterwards. The
# output goes to a file through cmd, not through PowerShell's pipeline: a
# process a test leaves running would hold the pipeline open until it ends.
function Invoke-Step {
    param([string]$Name, [string]$Command, [hashtable]$Env = @{})
    if ($script:failed) { return }
    $saved = @{}
    foreach ($key in $Env.Keys) {
        $saved[$key] = [Environment]::GetEnvironmentVariable($key)
        [Environment]::SetEnvironmentVariable($key, $Env[$key])
    }
    $log = Join-Path $scratch ("step-" + ($Name -replace '[^A-Za-z0-9]', '_') + '.log')
    $timer = [Diagnostics.Stopwatch]::StartNew()
    $code = 1
    try {
        cmd /c "$Command > `"$log`" 2>&1"
        $code = $LASTEXITCODE
        if ($null -eq $code) { $code = 0 }
    } catch {
        $_ | Out-String | Add-Content -Path $log
    } finally {
        foreach ($key in $saved.Keys) {
            [Environment]::SetEnvironmentVariable($key, $saved[$key])
        }
    }
    $seconds = [math]::Round($timer.Elapsed.TotalSeconds, 1)
    if ($code -eq 0) {
        Write-Host ("ok    {0,-12} {1,6}s" -f $Name, $seconds)
    } else {
        Write-Host ("FAIL  {0,-12} {1,6}s  (exit {2})" -f $Name, $seconds, $code)
        Get-Content -Path $log -Tail 16 | ForEach-Object { Write-Host "      $_" }
        $script:failed = $true
    }
}

function Skip-Step {
    param([string]$Name, [string]$Why)
    Write-Host ("skip  {0,-12}         {1}" -f $Name, $Why)
}

# The test filters for -Fast: one module path per changed source file, so
# src/ui/arrange/by_monitor.rs gives ui::arrange::by_monitor:: and a tests.rs
# or mod.rs gives its folder's module; a file of a crate under crates/ counts
# the same way, from that crate's src/. An empty list means "run every test".
function Get-ChangedModules {
    $files = @(git diff --name-only HEAD 2>$null) + @(git ls-files --others --exclude-standard 2>$null)
    $files = @($files | Where-Object { $_ } | Sort-Object -Unique)
    $modules = @()
    foreach ($file in $files) {
        if ($file -in @('Cargo.toml', 'Cargo.lock', 'build.rs', 'src/main.rs', 'src/lib.rs')) { return @() }
        if ($file -match '^crates/[^/]+/(Cargo\.toml|src/lib\.rs)$') { return @() }
        if ($file -notmatch '^(?:crates/[^/]+/)?src/(.+)\.rs$') { continue }
        $parts = $Matches[1] -split '/'
        if ($parts[-1] -in @('mod', 'tests')) { $parts = $parts[0..($parts.Count - 2)] }
        if ($parts.Count -eq 0) { return @() }
        $modules += (($parts -join '::') + '::')
    }
    $modules = @($modules | Sort-Object -Unique)
    if ($modules.Count -gt 8) { return @() }
    return $modules
}

# Both apps come out of one build. An exe with the other's name or version
# would be offered as an update for the wrong app.
function Test-Exes([string]$Folder) {
    if ($script:failed) { return }
    $cargo = Get-Content -Raw (Join-Path $root 'Cargo.toml')
    $said = @()
    foreach ($app in @(@('WinCraft', 'wincraft.exe', 'package'), @('Fleet', 'fleet.exe', 'package.metadata.fleet'))) {
        $name, $file, $table = $app
        $want = if ($cargo -match ('(?m)^\[' + [regex]::Escape($table) + '\]\s*?\r?\n(?:(?!\[).*\r?\n)*?version = "([^"]+)"')) { $Matches[1] }
        $facts = (Get-Item (Join-Path $root "$Folder\$file") -ErrorAction SilentlyContinue).VersionInfo
        if (-not $facts -or $facts.ProductName -ne $name -or $facts.ProductVersion -ne $want) {
            Write-Host ("FAIL  {0,-12}         {1} says '{2} {3}', expected '{4} {5}'" -f 'exes', $file, $facts.ProductName, $facts.ProductVersion, $name, $want)
            $script:failed = $true
        } else {
            $said += "$file $want"
        }
    }
    if (-not $script:failed) { Write-Host ("ok    {0,-12}         {1}" -f 'exes', ($said -join ', ')) }
}

$floorFile = Join-Path $PSScriptRoot 'coverage-floor.txt'
$floor = (Get-Content -Path $floorFile -Raw).Trim()

Invoke-Step 'fmt' 'cargo fmt --all --check'

# The list of actions without an agent command only gets shorter: a name that
# main does not have is a new gap. Without main's copy there is nothing to compare.
if (-not $failed) {
    $mainGaps = @(git show origin/main:tools/agent-gaps.txt 2>$null)
    if ($LASTEXITCODE -ne 0) {
        Skip-Step 'agent-gaps' 'origin/main has no tools/agent-gaps.txt'
    } else {
        $newGaps = @(Get-Content (Join-Path $PSScriptRoot 'agent-gaps.txt') | Where-Object { $_ -and $_ -notin $mainGaps })
        if ($newGaps) {
            Write-Host ("FAIL  {0,-12} new actions without an agent command: {1}" -f 'agent-gaps', ($newGaps -join ', '))
            Write-Host '      build their commands; see docs\agent-first.md'
            $failed = $true
        } else {
            Write-Host ("ok    {0,-12}" -f 'agent-gaps')
        }
    }
}

# A shell that still has one of the two instance names set would make some tests see a
# test instance; the scratch LOCALAPPDATA keeps the tests off the real profile.
$testEnv = @{ WINCRAFT_INSTANCE = $null; FLEET_INSTANCE = $null; LOCALAPPDATA = $scratch }
if ($Fast) {
    $modules = @(Get-ChangedModules)
    $sources = @(git diff --name-only HEAD 2>$null) + @(git ls-files --others --exclude-standard 2>$null) |
        Where-Object { $_ -match '^(src/|crates/|build\.rs|Cargo\.)' }
    if (-not $sources) {
        Skip-Step 'test' 'no source file changed'
    } elseif ($modules.Count -eq 0) {
        Invoke-Step 'test' 'cargo test --workspace' $testEnv
    } else {
        Write-Host ("      tests in: {0}" -f ($modules -join ' '))
        Invoke-Step 'test' ("cargo test --workspace -- " + ($modules -join ' ')) $testEnv
    }
    Skip-Step 'clippy' '-Fast'
    Skip-Step 'release' '-Fast'
    Skip-Step 'coverage' '-Fast'
    Skip-Step 'limits' '-Fast'
    Write-Host ("total {0:N1}s" -f $total.Elapsed.TotalSeconds)
    if ($failed) { exit 1 }
    exit 0
}

Invoke-Step 'test' 'cargo test --workspace' $testEnv

Invoke-Step 'clippy' 'cargo clippy --workspace --all-targets -- -D warnings'

if ($Quick) {
    Skip-Step 'release' '-Quick'
    Skip-Step 'coverage' '-Quick'
    Skip-Step 'limits' '-Quick'
} else {
    Invoke-Step 'release' 'cargo build --release --locked' @{
        RUSTFLAGS = '-D warnings'
        CARGO_TARGET_DIR = 'target\verify'
    }
    Test-Exes 'target\verify\release'
    Invoke-Step 'fleet-parts' "powershell -NoProfile -ExecutionPolicy Bypass -File `"$(Join-Path $PSScriptRoot 'fleet-parts.ps1')`" -Exe target\verify\release\fleet.exe -Wincraft target\verify\release\wincraft.exe"
    cargo llvm-cov --version *> $null
    if ($LASTEXITCODE -eq 0) {
        Invoke-Step 'coverage' "cargo llvm-cov --workspace --summary-only --fail-under-lines $floor" @{
            CARGO_TARGET_DIR = $covTarget
            WINCRAFT_INSTANCE = $null
            FLEET_INSTANCE = $null
            LOCALAPPDATA = $scratch
        }
    } else {
        Skip-Step 'coverage' 'cargo-llvm-cov is not installed'
    }
    if ($SkipLimits) {
        Skip-Step 'limits' '-SkipLimits'
    } else {
        Invoke-Step 'limits' "powershell -NoProfile -ExecutionPolicy Bypass -File `"$(Join-Path $PSScriptRoot 'fleet-limits.ps1')`" -Exe target\verify\release\fleet.exe"
    }

    # A report, never a gate: it writes to the scratch folder, so the tree
    # stays clean, and says if docs\test-map.md no longer matches the code.
    if (-not $failed) {
        $mapFile = Join-Path $scratch 'test-map.md'
        & powershell -NoProfile -ExecutionPolicy Bypass -File (Join-Path $PSScriptRoot 'test-map.ps1') -Out $mapFile *> $null
        if ($LASTEXITCODE -eq 0 -and (Test-Path $mapFile)) {
            $suspects = @(Get-Content $mapFile | Where-Object { $_ -match '^- (Flag|Test module|Plugin folder|plugins\.json)' }).Count
            $committed = Join-Path $root 'docs\test-map.md'
            $same = (Test-Path $committed) -and
                ((Get-Content $mapFile | Select-Object -Skip 3) -join "`n") -eq ((Get-Content $committed | Select-Object -Skip 3) -join "`n")
            $note = if ($same) { 'docs\test-map.md is current' } else { 'docs\test-map.md is out of date: run tools\test-map.ps1' }
            Write-Host ("info  {0,-12} {1} suspect(s); {2}" -f 'test-map', $suspects, $note)
        } else {
            Write-Host ("info  {0,-12} could not run test-map.ps1 (not a failure)" -f 'test-map')
        }
        # Which app needs a release for the hook; a report too.
        & powershell -NoProfile -ExecutionPolicy Bypass -File (Join-Path $PSScriptRoot 'hook-check.ps1')
    }
}

if ($Smoke) {
    Invoke-Step 'smoke' "powershell -NoProfile -ExecutionPolicy Bypass -File `"$(Join-Path $PSScriptRoot 'smoke.ps1')`""
}

Write-Host ("total {0:N1}s" -f $total.Elapsed.TotalSeconds)
if ($failed) { exit 1 }
exit 0
