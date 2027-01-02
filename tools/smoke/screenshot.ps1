# Taking a picture of the screen, drawing on it, copying and saving it. What is blacked out must not be in the file,
# and the picture must be nowhere else. The same plain sheet as in screen.ps1 lies under our windows.
. "$PSScriptRoot/sheet.ps1"

$pictures = "$([Environment]::GetFolderPath('MyPictures'))\NobleDesktop"
$began = Get-Date
$linesBefore = (LogLines).Count
$oldFiles = @(Get-ChildItem $pictures -File -ErrorAction SilentlyContinue).FullName
function NewFiles { @(Get-ChildItem $pictures -File -ErrorAction SilentlyContinue | Where-Object { $_.FullName -notin $oldFiles }) }

# The name History belongs to an alias of PowerShell, which would win.
function ClipHistory { if (Test-Path "$data\clipboard.bin") { HistoryText } }

# A part of our windows by its name in one of both languages.
function Part([string[]] $names, [int] $seconds = 15) {
  $either = [System.Windows.Automation.OrCondition]::new([System.Windows.Automation.Condition[]] @($names | ForEach-Object { [System.Windows.Automation.PropertyCondition]::new($automation::NameProperty, $_) }))
  WaitFor $seconds {
    foreach ($window in Windows) {
      $found = $window.FindFirst('Descendants', $either)
      if ($found -and -not $found.Current.BoundingRectangle.IsEmpty) { return $found }
    }
  }
}
function Stage([int] $seconds = 15) { Part 'Picture to edit', 'Bild zum Bearbeiten' $seconds }
function Question([int] $seconds = 5) { Part 'Keep editing', 'Weiter bearbeiten' $seconds }
# The cross in the corner sends the same message.
function CloseEditor {
  $front = [Win]::Front()
  Say "  $([Win]::Describe($front, 'closes'))"
  $null = [Win]::Close($front)
  Start-Sleep 3
}
# Draws from one place of the picture to another. A small picture stands in full size in the middle of its window.
function DrawOn($image, [int] $x, [int] $y, [int] $toX, [int] $toY) {
  $box = (Stage).Current.BoundingRectangle
  $left = [int]($box.X + ($box.Width - $image.Width) / 2); $top = [int]($box.Y + ($box.Height - $image.Height) / 2)
  [Seen]::Drag($left + $x, $top + $y, $left + $toX, $top + $toY)
  Start-Sleep 1
}
# Ctrl+S, until there is a file with another hash than this one.
function Save([string] $hash) {
  Keys '^s' 0
  $null = WaitFor 15 { NewFiles | Where-Object { (Get-FileHash $_.FullName -ErrorAction SilentlyContinue).Hash -ne $hash } }
  Start-Sleep 1
}
# The file stays free, so it can be replaced.
function Picture([string] $path) { [System.Drawing.Bitmap]::new([IO.MemoryStream]::new([IO.File]::ReadAllBytes($path))) }
# How many pixels of an area have another colour.
function Others($image, [int] $colour, [int] $x, [int] $y, [int] $toX, [int] $toY, [int] $step = 1) {
  $count = 0
  for ($j = $y; $j -lt $toY; $j += $step) { for ($i = $x; $i -lt $toX; $i += $step) { if (($image.GetPixel($i, $j).ToArgb() -band 0xFFFFFF) -ne $colour) { $count++ } } }
  $count
}
# The parts of a PNG, and how many bytes follow after its end.
function Chunks([string] $path) {
  $bytes = [IO.File]::ReadAllBytes($path)
  $at = 8
  $names = while ($at + 12 -le $bytes.Length) {
    $name = [Text.Encoding]::ASCII.GetString($bytes, $at + 4, 4)
    $name
    $at += 12 + [BitConverter]::ToInt32([byte[]] $bytes[($at + 3)..$at], 0)
    if ($name -eq 'IEND') { break }
  }
  "$(($names | Select-Object -Unique) -join ' ') +$($bytes.Length - $at)"
}

