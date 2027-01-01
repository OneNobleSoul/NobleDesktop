# Backup: write one, import it in the window, undo it, and an import that is killed in the middle.
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes, System.IO.Compression.FileSystem
$log = "$data\nobledesktop.log"
# Signs such as ~ in the folder for temporary files have a meaning when they are typed.
$folder = "$env:PUBLIC\noble-backup"
$zip = "$folder\smoke.zip"
$marker = 'noble-clipboard-marker'
$notesBefore = if (Test-Path "$data\notes.json") { [IO.File]::ReadAllBytes("$data\notes.json") }

function WaitFor([int] $seconds, [scriptblock] $block) {
  $end = (Get-Date).AddSeconds($seconds)
  do {
    $found = & $block
    if ($found) { return $found }
    Start-Sleep 1
  } while ((Get-Date) -lt $end)
}
function WriteNotes([string] $path, [string] $id, [string] $title) {
  ConvertTo-Json -InputObject @(, @{ id = $id; title = $title; body = ''; createdAt = 1000; updatedAt = 1000 }) | Set-Content $path
}
function Titles([string] $path = "$data\notes.json") { @((Get-Content $path -Raw -ErrorAction SilentlyContinue | ConvertFrom-Json).title) }

$automation = [System.Windows.Automation.AutomationElement]
$types = [System.Windows.Automation.ControlType]
# Something in our windows, by a property and its kind.
function Element($property, [string[]] $values, $type) {
  $ours = [System.Windows.Automation.PropertyCondition]::new($automation::ProcessIdProperty, (App).Id)
  foreach ($window in $automation::RootElement.FindAll('Children', $ours)) {
    foreach ($value in $values) {
      $found = $window.FindFirst('Descendants', [System.Windows.Automation.AndCondition]::new(
          [System.Windows.Automation.PropertyCondition]::new($property, $value),
          [System.Windows.Automation.PropertyCondition]::new($automation::ControlTypeProperty, $type)))
      if ($found) { return $found }
    }
  }
}
function Press([string[]] $names, $type = $types::Button) {
  $found = WaitFor 30 { Element $automation::NameProperty $names $type }
  Check "there is '$($names[0])'" ($null -ne $found)
  if (-not $found) { return }
  $pattern = $null
  if ($found.TryGetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern, [ref] $pattern)) { $pattern.Invoke() }
  else {
    $place = $found.Current.BoundingRectangle
    [Win]::MoveTo([int]($place.X + $place.Width / 2), [int]($place.Y + $place.Height / 2))
    [Win]::Click()
  }
  Start-Sleep 2
}
# The app ends and starts again by itself. Gives its window time to appear.
function Restarted([int] $old) {
  $isNew = {
    $now = App
    $null -ne $now -and $now.Id -ne $old
  }
  $null = WaitFor 60 $isNew
  Start-Sleep 15
  & $isNew
}

# An older file with this name is there already, and only a complete one may take its place.
New-Item -ItemType Directory -Force $folder | Out-Null
Set-Content $zip 'old'
$null = StopApp
WriteNotes "$data\notes.json" 'smokesaved' 'In der Sicherung'
StartApp
Set-Clipboard $marker
Start-Sleep 3
$code = Run "--backup $zip" 3
$null = WaitFor 60 { (Get-Item $zip).Length -gt 100 }
Check 'a backup from the command line' ($code -eq 0 -and (Get-Item $zip).Length -gt 100)
Check 'no half file is left' (-not (Test-Path "$zip.part"))

$archive = [IO.Compression.ZipFile]::OpenRead($zip)
try {
  $texts = @{}
  foreach ($entry in $archive.Entries) {
    $reader = [IO.StreamReader]::new($entry.Open())
    $texts[$entry.FullName] = $reader.ReadToEnd()
    $reader.Dispose()
  }
}
finally { $archive.Dispose() }
Say "  $($texts.Keys -join ', ')"
$manifest = $texts['manifest.json'] | ConvertFrom-Json
Check 'the manifest says what it is' ($manifest.app -eq 'NobleDesktop' -and $manifest.format -eq 1)
Check 'settings and notes are in the backup' ($texts.ContainsKey('settings.json') -and $texts['notes.json'] -like '*In der Sicherung*')
Check 'nothing else is in the backup' (@($texts.Keys | Where-Object { $_ -notmatch '^((manifest|settings|notes|tasks|habits|reminders|reading|workspaces)\.json|(looks|boards|widgets)/.+)$' }).Count -eq 0)
$all = $texts.Values -join "`n"
foreach ($private in $env:USERNAME, $env:COMPUTERNAME, $marker) { Check "the backup does not hold $private" (-not $all.Contains($private, 'OrdinalIgnoreCase')) }

