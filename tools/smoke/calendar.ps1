# Calendar: a local file with an appointment, week, island and reminder.
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes, System.Security.Cryptography.ProtectedData
$log = "$data\nobledesktop.log"
$file = "$env:TEMP\Rauchkalender.ics"
$id = '00c0ffee00c0ffee'
$content = "$data\calendar-$id.bin"
$lines = if (Test-Path $log) { @(Get-Content $log).Count } else { 0 }

function WaitFor([int] $seconds, [scriptblock] $block) {
  $end = (Get-Date).AddSeconds($seconds)
  do {
    $found = & $block
    if ($found) { return $found }
    Start-Sleep 1
  } while ((Get-Date) -lt $end)
}
# As a server writes it: folded lines, a zone with the name of Windows and a link in the text.
function WriteFile([string] $title) {
  # Within the time of the reminder, so it is announced at once.
  $start = (Get-Date).AddMinutes(9)
  $utc = $start.ToUniversalTime().ToString("yyyyMMdd'T'HHmm'00Z'")
  $today = (Get-Date).ToString('yyyyMMdd')
  $text = @(
    'BEGIN:VCALENDAR', 'VERSION:2.0', 'PRODID:-//smoke test//EN',
    'BEGIN:VTIMEZONE', 'TZID:W. Europe Standard Time',
    'BEGIN:STANDARD', 'DTSTART:16010101T030000', 'TZOFFSETFROM:+0200', 'TZOFFSETTO:+0100', 'RRULE:FREQ=YEARLY;BYDAY=-1SU;BYMONTH=10', 'END:STANDARD',
    'BEGIN:DAYLIGHT', 'DTSTART:16010101T020000', 'TZOFFSETFROM:+0100', 'TZOFFSETTO:+0200', 'RRULE:FREQ=YEARLY;BYDAY=-1SU;BYMONTH=3', 'END:DAYLIGHT',
    'END:VTIMEZONE',
    'BEGIN:VEVENT', 'UID:next', "DTSTART:$utc", 'DURATION:PT30M', "SUMMARY:$title", 'DESCRIPTION:Join here: https://zo', ' om.us/j/123456789', 'END:VEVENT',
    'BEGIN:VEVENT', 'UID:daily', 'DTSTART;TZID=W. Europe Standard Time:20260105T120000', 'DURATION:PT1H', 'RRULE:FREQ=DAILY', 'SUMMARY:Rauchpause', 'END:VEVENT',
    'BEGIN:VEVENT', 'UID:whole', "DTSTART;VALUE=DATE:$today", 'SUMMARY:Rauchmesse', 'END:VEVENT',
    'END:VCALENDAR', '') -join "`r`n"
  [IO.File]::WriteAllText($file, $text)
}

$automation = [System.Windows.Automation.AutomationElement]
function Windows { $automation::RootElement.FindAll('Children', [System.Windows.Automation.PropertyCondition]::new($automation::ProcessIdProperty, (App).Id)) }
# The names of everything in our windows or in one of them, as a screen reader gets them.
function Names($windows = (Windows)) {
  $cache = [System.Windows.Automation.CacheRequest]::new()
  $cache.Add($automation::NameProperty)
  $active = $cache.Activate()
  try {
    foreach ($window in $windows) {
      $window.FindAll('Descendants', [System.Windows.Automation.Condition]::TrueCondition) | ForEach-Object { $_.Cached.Name }
    }
  }
  finally { $active.Dispose() }
}
# The widgets on the desktop show appointments too, so the page is only looked for in the window of the hub.
$hub = $null
function PageShows([string] $text, [int] $seconds = 30) { [bool](WaitFor $seconds { @(Names $hub) -like "*$text*" }) }
# Clicks a tab of the page.
function OpenTab([string[]] $names) {
  $found = WaitFor 30 {
    foreach ($window in Windows) {
      foreach ($name in $names) {
        $tab = $window.FindFirst('Descendants', [System.Windows.Automation.AndCondition]::new(
            [System.Windows.Automation.PropertyCondition]::new($automation::NameProperty, $name),
            [System.Windows.Automation.PropertyCondition]::new($automation::ControlTypeProperty, [System.Windows.Automation.ControlType]::TabItem)))
        if ($tab) { return @{ window = $window; tab = $tab } }
      }
    }
  }
  Check "the tab $($names[0]) is there" ($null -ne $found)
  if (-not $found) { return }
  $script:hub = $found.window
  $place = $found.tab.Current.BoundingRectangle
  [Win]::MoveTo([int]($place.X + $place.Width / 2), [int]($place.Y + $place.Height / 2))
  Start-Sleep 1
  [Win]::Click()
  Start-Sleep 3
}

# A link can only be entered by hand, and the dialog for a file belongs to Windows. So the list is written
# as the app itself does it.
$null = StopApp
WriteFile 'Rauchtermin'
$list = ConvertTo-Json -Depth 5 -InputObject @(@{ id = $id; name = 'Rauchkalender'; color = '#7aa2f7'; enabled = $true; remind = $true; source = @{ file = $file } })
$utf8 = [System.Text.UTF8Encoding]::new($false)
$sealed = [System.Security.Cryptography.ProtectedData]::Protect($utf8.GetBytes($list), $utf8.GetBytes('NobleDesktop/secret/v1'), 'CurrentUser')
[IO.File]::WriteAllBytes("$data\calendars.bin", $sealed)
[Win]::MoveTo(500, 500)
StartApp
# Above a maximized window the island is only a line.
$shell.MinimizeAll()

Check 'the calendar is loaded' ([bool](WaitFor 40 { Test-Path $content }))
if (Test-Path $content) {
  $raw = [System.Text.Encoding]::Latin1.GetString([IO.File]::ReadAllBytes($content))
  Check 'it is stored encrypted' (-not ($raw -match 'VCALENDAR|Rauch'))
}
# The name of the closed island, for example "Open the island: Rauchtermin, in 9 min".
Check 'the island counts down to the appointment' ([bool](WaitFor 30 { @(Names) -like '*Rauchtermin, in * min*' }))
Shot 'calendar-island'

$null = Run '--hub notes' 7
OpenTab 'Week', 'Woche'
Check 'the week shows the appointment' (PageShows 'Rauchtermin')
Check 'the week shows one that repeats' (PageShows 'Rauchpause')
Check 'the week shows one of the whole day' (PageShows 'Rauchmesse')
Shot 'calendar-week'
OpenTab 'Calendar', 'Kalender'
Check 'the calendar is in the list' (PageShows 'Rauchkalender.ics')
Check 'its folder is not shown' (-not (@(Names $hub) -like "*$env:TEMP*"))
Shot 'calendar-list'

OpenTab 'Week', 'Woche'
WriteFile 'Rauchwechsel'
Check 'a changed file is read again' (PageShows 'Rauchwechsel' 100)
Remove-Item $file
Start-Sleep 70
Check 'without the file the last state stays' (PageShows 'Rauchwechsel')
Check 'the app runs on' ($null -ne (App))

$null = StopApp
$written = @(Get-Content $log | Select-Object -Skip $lines)
Check 'the log names neither file nor appointments' (-not ($written -match 'Rauch|zoom|\.ics'))

# As if the app had ended while a calendar was being removed.
Remove-Item "$data\calendars.bin*"
StartApp
Check 'content without a calendar is deleted' (-not (Test-Path "$data\calendar-*"))
