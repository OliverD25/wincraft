<#
.SYNOPSIS
The pictures of ClaudeDeck for the product page: invented chats and
projects, each scene in a light and a dark picture, in marketing\media\claudedeck.

.DESCRIPTION
Runs tools\scene-shot.ps1 once per scene and mode with the demo flag
`--claude-deck-demo=<scene>` (src\plugins\claude_deck\demo.rs). The test
instance reads nothing from the real Claude app, windows or files. Each
run shows a window for a few seconds and may take the keyboard: run it
when you are not typing.

The pictures have the pixel scale of this PC's display (150 % here).
Exit code: 0 all saved, 1 at least one scene failed.

.EXAMPLE
powershell -NoProfile -ExecutionPolicy Bypass -File tools\claudedeck-demo-shots.ps1 -Scene answer
#>
[CmdletBinding()]
param(
    # chats, answer, menu, mini, tasks; none means all.
    [string[]]$Scene = @('chats', 'answer', 'menu', 'mini', 'tasks'),
    [string]$Exe
)

$ErrorActionPreference = 'Stop'
$repo = Split-Path -Parent $PSScriptRoot
$out = Join-Path $repo 'marketing\media\claudedeck'
New-Item -ItemType Directory -Force $out | Out-Null
# The row shows the model name, as the product page says.
$settings = '{"claude_deck":{"show_model":true}}'
$failed = 0
foreach ($name in ($Scene | ForEach-Object { $_ -split ',' })) {
    foreach ($mode in 'light', 'dark') {
        $file = Join-Path $out "$name-$mode.png"
        $args = @{
            Scene          = "--claude-deck-demo=$name"
            Plugins        = @('claude_deck')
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
        $savedInstance = $env:WINCRAFT_INSTANCE
        try { & (Join-Path $PSScriptRoot 'scene-shot.ps1') @args }
        finally { $env:LOCALAPPDATA = $savedData; $env:WINCRAFT_INSTANCE = $savedInstance }
        if ($LASTEXITCODE -ne 0) { Write-Output "FAIL $name $mode (exit $LASTEXITCODE)"; $failed++ }
    }
}
exit $(if ($failed) { 1 } else { 0 })