# The whole way in the window, with the dialog of Windows.
$null = StopApp
WriteNotes "$data\notes.json" 'smokelater' 'Erst danach'
StartApp
$null = Run '--hub settings' 7
Press 'Backup', 'Sicherung' $types::TabItem
Shot 'backup-section'
Press 'Import backup', 'Sicherung einspielen'
# The box for the name of the file has had this number since Windows Vista.
$name = WaitFor 30 { Element $automation::AutomationIdProperty '1148' $types::Edit }
Check 'Windows asks for the file' ($null -ne $name)
$old = (App).Id
if ($name) {
  $name.SetFocus()
  [System.Windows.Forms.SendKeys]::SendWait("$zip{ENTER}")
  Start-Sleep 5
  Shot 'backup-preview'
  Press 'Import and restart', 'Einspielen und neu starten'
  Check 'the app starts again for the import' (Restarted $old)
  Shot 'backup-imported'
  Say "  notes: $((Titles) -join ', ')"
  Check 'the import adds to what is here' ((Titles) -contains 'In der Sicherung' -and (Titles) -contains 'Erst danach')
  Check 'nothing of the import is left over' (-not (Test-Path "$data\import"))

  $old = (App).Id
  Press 'Undo', 'Rückgängig machen'
  Press 'Undo and restart', 'Rückgängig machen und neu starten'
  Check 'the app starts again for the undo' (Restarted $old)
  Shot 'backup-undone'
  Check 'undo brings the notes back' ((Titles).Count -eq 1 -and (Titles) -contains 'Erst danach')
}

# An import that is unpacked already, with enough files that it takes a while. The app is killed as soon as
# it has started to exchange them.
$null = StopApp
$pictures = 2000
$files = "$data\import\files"
Remove-Item "$data\import", "$data\undo" -Recurse -Force -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force "$files\boards\images", "$data\boards\images" | Out-Null
WriteNotes "$files\notes.json" 'smokecrash' 'Nach dem Absturz'
foreach ($board in 0..3) {
  $items = foreach ($n in 0..($pictures / 4 - 1)) {
    $file = '{0:x16}.png' -f (0xb0000 + $board * 1000 + $n)
    [IO.File]::WriteAllText("$files\boards\images\$file", "picture $n")
    @{ id = "i$n"; type = 'image'; file = $file; x = 0; y = 0; w = 10; h = 10 }
  }
  $id = '{0:x16}' -f (0xb0 + $board)
  @{ id = $id; name = "Rauch $board"; createdAt = 1000; updatedAt = 1000; items = @($items) } | ConvertTo-Json -Depth 5 | Set-Content "$files\boards\$id.json"
}
'{"kind":"import","parts":["notes","boards"],"mode":"add","notes":[]}' | Set-Content "$data\import\plan.json"
function InPlace { @(Get-ChildItem "$data\boards\images" -Filter '00000000000b*.png').Count }

$process = Start-Process $exe '--autostart' -PassThru
$end = (Get-Date).AddSeconds(30)
while (-not (Test-Path "$data\import\swap.json") -and (Get-Date) -lt $end) { }
Stop-Process -Id $process.Id -Force
Start-Sleep 3
Say "  $(InPlace) of $pictures pictures were in place when the app was killed"
$lines = @(Get-Content $log).Count
StartApp '--autostart' 20
Get-Content $log | Select-Object -Skip $lines | ForEach-Object { Say "  $_" }
Check 'the next start ends the import' ((Titles) -contains 'Nach dem Absturz' -and (Titles) -contains 'Erst danach' -and (InPlace) -eq $pictures)
Check 'the folder of the import is gone' (-not (Test-Path "$data\import"))
$old = Titles "$data\undo\old\notes.json"
Check 'the old notes are kept for going back' ($old.Count -eq 1 -and $old -contains 'Erst danach')
Shot 'backup-after-crash'

# As it was before, for the uninstall.
$null = StopApp
Remove-Item "$data\undo", "$data\backup.json", "$data\backup.json.bak", "$data\notes.json.bak", $folder -Recurse -Force -ErrorAction SilentlyContinue
Remove-Item "$data\boards\00000000000000b?.json*", "$data\boards\images\00000000000b*.png"
if ($notesBefore) { [IO.File]::WriteAllBytes("$data\notes.json", $notesBefore) } else { Remove-Item "$data\notes.json" }
StartApp
