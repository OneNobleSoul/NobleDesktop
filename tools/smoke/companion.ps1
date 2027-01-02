# The companion: a second animal on the same screen, and a treat for focus that brings something to wear.
$types = [System.Windows.Automation.ControlType]
$log = "$data\nobledesktop.log"
$treats = "$data\rewards.json"
$before = Settings

# The animals, their bubbles and the page carry names for a screen reader.
function Sees([string] $text, [int] $seconds = 30) {
  if (WaitFor $seconds { @(Names) -like "*$text*" }) { return $true }
  Say "  no '$text' in: $((@(Names) | Where-Object { $_ } | Select-Object -Unique) -join ' | ')"
  $false
}
function Treats { Get-Content $treats -Raw -ErrorAction SilentlyContinue | ConvertFrom-Json -AsHashtable }

ChangeSettings {
  param($s)
  $s.appearance.companion.name = 'Rauchkater'
  $s.companion.second.enabled = $true
  $s.companion.second.look.name = 'Rauchkatze'
}
Check 'the companion is there' (Sees 'Rauchkater')
Check 'the second animal is there' (Sees 'Rauchkatze')
Shot 'companion-two'

# The second one lives on a screen that is not connected. One minute of focus is missing for the next treat.
$today = (Get-Date).ToString('yyyy-MM-dd')
ChangeSettings {
  param($s)
  $s.companion.second.apart = $true
  $s.companion.second.monitor = 1
  $s.focus.workMin = 1
  Remove-Item "$treats*"
  @{ total = 4; days = @{ $today = @{ focusMin = 9; habits = @() } } } | ConvertTo-Json -Depth 5 | Set-Content $treats
}
Check 'without its own screen it is with the first one' ((Sees 'Rauchkater') -and (Sees 'Rauchkatze'))
$code = Run '--focus'
Check 'a minute of focus starts' ($code -eq 0)
# "New for Rauchkater: Beret." A bubble does not stay, so it comes before the file.
$said = WaitFor 100 { @(Names) -match 'Rauchkater: (Beret|Baskenm)' }
Shot 'companion-treat'
Say "  $said"
Check 'the animal tells what is new' ([bool] $said)
$now = Treats
Say "  $($now | ConvertTo-Json -Depth 5 -Compress)"
Check 'the minute has brought a treat' ($now.total -eq 5 -and $now.days[$today].focusMin -eq 10)

# Nothing is lost when the app is killed.
$lines = @(Get-Content $log).Count
Stop-Process -Id (App).Id -Force
Start-Sleep 3
StartApp '--autostart' 20
Check 'the treats are still there after a crash' ((Treats).total -eq 5)
Check 'their file is whole' (-not (Test-Path "$treats.corrupt") -and -not (@(Get-Content $log | Select-Object -Skip $lines) -match 'treats not saved'))
$null = Run '--hub companion' 7
$button = WaitFor 30 {
  foreach ($window in Windows) {
    foreach ($name in 'Beret: Put on', "Baskenm$([char]0xFC)tze: Anziehen") {
      $found = $window.FindFirst('Descendants', [System.Windows.Automation.AndCondition]::new(
          [System.Windows.Automation.PropertyCondition]::new($automation::NameProperty, $name),
          [System.Windows.Automation.PropertyCondition]::new($automation::ControlTypeProperty, $types::Button)))
      if ($found) { return $found }
    }
  }
}
if (-not $button) { $null = Sees 'Beret: Put on' 1 }
Check 'the page offers what is unlocked' ($null -ne $button)
if ($button) {
  $button.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
  Check 'the animal puts it on' ([bool] (WaitFor 10 { (Settings).appearance.companion.wear.head -eq 'beret' }))
  Shot 'companion-beret'
}

# The treats stay, the check of the backup looks for them.
ChangeSettings {
  param($s)
  $s.appearance.companion = $before.appearance.companion
  $s.companion = $before.companion
  $s.focus = $before.focus
  Remove-Item "$data\focus.json*"
}
Check 'the animal has its old name back' (Sees $before.appearance.companion.name)
Check 'the second animal is gone' (-not (@(Names) -like '*Rauchkatze*'))
