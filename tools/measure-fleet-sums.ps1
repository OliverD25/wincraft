# The sums of tools\measure-fleet.ps1: lines of JSON from Fleet's own
# measuring go in, one number per name comes out. The names are what a limit
# is written for, so a name never changes its meaning.

# What each number is, in the order of the table.
$measureWords = [ordered]@{
    'start.running'      = 'Start: tray icon and open key are there'
    'start.settled'      = 'Start: everything is read, Fleet rests'
    'window.first'       = 'The window shows, first time after a start'
    'window.again'       = 'The window shows again after hiding'
    'key.down'           = 'Down or Up in the list'
    'click.chat'         = 'A click picks a chat'
    'key.tab'            = 'Another tab at the top'
    'key.open-tab'       = 'Ctrl+Tab to another open chat'
    'key.page'           = 'Another page at the right'
    'key.search'         = 'A letter in the search box'
    'key.jump'           = 'Ctrl+P shows all sessions'
    'key.jump-letter'    = 'A letter in the box of Ctrl+P'
    'key.switch'         = 'Switch between sessions: the list, and a tap in it'
    'scroll.list'        = 'The wheel over the list'
    'scroll.page'        = 'The wheel over the page Roadmap'
    'frame.first'        = 'One frame: list and page, right after opening'
    'frame.tab.chats'    = 'One frame: tab Chats'
    'frame.tab.waits'    = 'One frame: tab Waits for you'
    'frame.tab.tasks'    = 'One frame: tab Tasks'
    'frame.tab.news'     = 'One frame: tab News'
    'frame.tab.stats'    = 'One frame: tab Stats'
    'frame.page.stats'   = 'One frame: page Stats'
    'frame.page.tasks'   = 'One frame: page Tasks'
    'frame.page.sessions' = 'One frame: page Sessions'
    'frame.page.roadmap' = 'One frame: page Roadmap'
    'frame.refresh'      = 'The frames while files change'
    'refresh.row'        = "A changed chat file shows in its row"
    'refresh.sessions'   = 'Reading the changed chat files'
    'refresh.tokens'     = 'Counting the tokens again'
    'refresh.cpu'        = 'Processor time of the readers while files change'
    'memory.start'       = 'Memory reserved after the start, window never shown'
    'memory.start.set'   = 'Memory in use after the start, window never shown'
    'memory.shown'       = 'Memory reserved after the window showed once'
    'memory.shown.set'   = 'Memory in use after the window showed once'
    'memory.used'        = 'Memory reserved after the window was used'
    'memory.used.set'    = 'Memory in use after the window was used'
    'memory.long'        = 'Memory reserved after -Long minutes'
    'memory.long.set'    = 'Memory in use after -Long minutes'
    'memory.hidden'      = 'Memory reserved after a minute hidden'
    'memory.hidden.set'  = 'Memory in use after a minute hidden'
    'memory.none.start'  = 'With no chats: memory reserved after the start'
    'memory.none.shown'  = 'With no chats: memory reserved, window shown'
    'hidden.cpu'         = 'Processor time while hidden'
    'hidden.wakes'       = 'Times its threads woke while hidden'
}

# The middle one of some values; of an even count the mean of the two.
function Get-Middle([double[]]$All) {
    $sorted = @($All | Sort-Object)
    if ($sorted.Count -eq 0) { return $null }
    $half = [int][math]::Floor($sorted.Count / 2)
    if ($sorted.Count % 2) { return $sorted[$half] }
    ($sorted[$half - 1] + $sorted[$half]) / 2
}

# One line of JSON per time, as Fleet wrote them.
function ConvertFrom-Times([string[]]$Lines) {
    foreach ($line in $Lines) {
        # A line may be half written yet.
        if ($line -match '^\{.*\}$') { $line | ConvertFrom-Json }
    }
}

function New-Number([string]$Name, [string]$Unit, [double[]]$Runs, [int]$Missed = 0, [string]$WorstOf = '') {
    $number = [ordered]@{ name = $Name; what = $measureWords[$Name]; unit = $Unit; median = $null; worst = $null; runs = @() }
    if ($Runs.Count) {
        $number.median = [math]::Round((Get-Middle $Runs), 2)
        $number.worst = [math]::Round(($Runs | Measure-Object -Maximum).Maximum, 2)
        $number.runs = @($Runs | ForEach-Object { [math]::Round($_, 2) })
    }
    if ($WorstOf) { $number.worst_of = $WorstOf }
    if ($Missed) { $number.missed = $Missed }
    $number
}

# A number for each name in the times, in ms. Where a time has parts, the
# medians of building and of painting the frame come with it.
function Get-Numbers($Times) {
    foreach ($group in @($Times | Where-Object { $_.name } | Group-Object name)) {
        $good = @($group.Group | Where-Object { $null -ne $_.ms })
        $worst = $good | Sort-Object ms -Descending | Select-Object -First 1
        $number = New-Number $group.Name 'ms' @($good | ForEach-Object { [double]$_.ms }) ($group.Count - $good.Count) "$($worst.of)"
        if ($good.Count -and $null -ne $good[0].built) {
            $number.built = [math]::Round((Get-Middle @($good | ForEach-Object { $_.built })), 2)
            $number.painted = [math]::Round((Get-Middle @($good | ForEach-Object { $_.painted })), 2)
        }
        $number
    }
}

# The table a person reads.
function Format-Numbers($Numbers) {
    $form = '{0,-20} {1,10} {2,10} {3,-7} {4,5}  {5}'
    $form -f 'number', 'median', 'worst', 'unit', 'runs', 'what'
    foreach ($name in $measureWords.Keys) {
        foreach ($number in @($Numbers | Where-Object { $_.name -eq $name })) {
            $what = $number.what
            if ($null -ne $number.built) { $what += " (build $($number.built), paint $($number.painted))" }
            if ($number.worst_of) { $what += "; worst: $($number.worst_of)" }
            if ($number.missed) { $what += "; $($number.missed) without an answer" }
            $form -f $name, $number.median, $number.worst, $number.unit, @($number.runs).Count, $what
        }
    }
}
