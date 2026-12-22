<#
.SYNOPSIS
The pictures of Fleet for the product page: invented chats and projects, each
scene in a light and a dark picture, in marketing\media\fleet.

.DESCRIPTION
Two tests draw the scenes (demo_page_pictures_light and _dark in
src\plugins\fleet\tests\pictures.rs), as the Fleet app at 150 %. No window
opens and nothing is copied from the screen, so you can go on working, and
nothing of yours can get into a picture. Look at each picture before you
commit it.

Exit code: 0 all saved, 1 the tests failed.

.EXAMPLE
powershell -NoProfile -ExecutionPolicy Bypass -File tools\fleet-demo-shots.ps1
#>
[CmdletBinding()]
param()

$repo = Split-Path -Parent $PSScriptRoot
$from = Join-Path $repo 'target\shots\page'
$out = Join-Path $repo 'marketing\media\fleet'
Push-Location $repo
try { cargo test --lib demo_page_pictures -- --ignored } finally { Pop-Location }
if ($LASTEXITCODE -ne 0) { exit 1 }

New-Item -ItemType Directory -Force $out | Out-Null
Add-Type -AssemblyName System.Drawing
# The tests write pictures that are not packed; saving them again packs them.
Get-ChildItem $from -Filter *.png | ForEach-Object {
    $picture = [Drawing.Image]::FromFile($_.FullName)
    $picture.Save((Join-Path $out $_.Name), [Drawing.Imaging.ImageFormat]::Png)
    "saved $($_.Name) ($($picture.Width)x$($picture.Height))"
    $picture.Dispose()
}
exit 0
