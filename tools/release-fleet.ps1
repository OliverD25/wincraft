<#
.SYNOPSIS
Publishes a Fleet release: takes the fleet.exe that GitHub built from the tag
fleet-v<version> of this repository and creates the release v<version> in
OliverD25/fleet.

.DESCRIPTION
The workflow .github\workflows\release-fleet.yml runs this script, and it runs
the same from a PC where `gh auth status` says you are signed in. In order:

1. Fleet's version is read from Cargo.toml ([package.metadata.fleet]) and must
   equal the tag. The tag must be on this commit, here and on GitHub, and the
   folder must have no uncommitted change.
2. The notes docs\fleet\release-notes\<version>.md must exist.
3. The repository OliverD25/fleet must exist with a first commit (GitHub puts
   the release's tag on it), and must not have this release yet.
4. On a PC: the workflow started by the tag has built the exe, and it is
   downloaded from that run, so people get what GitHub built from the public
   source. In the workflow, with -DryRun and with -BuildHere: cargo build
   --release --locked. The exe must say this version. On a PC it is then
   measured, and a limit of tools\fleet-limits.json that breaks stops the
   release. GitHub's machines have no graphics card, so they do not measure.
5. fleet.exe and SHA256SUMS.txt go to target\fleet-release. The app's updater
   downloads these two by name.
6. gh release create, marked as a pre-release below 1.0.0. Then both files are
   downloaded again and their checksum compared.

WinCraft's own releases and its "latest" are never touched: this script writes
only to OliverD25/fleet.

.PARAMETER BuildHere
On a PC: builds the exe here instead of taking GitHub's. For when GitHub's
minutes are used up.

.PARAMETER DryRun
Does steps 1 to 5, publishes nothing, and prints the command of step 6. What
would stop a real run (no tag yet, no repository yet) is a note here.

.EXAMPLE
powershell -NoProfile -ExecutionPolicy Bypass -File tools\release-fleet.ps1 -DryRun
#>
[CmdletBinding()]
param(
    # The tag the workflow was started by. Default: fleet-v<version>.
    [string]$Tag,
    [switch]$BuildHere,
    [switch]$DryRun
)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root
$target = 'OliverD25/fleet'

# Windows PowerShell turns a program's error output into an exception when the
# preference is Stop, so programs run with Continue and their exit code counts.
function Invoke-Program([scriptblock]$Command) {
    $ErrorActionPreference = 'Continue'
    $lines = & $Command 2>&1 | ForEach-Object { "$_" }
    [pscustomobject]@{ Ok = ($LASTEXITCODE -eq 0); Text = ($lines -join "`n").Trim() }
}

function Stop-Release([string]$Why) {
    Write-Host "STOP  $Why"
    exit 1
}

# What a real run must have. A dry run goes on without it.
function Assert-Ready([bool]$Condition, [string]$Why) {
    if ($Condition) { return }
    if (-not $DryRun) { Stop-Release $Why }
    Write-Host "note  a real run would stop here: $Why"
}

# ---------------------------------------------------------- 1. tag and version
$cargo = Get-Content -Raw (Join-Path $root 'Cargo.toml')
if ($cargo -notmatch '(?ms)^\[package\.metadata\.fleet\]\s*?\r?\nversion = "(\d+\.\d+\.\d+)"') {
    Stop-Release 'Cargo.toml has no version under [package.metadata.fleet]'
}
$version = $Matches[1]
if (-not $Tag) { $Tag = "fleet-v$version" }
if ($Tag -ne "fleet-v$version") { Stop-Release "the tag is $Tag, but Fleet's version in Cargo.toml is $version" }

$head = (Invoke-Program { git rev-parse HEAD }).Text
Assert-Ready ((Invoke-Program { git status --porcelain }).Text -eq '') 'the folder has uncommitted changes'
$here = (Invoke-Program { git tag --points-at HEAD }).Text -split "`n"
Assert-Ready ($here -contains $Tag) "the tag $Tag is not on this commit ($($head.Substring(0, 7)))"
# An annotated tag has a second line, ending in ^{}, with the commit.
$online = (Invoke-Program { git ls-remote --tags origin "refs/tags/$Tag" "refs/tags/$Tag^{}" }).Text
Assert-Ready ($online -match "(?m)^$head\s") "the tag $Tag is not on GitHub at this commit, so nobody could read the source of the exe"
Write-Host "ok    version $version, tag $Tag, commit $($head.Substring(0, 7))"

# ------------------------------------------------------------------- 2. notes
$notes = Join-Path $root "docs\fleet\release-notes\$version.md"
if (-not (Test-Path $notes) -or -not (Get-Content -Raw $notes).Trim()) { Stop-Release "no release notes in $notes" }
Write-Host "ok    notes docs\fleet\release-notes\$version.md"

# -------------------------------------------------------------- 3. repository
$repo = Invoke-Program { gh repo view $target --json isEmpty --jq .isEmpty }
Assert-Ready ($repo.Ok -and $repo.Text -eq 'false') "$target does not exist, is empty, or gh is not signed in: $($repo.Text)"
if ($repo.Ok) {
    $there = Invoke-Program { gh release view "v$version" --repo $target --json url --jq .url }
    Assert-Ready (-not $there.Ok) "v$version is already published: $($there.Text)"
}

# ------------------------------------------------------------------- 4. build
$out = Join-Path $root 'target\fleet-release'
if (Test-Path $out) { Remove-Item -Recurse -Force $out }
New-Item -ItemType Directory -Force $out | Out-Null
$exe = Join-Path $out 'fleet.exe'
if ($env:GITHUB_ACTIONS -or $DryRun -or $BuildHere) {
    Write-Host 'build cargo build --release --locked --bin fleet'
    $build = Invoke-Program { cargo build --release --locked --bin fleet }
    if (-not $build.Ok) {
        ($build.Text -split "`n") | Select-Object -Last 20 | ForEach-Object { Write-Host "      $_" }
        Stop-Release 'the build failed'
    }
    $folder = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { Join-Path $root 'target' }
    Copy-Item -Force (Join-Path $folder 'release\fleet.exe') $exe
} else {
    $run = Invoke-Program {
        gh run list --workflow release-fleet.yml --branch $Tag --commit $head --status success --limit 1 --json databaseId --jq '.[0].databaseId'
    }
    if (-not $run.Ok -or $run.Text -notmatch '^\d+$') {
        Stop-Release "GitHub has no finished build of $Tag yet. Wait for the workflow Release Fleet, or use -BuildHere"
    }
    $got = Invoke-Program { gh run download $run.Text --name fleet --dir $out }
    if (-not $got.Ok) { Stop-Release "the build of run $($run.Text) could not be downloaded: $($got.Text)" }
    $told = (Get-Content -Raw (Join-Path $out 'SHA256SUMS.txt')).Split(' ')[0]
    if ($told -ne (Get-FileHash $exe -Algorithm SHA256).Hash) { Stop-Release 'the downloaded exe is not the one GitHub built' }
    Write-Host "ok    built by GitHub, run $($run.Text)"
}
$facts = (Get-Item $exe).VersionInfo
if ($facts.ProductVersion -ne $version -or $facts.ProductName -ne 'Fleet') {
    Stop-Release "the exe says $($facts.ProductName) $($facts.ProductVersion), not Fleet $version"
}

if ($env:GITHUB_ACTIONS) {
    Write-Host 'note  the limits for time and memory are measured on a PC, not here'
} else {
    $limits = Invoke-Program { powershell -NoProfile -ExecutionPolicy Bypass -File (Join-Path $PSScriptRoot 'fleet-limits.ps1') -Exe $exe }
    ($limits.Text -split "`n") | ForEach-Object { Write-Host "      $_" }
    Assert-Ready $limits.Ok 'Fleet is not within its limits for time and memory (tools\fleet-limits.json)'
    if ($limits.Ok) { Write-Host 'ok    within every limit of tools\fleet-limits.json' }
}

# ---------------------------------------------------------------- 5. checksum
$sums = Join-Path $out 'SHA256SUMS.txt'
$hash = (Get-FileHash $exe -Algorithm SHA256).Hash.ToLowerInvariant()
"$hash  fleet.exe" | Set-Content $sums -Encoding ascii
Write-Host "ok    fleet.exe $version, $((Get-Item $exe).Length) bytes, sha256 $hash"

# ----------------------------------------------------------------- 6. release
$kind = if ([int]($version -split '\.')[0] -lt 1) { '--prerelease' } else { '--latest' }
$arguments = @('release', 'create', "v$version", $exe, $sums, '--repo', $target,
    '--title', "Fleet $version", '--notes-file', $notes, $kind)
if ($DryRun) {
    $shown = $arguments | ForEach-Object { if ($_ -match ' ') { '"' + $_ + '"' } else { $_ } }
    Write-Host "dry   nothing was published. A real run would do: gh $($shown -join ' ')"
    exit 0
}
$made = Invoke-Program { gh @arguments }
if (-not $made.Ok) { Stop-Release "gh could not create the release: $($made.Text)" }

$check = Join-Path $out 'published'
if (Test-Path $check) { Remove-Item -Recurse -Force $check }
$got = Invoke-Program { gh release download "v$version" --repo $target --dir $check }
if (-not $got.Ok) { Stop-Release "the release is out, but its files could not be downloaded: $($got.Text)" }
$same = (Get-FileHash (Join-Path $check 'fleet.exe') -Algorithm SHA256).Hash -eq $hash -and
    (Get-Content -Raw (Join-Path $check 'SHA256SUMS.txt')).Contains($hash)
if (-not $same) { Stop-Release 'the release is out, but its files are not the ones checked here: delete it' }
Write-Host "ok    published and downloaded again: $($made.Text)"
exit 0
