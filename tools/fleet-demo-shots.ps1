<#
.SYNOPSIS
The pictures of Fleet for the product page: invented chats and
projects, each scene in a light and a dark picture, in marketing\media\fleet.

.DESCRIPTION
Runs tools\scene-shot.ps1 once per scene and mode, in the Fleet app, with the flag
`--fleet-demo=<scene>` (src\plugins\fleet\demo.rs). The test
instance reads nothing from the real Claude app, windows or files. Each
run shows a window for a few seconds and may take the keyboard: run it
when you are not typing.

The pictures have the pixel scale of this PC's display (150 % here).
Exit code: 0 all saved, 1 at least one scene failed.

.EXAMPLE
powershell -NoProfile -ExecutionPolicy Bypass -File tools\fleet-demo-shots.ps1 -Scene answer
#>
[CmdletBinding()]
param(
    # parts, half, chats, answer, menu, mini, tasks; none means all.
    [string[]]$Scene = @('parts', 'half', 'chats', 'answer', 'menu', 'mini', 'tasks'),
    [string]$Exe
)

$ErrorActionPreference = 'Stop'
$repo = Split-Path -Parent $PSScriptRoot
$out = Join-Path $repo 'marketing\media\fleet'
New-Item -ItemType Directory -Force $out | Out-Null
# The row shows the model name, as the product page says.
$settings = '{"fleet":{"show_model":true}}'
$failed = 0
foreach ($name in ($Scene | ForEach-Object { $_ -split ',' })) {
    foreach ($mode in 'light', 'dark') {
        $file = Join-Path $out "$name-$mode.png"
        $args = @{
            Scene          = "--fleet-demo=$name"
            App            = 'fleet'
            Mode           = $mode
            Demo           = $true
            PluginSettings = $settings
            Out            = $file
        }
        if ($Exe) { $args.Exe = $Exe }
        # Mini mode is a column of marks, 30 px wide before scaling.
        if ($name -eq 'mini') { $args.MinWidth = 20 }
        # scene-shot.ps1 points these at its scratch folder and leaves them.
        $savedData = $env:LOCALAPPDATA
        $savedInstance = $env:FLEET_INSTANCE
        try { & (Join-Path $PSScriptRoot 'scene-shot.ps1') @args }
        finally { $env:LOCALAPPDATA = $savedData; $env:FLEET_INSTANCE = $savedInstance }
        if ($LASTEXITCODE -ne 0) { Write-Output "FAIL $name $mode (exit $LASTEXITCODE)"; $failed++ }
    }
}
exit $(if ($failed) { 1 } else { 0 })
