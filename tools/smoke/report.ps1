# Problem report: a run that was killed, a page that crashed, and the report as the user sees it.
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
$log = "$data\nobledesktop.log"
$session = "$data\session.txt"

function WaitFor([int] $seconds, [scriptblock] $block) {
  $end = (Get-Date).AddSeconds($seconds)
  do {
    $found = & $block
    if ($found) { return $found }
    Start-Sleep 1
  } while ((Get-Date) -lt $end)
}
# What the log has got since a number of lines.
function Since([int] $lines) { @(Get-Content $log | Select-Object -Skip $lines) }
function Lines { @(Get-Content $log).Count }
# The processes that run the pages of our windows.
function Pages { @(Get-CimInstance Win32_Process -Filter "Name = 'msedgewebview2.exe'" | Where-Object { $_.CommandLine -match '--type=renderer' -and $_.CommandLine -match 'nobledesktop' }) }

Check 'the app notes that it runs' (Test-Path $session)
$null = StopApp
Check 'a normal end takes the note away' (-not (Test-Path $session))

StartApp
$lines = Lines
(App) | Stop-Process -Force
Start-Sleep 3
Check 'a killed app leaves the note' (Test-Path $session)
StartApp '--autostart' 20
Check 'the next start tells about it' ([bool]((Since $lines) -like '*the last run did not end normally*'))
Check 'the taskbar is visible after a crash' ([Win]::TaskbarVisible())

# Every page crashes at once. They have to come back by themselves.
$lines = Lines
$dead = Pages
Say "  $($dead.Count) pages"
$dead | ForEach-Object { Stop-Process -Id $_.ProcessId -Force -ErrorAction SilentlyContinue }
$alive = WaitFor 30 { Pages | Where-Object { $_.ProcessId -notin $dead.ProcessId } }
Start-Sleep 5
Since $lines | ForEach-Object { Say "  $_" }
Check 'crashed pages are in the log' ($dead.Count -gt 0 -and [bool]((Since $lines) -like '*the page has crashed*'))
Check 'crashed pages are loaded again' ($null -ne $alive -and $null -ne (App))
Shot 'report-after-crash'

# The dialog, found by its names as a screen reader does it.
$automation = [System.Windows.Automation.AutomationElement]
function Element([string[]] $names, $type) {
  $ours = [System.Windows.Automation.PropertyCondition]::new($automation::ProcessIdProperty, (App).Id)
  foreach ($window in $automation::RootElement.FindAll('Children', $ours)) {
    foreach ($name in $names) {
      $wanted = [System.Windows.Automation.AndCondition]::new(
        [System.Windows.Automation.PropertyCondition]::new($automation::NameProperty, $name),
        [System.Windows.Automation.PropertyCondition]::new($automation::ControlTypeProperty, $type))
      $found = $window.FindFirst('Descendants', $wanted)
      if ($found) { return $found }
    }
  }
}
$null = Run '--hub about' 8
$button = WaitFor 30 { Element 'Report a problem', 'Problem melden' ([System.Windows.Automation.ControlType]::Button) }
Check 'there is a button for the report' ($null -ne $button)
if ($button) {
  $button.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
  $report = WaitFor 30 {
    $field = Element 'Report', 'Bericht' ([System.Windows.Automation.ControlType]::Edit)
    if ($field) { $field.GetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern).Current.Value }
  }
  Shot 'report-dialog'
  Say '--- the report'
  "$report" -split "`n" | ForEach-Object { Say "  $_" }
  Check 'the report is complete' ($report -match 'NobleDesktop problem report' -and $report -match 'the last run did not end normally' -and $report -match 'Monitors\s+0: \d+ x \d+' -and $report -match 'blocked sites 1' -and $report -match 'Log\s+\d{4}-')
  # The name of the PC is the start of other words in the log only if it is very short.
  $private = @($env:USERNAME, $env:COMPUTERNAME, 'example.com', ':\') | Where-Object { "$report".Contains($_, [StringComparison]::OrdinalIgnoreCase) }
  Say "  found in the report: $private"
  Check 'the report names neither user nor PC, sites or folders' (-not $private)
}
$text = Get-Content $log -Raw
$private = @($env:USERNAME, $env:COMPUTERNAME, ':\') | Where-Object { $text.Contains($_, [StringComparison]::OrdinalIgnoreCase) }
Say "  found in the log: $private"
Check 'the log names neither user nor PC or folders' (-not $private)