OpenSheet
Set-Clipboard 'untouched'
$null = Run '--screenshot' 3
Shot 'shot-select'
Keys '{ESC}'
Check 'Esc opens no picture' ($null -eq (Stage 2) -and (NewFiles).Count -eq 0 -and (Clip) -eq 'untouched')

# The whole screen: what lies above the programs is missing on it.
$before = Watch '' 1
Say "  something of ours lay on the sheet before: $($before[1] -gt 0)"
$null = Run '--screenshot' 3
Keys 'a' 5
Check 'A takes the whole screen' ($null -ne (Stage))
Shot 'shot-whole'
Save
$files = NewFiles
Check 'the picture is saved' ($files.Count -eq 1)
if ($files.Count) {
  $image = Picture $files[0].FullName
  $screen = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
  Say "  $($image.Width)x$($image.Height), $(Chunks $files[0].FullName)"
  Check 'it is as large as the screen' ($image.Width -eq $screen.Width -and $image.Height -eq $screen.Height)
  # Messages of other programs are part of the picture.
  if ($covered.Count) { Say '  a message of Windows covers the sheet, so its colours say nothing' }
  else {
    $others = Others $image $colour $area.X ($area.Y + 230) $area.Right $area.Bottom 4
    Say "  $others places with another colour"
    Check 'nothing of ours is on it' ($others -eq 0)
  }
  $image.Dispose()
}
CloseEditor
Check 'without changes it closes at once' ($null -eq (Stage 1) -and $null -ne (App))
$oldFiles += $files.FullName

# One note. Copying tells no history about it.
$null = Run '--screenshot' 3
DragOver 40
$stage = Stage
Check 'the selected area opens' ($null -ne $stage)
if (-not $stage) { Shot 'shot-missing'; CloseSheet; return }
Start-Sleep 2
Shot 'shot-editor'
$history = WaitFor 10 { ClipHistory | Where-Object { $_.Contains('untouched') } }
Check 'the history has the text that was copied before' ($null -ne $history)
Keys '^c' 0
$null = WaitFor 15 { [System.Windows.Forms.Clipboard]::ContainsImage() }
# A history would take it a moment later.
Start-Sleep 3
$clip = [System.Windows.Forms.Clipboard]::GetDataObject()
$formats = @(if ($clip) { $clip.GetFormats($false) })
Say "  formats: $($formats -join ', ')"
$image = [System.Windows.Forms.Clipboard]::GetImage()
Check 'a picture is in the clipboard' ($null -ne $image)
foreach ($format in 'ExcludeClipboardContentFromMonitorProcessing', 'CanIncludeInClipboardHistory', 'CanUploadToCloudClipboard') { Check "it says $format" ($format -in $formats) }
if ($history) { Check 'the picture is not in the history' ((ClipHistory) -eq $history) }
if (-not $image) { CloseEditor; CloseSheet; return }
Say "  $($image.Width)x$($image.Height)"
# Otherwise the next checks would prove nothing.
$dark = Others $image 0xFFFFFF 30 30 400 150
Say "  $dark pixels of the text"
Check 'the text is on the picture' ($dark -gt 500)

$black = Part 'Black out', 'Schwärzen'
if ($black) { ClickOn $black }
DrawOn $image 18 18 412 162
Save
Shot 'shot-black'
$files = NewFiles
Say "  $($files.Name)"
Check 'one file is saved' ($files.Count -eq 1 -and $files[0].Name -match '^NobleDesktop \d{4}-\d\d-\d\d \d\d\.\d\d\.\d\d.*\.png$')
if ($files.Count) {
  $path = $files[0].FullName
  $saved = Picture $path
  Say "  $($saved.Width)x$($saved.Height), $(Chunks $path), corner $($saved.GetPixel(5, 5)), middle $($saved.GetPixel(200, 80))"
  Check 'it has the size of the area' ($saved.Width -eq $image.Width -and $saved.Height -eq $image.Height)
  Check 'it has pixels only' ((Chunks $path) -eq 'IHDR IDAT IEND +0')
  $others = Others $saved 0 22 22 408 158
  Say "  $others pixels are not black"
  Check 'what is blacked out is black in the file' ($others -eq 0)
  Check 'the rest is untouched' ((Others $saved $colour 0 0 $saved.Width 12) -eq 0)
  $saved.Dispose()

  # Saving again replaces the same file.
  $first = (Get-FileHash $path).Hash
  Keys 'a' 1
  DrawOn $image 60 172 380 100
  Save $first
  Shot 'shot-arrow'
  Say "  $((NewFiles).Name -join ', ')"
  Check 'saving again leaves one file' ((NewFiles).Count -eq 1 -and (Get-FileHash $path).Hash -ne $first)
  $saved = Picture $path
  Check 'the arrow lies on the black area' ((Others $saved 0 22 22 408 158) -gt 200)
  $saved.Dispose()
}

