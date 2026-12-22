<#
.SYNOPSIS
Points the download links in the README of OliverD25/fleet to the newest
fleet.exe that people can see there.

.DESCRIPTION
GitHub's address for "the latest release" leaves out pre-releases, and all of
Fleet's are pre-releases below 1.0.0. So the README names a version, and this
script moves it. release-fleet.ps1 runs it after a release. Run it by hand
after a release was hidden (made a draft): the links go back to the version
before.

It changes only addresses of the form .../releases/download/v<version>/fleet.exe
and commits nothing when they are right already. The new address must answer
first.

.PARAMETER Text
A file that replaces the README's text, for a change of its words. Its links
get the newest version in the same commit.

.PARAMETER DryRun
Says what would change, and changes nothing.
#>
[CmdletBinding()]
param([string]$Text, [switch]$DryRun)

$ErrorActionPreference = 'Stop'
$target = 'OliverD25/fleet'
$utf8 = New-Object System.Text.UTF8Encoding($false)

function Stop-Link([string]$Why) {
    Write-Host "STOP  $Why"
    exit 1
}

# Newest first, without drafts: what a visitor sees.
$tags = @(gh api "repos/$target/releases?per_page=30" --jq '.[] | select(.draft | not) | .tag_name')
if ($LASTEXITCODE -ne 0) { Stop-Link 'the releases could not be read. Is gh signed in?' }
$newest = $tags | Where-Object { $_ -match '^v\d+\.\d+\.\d+$' } |
    Sort-Object { [version]$_.Substring(1) } | Select-Object -Last 1
if (-not $newest) { Stop-Link "$target shows no release" }

$address = "https://github.com/$target/releases/download/$newest/fleet.exe"
try {
    Invoke-WebRequest -Uri $address -Method Head -UseBasicParsing | Out-Null
} catch {
    Stop-Link "$address does not answer: $($_.Exception.Message)"
}

$file = gh api "repos/$target/contents/README.md" | ConvertFrom-Json
if ($LASTEXITCODE -ne 0) { Stop-Link 'the README could not be read' }
$public = $utf8.GetString([Convert]::FromBase64String($file.content))
$from = if ($Text) { [IO.File]::ReadAllText((Resolve-Path $Text), $utf8).Replace("`r`n", "`n") } else { $public }
$pattern = 'https://github\.com/OliverD25/fleet/releases/download/v\d+\.\d+\.\d+/fleet\.exe'
$found = [regex]::Matches($from, $pattern).Count
if ($found -eq 0) { Stop-Link 'the README has no direct link to fleet.exe' }
$new = [regex]::Replace($from, $pattern, $address)
if ($new -ceq $public) {
    Write-Host "ok    the README links to $newest already"
    exit 0
}
if ($DryRun) {
    Write-Host "dry   $found links would go to $newest"
    exit 0
}

$body = @{
    message = "README: the download links go to Fleet $($newest.Substring(1))"
    content = [Convert]::ToBase64String($utf8.GetBytes($new))
    sha     = $file.sha
} | ConvertTo-Json
$request = [IO.Path]::GetTempFileName()
[IO.File]::WriteAllText($request, $body, $utf8)
$made = gh api -X PUT "repos/$target/contents/README.md" --input $request --jq .commit.html_url
$ok = $LASTEXITCODE -eq 0
Remove-Item $request
if (-not $ok) { Stop-Link "the README could not be changed: $made" }
Write-Host "ok    $found links go to $newest now: $made"
exit 0
