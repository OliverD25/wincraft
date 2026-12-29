<#
.SYNOPSIS
Fails when fleet.exe holds a part of WinCraft that Fleet never uses.

.DESCRIPTION
fleet.exe and wincraft.exe come from one code base, and each main gives `run`
only its own parts (src\parts.rs), so the linker leaves the rest out. One call
from shared code into a WinCraft plugin brings that plugin back into fleet.exe
without a word. This reads the exe file, which is never started: the Windows
functions it imports and the texts inside it, against the list in
tools\fleet-parts.txt.

Each line of the list is "import <function>" or "text <words>", then " | " and
what it belongs to. With -Wincraft every line must also be found in that exe:
a line that is not there any more guards nothing.

The exit code is 0 when nothing on the list is in fleet.exe and 1 otherwise.

.EXAMPLE
powershell -NoProfile -ExecutionPolicy Bypass -File tools\fleet-parts.ps1 -Exe target\release\fleet.exe -Wincraft target\release\wincraft.exe

.EXAMPLE
powershell -NoProfile -ExecutionPolicy Bypass -File tools\fleet-parts.ps1 -Exe target\release\fleet.exe -Imports
Prints every function the exe imports, one "dll!function" per line.
#>
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$Exe,
    [string]$Wincraft,
    [switch]$Imports
)

$ErrorActionPreference = 'Stop'

function Read-Exe([string]$Path) {
    $bytes = [IO.File]::ReadAllBytes((Resolve-Path $Path).Path)
    # One character per byte, so a place in the text is a place in the file.
    return @{ Bytes = $bytes; Text = [Text.Encoding]::GetEncoding(28591).GetString($bytes) }
}

function Get-Imports($File) {
    $bytes = $File.Bytes
    $text = $File.Text
    $pe = [BitConverter]::ToInt32($bytes, 0x3C)
    $sections = [BitConverter]::ToUInt16($bytes, $pe + 6)
    $optional = $pe + 24
    if ([BitConverter]::ToUInt16($bytes, $optional) -ne 0x20B) { throw 'not a 64-bit exe' }
    $table = $optional + [BitConverter]::ToUInt16($bytes, $pe + 20)
    $places = for ($i = 0; $i -lt $sections; $i++) {
        $at = $table + 40 * $i
        [pscustomobject]@{
            From = [BitConverter]::ToUInt32($bytes, $at + 12)
            Size = [BitConverter]::ToUInt32($bytes, $at + 16)
            File = [BitConverter]::ToUInt32($bytes, $at + 20)
        }
    }
    $offset = {
        param($address)
        foreach ($place in $places) {
            if ($address -ge $place.From -and $address -lt $place.From + $place.Size) {
                return [int]($address - $place.From + $place.File)
            }
        }
        throw "address $address is in no section"
    }
    $word = { param($at) $text.Substring($at, $text.IndexOf([char]0, $at) - $at) }

    # Directory 1 holds the usual imports, 13 those loaded at first use.
    foreach ($directory in @(@(1, 20, 0, 12), @(13, 32, 16, 4))) {
        $number, $length, $namesAt, $dllAt = $directory
        $start = [BitConverter]::ToUInt32($bytes, $optional + 112 + 8 * $number)
        if ($start -eq 0) { continue }
        for ($entry = & $offset $start; ; $entry += $length) {
            $dll = [BitConverter]::ToUInt32($bytes, $entry + $dllAt)
            if ($dll -eq 0) { break }
            $dllName = & $word (& $offset $dll)
            $names = & $offset ([BitConverter]::ToUInt32($bytes, $entry + $namesAt))
            for (; ; $names += 8) {
                $name = [BitConverter]::ToInt64($bytes, $names)
                if ($name -eq 0) { break }
                if ($name -lt 0) {
                    "$dllName!#$($name -band 0xFFFF)"
                } else {
                    "$dllName!$(& $word ((& $offset $name) + 2))"
                }
            }
        }
    }
}

# The lines of the list that are in the exe.
function Find-Parts($File, $List) {
    $functions = @(Get-Imports $File | ForEach-Object { ($_ -split '!', 2)[1] })
    foreach ($line in $List) {
        $found = if ($line.Kind -eq 'import') {
            $functions -ccontains $line.What
        } else {
            $File.Text.IndexOf($line.What, [StringComparison]::Ordinal) -ge 0
        }
        if ($found) { $line }
    }
}

$fleet = Read-Exe $Exe
if ($Imports) {
    Get-Imports $fleet | Sort-Object -Unique
    exit 0
}

$listFile = Join-Path $PSScriptRoot 'fleet-parts.txt'
$list = foreach ($line in Get-Content -LiteralPath $listFile -Encoding UTF8) {
    if (-not $line.Trim() -or $line.StartsWith('#')) { continue }
    if ($line -cnotmatch '^(import|text) (.+?) \| (.+)$') { throw "cannot read this line of the list: $line" }
    [pscustomobject]@{ Kind = $Matches[1]; What = $Matches[2]; Part = $Matches[3] }
}
if (-not $list) { throw "$listFile names nothing" }

$bad = 0
foreach ($line in @(Find-Parts $fleet $list)) {
    Write-Host "fleet.exe holds $($line.Part) again: $($line.Kind) $($line.What)"
    $bad++
}
if ($Wincraft) {
    $there = @(Find-Parts (Read-Exe $Wincraft) $list)
    foreach ($line in $list | Where-Object { $there -notcontains $_ }) {
        Write-Host "wincraft.exe has no $($line.Kind) $($line.What) ($($line.Part)), so the line guards nothing"
        $bad++
    }
}
if ($bad) { exit 1 }
Write-Host "none of the $(@($list).Count) parts on the list is in fleet.exe"