# Closing with changes asks first.
DrawOn $image 60 20 380 60
CloseEditor
Shot 'shot-question'
Check 'closing asks about the picture' ($null -ne (Question))
Keys '{ESC}'
Check 'Esc stays with the picture' ($null -eq (Question 1) -and $null -ne (Stage 2))
CloseEditor
$discard = Part 'Discard', 'Verwerfen'
if ($discard) { ClickOn $discard }
Check 'discarding closes only this window' ($null -eq (Stage 1) -and $null -ne (App))

# While our windows are hidden from captures, the editor is as well.
$null = Run '--discreet on' 4
Check 'the selection is on no picture' (IsClean (Watch '--screenshot' 4))
DragOver 40
Check 'the editor opens in discreet mode' ($null -ne (Stage))
Start-Sleep 2
Check 'the editor is missing in captures' ((AllMissing) -and (IsClean (Watch '' 2)))
CloseEditor
$null = Run '--discreet off' 4
CloseSheet

# The picture as the page got it, and the finished one, by the bytes with their size. In no other file.
$latin = [Text.Encoding]::Latin1
$big = { param($n) [byte[]] $b = [BitConverter]::GetBytes([int] $n); [Array]::Reverse($b); $latin.GetString($b) }
$asBmp = 'BM' + $latin.GetString([BitConverter]::GetBytes([int](54 + 4 * $image.Width * $image.Height)))
$asPng = 'IHDR' + (& $big $image.Width) + (& $big $image.Height)
$browser = "$env:LOCALAPPDATA\io.github.onenoblesoul.nobledesktop"
Check 'the profile of the browser is where it is looked for' (Test-Path $browser)
$seen = 0
$found = foreach ($entry in Get-ChildItem $data, $browser, $env:TEMP -Recurse -File -ErrorAction SilentlyContinue | Where-Object { $_.LastWriteTime -ge $began -and $_.Length -lt 100MB }) {
  try {
    $stream = [IO.File]::Open($entry.FullName, 'Open', 'Read', 'ReadWrite, Delete')
    try { $bytes = [byte[]]::new($stream.Length); $stream.ReadExactly($bytes, 0, $bytes.Length) } finally { $stream.Dispose() }
    $seen++
    $text = $latin.GetString($bytes)
    if ($text.Contains($asBmp, [StringComparison]::Ordinal) -or $text.Contains($asPng, [StringComparison]::Ordinal)) { $entry.FullName }
  } catch { Say "  not readable: $($entry.Name)" }
}
Say "  $seen files changed meanwhile, with the picture: $found"
Check 'the picture is in no other file' ($seen -gt 0 -and -not $found)
$image.Dispose()

$news = (LogLines) | Select-Object -Skip $linesBefore
$told = @($news | Where-Object { $_ -match 'NobleDesktop \d{4}-\d\d-\d\d' -or $_ -like '*\Pictures\*' -or $_ -like '*Invoice*' })
$told | ForEach-Object { Say "  $_" }
Check 'the log names no picture' ($told.Count -eq 0)
Set-Clipboard 'smoke'
Get-ChildItem $pictures -File -ErrorAction SilentlyContinue | Where-Object { $_.CreationTime -ge $began } | Remove-Item
Remove-Item $file -ErrorAction SilentlyContinue
