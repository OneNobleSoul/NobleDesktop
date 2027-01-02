# Discreet mode and copying text from the screen. A plain sheet of another program lies under our windows, so
# every other colour on a picture of it is a window of ours that should be missing.
. "$PSScriptRoot/sheet.ps1"

# Colours of the desktop beside its icons and widgets, in 8 by 8 fields. Our wallpaper moves only a little.
function Scene {
  $shell.MinimizeAll()
  Start-Sleep 3
  $large = [System.Drawing.Bitmap]::new(440, 410)
  $small = [System.Drawing.Bitmap]::new(8, 8)
  $graphics = [System.Drawing.Graphics]::FromImage($large)
  $graphics.CopyFromScreen(560, 150, 0, 0, $large.Size)
  $graphics.Dispose()
  $graphics = [System.Drawing.Graphics]::FromImage($small)
  $graphics.InterpolationMode = 'HighQualityBicubic'
  $graphics.DrawImage($large, 0, 0, 8, 8)
  $graphics.Dispose()
  foreach ($y in 0..7) { foreach ($x in 0..7) { $small.GetPixel($x, $y) } }
}
function Distance($one, $other) {
  $all = foreach ($i in 0..63) { [Math]::Abs($one[$i].R - $other[$i].R) + [Math]::Abs($one[$i].G - $other[$i].G) + [Math]::Abs($one[$i].B - $other[$i].B) }
  ($all | Measure-Object -Average).Average
}
$scene = Scene

# Without the mode the same pictures show our windows, so they would show a mistake as well.
OpenSheet
$null = Run '--hub settings' 6
Shot 'screen-off'
Check 'without the mode our windows are on a picture' ((Watch '' 1)[1] -gt 0)

$code = Run '--discreet on' 4
Shot 'screen-on'
Check 'discreet mode switches on' ($code -eq 0 -and (Settings).discreet.enabled)
Check 'every window is missing in captures' (AllMissing)
Check 'nothing of ours is on a picture' (IsClean (Watch '' 2))

# Opening is the moment in which a window could be seen.
$shell.MinimizeAll()
CloseSheet
OpenSheet
Check 'the hub is never seen while it opens' (IsClean (Watch '--hub looks' 7))
Check 'the hub is open' ([Win]::Count((App).Id, 0, 0x80) -eq 1)
foreach ($panel in 'clipboard', 'quick', 'text') { Check "the panel $panel is never seen while it opens" (IsClean (Watch "--flyout $panel" 5)) }
Check 'a new window is missing in captures as well' (AllMissing)

# Windows draws lists and tooltips in windows of their own, which would be seen.
$null = Run '--hub capture' 5
$tab = FindPart $automation::NameProperty 'Text from the screen'
if (-not $tab) { $tab = FindPart $automation::NameProperty 'Text vom Bildschirm' }
if ($tab) { ClickOn $tab }
$list = FindPart $automation::ControlTypeProperty ([System.Windows.Automation.ControlType]::ComboBox)
if ($list) {
  ClickOn $list
  $views = @(Get-Process msedgewebview2 -ErrorAction SilentlyContinue).Id
  $popups = [Seen]::Other($views, 0x11)
  $popups | ForEach-Object { Say "  popup: $_" }
  Check 'a list of choices opens inside of the window' ($popups.Count -eq 0 -and (IsClean (Watch '' 1)))
  [System.Windows.Forms.SendKeys]::SendWait('{ESC}')
} else { Say '  no list of choices to open' }

# The mode outlives the app and Explorer.
$null = StopApp
Check 'nothing is seen while the app starts' (IsClean (Watch '--autostart' 15))
Check 'the mode is still on after a start' (AllMissing)
Get-Process explorer | Stop-Process -Force
Start-Sleep 15
if (-not (Get-Process explorer -ErrorAction SilentlyContinue)) { Start-Process explorer; Start-Sleep 10 }
Check 'the mode outlives Explorer' ($null -ne (App) -and (AllMissing))
CloseSheet
# Explorer took the wallpaper along, and the new one is not ready for it at once.
foreach ($try in 1..10) {
  $distance = Distance $scene (Scene)
  Say "  the desktop differs by $([int] $distance)"
  if ($distance -lt 60) { break }
  [Win]::Layers() | ForEach-Object { Say "  $_" }
  Start-Sleep 3
}
Shot 'screen-explorer'
Check 'the wallpaper comes back after Explorer' ($distance -lt 60)

# The selection is never on a picture, with the mode or without it.
foreach ($mode in 'on', 'off') {
  $null = Run "--discreet $mode" 3
  OpenSheet
  Set-Clipboard 'untouched'
  $before = (LogLines).Count
  $watched = Watch '--copy-text' 4
  $news = (LogLines) | Select-Object -Skip $before
  if (@($news | Where-Object { $_ -like '*no language for text recognition*' }).Count) {
    Say '  no language for text recognition here'
    Check 'a language is found where one is installed' ($env:NOBLE_OCR -ne '1')
    Check 'without a language nothing is copied' ((Clip) -eq 'untouched')
    CloseSheet
    continue
  }
  # Without the mode other windows of ours may lie on the sheet.
  if ($mode -eq 'on') { Check 'the selection is on no picture' (IsClean $watched) }
  [System.Windows.Forms.SendKeys]::SendWait('{ESC}')
  Start-Sleep 2
  Check "Esc copies nothing, mode $mode" ((Clip) -eq 'untouched')

  $null = Run '--copy-text' 3
  DragOver 40
  Start-Sleep 5
  Shot "screen-copied-$mode"
  Say "  read: $(Clip)"
  Check "the text in the frame is copied, mode $mode" ((Clip) -like '*Invoice 4711*' -and (Clip) -like '*450*')
  CloseSheet
}
if ((Clip) -like '*Invoice*') {
  $null = Run '--flyout text' 4
  Shot 'screen-panel'
  [System.Windows.Forms.SendKeys]::SendWait('{ESC}')
  Check 'the history has the text once' ((Times (HistoryText) 'Invoice') -eq 1)
  OpenSheet
  $null = Run '--copy-text' 3
  DragOver 480
  Start-Sleep 5
  Shot 'screen-secret'
  Check 'a secret is copied' ((Clip) -like '*otpauth*')
  Check 'a secret is not in the history' ((Times (HistoryText) 'otpauth') -eq 0)
  CloseSheet
}

$null = Run '--hub settings' 5
Check 'the mode is off again' (-not (Settings).discreet.enabled)
$left = [Seen]::Other(@((App).Id), 0)
$left | ForEach-Object { Say "  still missing in captures: $_" }
Check 'every window is in captures again' ($left.Count -eq 0)

$private = @('Invoice', '4711', 'otpauth', $env:USERNAME) | Where-Object { ((LogLines) -join "`n").Contains($_, [StringComparison]::OrdinalIgnoreCase) }
Say "  found in the log: $private"
Check 'the log names no text from the screen' (-not $private)
Set-Clipboard 'smoke'
Remove-Item $file -ErrorAction SilentlyContinue
