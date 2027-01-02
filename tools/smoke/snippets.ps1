# Text snippets: from the quick search into another program and into a console, without a trace in the clipboard
# history or the log. Leaves its list behind, backup.ps1 looks for that file.
. "$PSScriptRoot/sheet.ps1"

$folder = "$env:LOCALAPPDATA\noble-snippets"
Remove-Item $folder -Recurse -Force -ErrorAction SilentlyContinue
$null = New-Item -ItemType Directory $folder
# A text box that writes down what arrives in it.
@'
param($folder)
Add-Type -AssemblyName System.Drawing, System.Windows.Forms
$form = [System.Windows.Forms.Form]@{ Text = 'noble-box'; StartPosition = 'Manual'; Left = 40; Top = 60; Width = 600; Height = 400 }
$box = [System.Windows.Forms.TextBox]@{ Multiline = $true; AcceptsReturn = $true; AcceptsTab = $true; Dock = 'Fill' }
$box.Add_TextChanged({ [IO.File]::WriteAllText("$folder\typed.txt", $box.Text) })
$form.Controls.Add($box)
$form.Add_Shown({
  $form.TopMost = $true; $form.TopMost = $false; $form.Activate(); $null = $box.Focus()
  [IO.File]::WriteAllText("$folder\window.txt", "$($form.Handle.ToInt64())")
})
[System.Windows.Forms.Application]::Run($form)
'@ | Set-Content "$folder\box.ps1"

# By its title bar: a click into a console would select text there.
function ToFront([long] $window) {
  $place = [Win]::Place($window)
  [Win]::MoveTo($place[0] + 200, $place[1] + 12)
  Start-Sleep 1
  [Win]::Click()
  Start-Sleep 1
  if ([Win]::Front() -ne $window) { Say "  $([Win]::Describe([Win]::Front(), 'still in front'))" }
}
# Finds a snippet above the program in front, then sends the other keys one by one.
function Search([string] $title, [string[]] $keys) {
  Say "  $([Win]::Describe([Win]::Front(), "$title for"))"
  $null = Run '--flyout palette' 4
  Keys $title 3
  foreach ($key in $keys) { Keys $key }
}
function Typed { try { [IO.File]::ReadAllText("$folder\typed.txt") } catch { '' } }
# -eq overlooks characters without a width.
function Arrives([string] $what, [string] $wanted) {
  $ok = WaitFor 10 { [string]::Equals((Typed), $wanted, [StringComparison]::Ordinal) }
  if (-not $ok) { Say "  wanted $($wanted | ConvertTo-Json)"; Say "  there  $(Typed | ConvertTo-Json)" }
  Check $what ([bool] $ok)
}
function ClearBox { Keys '^{HOME}^+{END}{DEL}' 1 }
function Has([string] $name) { Test-Path "$folder\$name" }
function Button([string] $english, [string] $german) {
  $button = FindPart $automation::NameProperty $english
  if (-not $button) { $button = FindPart $automation::NameProperty $german }
  if (-not $button) { Say "  no '$english' in: $((@(Names) | Where-Object { $_ } | Select-Object -Unique) -join ' | ')" }
  $button
}
function Snippet([string] $title, [string] $text, [string[]] $fields = @()) {
  @{ id = $title; title = $title; text64 = [Convert]::ToBase64String([Text.Encoding]::UTF8.GetBytes($text)); keywords = ''; fields = $fields; createdAt = 1; updatedAt = 1 }
}

$payload = "{`"a`":`"{{7*7}}`",`"b`":`"`${HOME}`"}`n`t{% for x in y %} %00%0d%0a C:\x\..\`u{200b}`u{1F98A}`n"
$null = StopApp
Remove-Item "$data\snippets.json*"
$list = @(
  (Snippet 'qzpayload' $payload),
  (Snippet 'qzfield' 'ping {ziel} {skip}' 'ziel'),
  (Snippet 'qzlines' "echo a> one.txt`necho b> two.txt`n"),
  (Snippet 'qzlast' "echo c> three.txt`n")
)
ConvertTo-Json -InputObject $list -Depth 5 | Set-Content "$data\snippets.json"
StartApp
Check 'the list of snippets is read' ($null -ne (App) -and -not (Test-Path "$data\snippets.json.corrupt"))

CloseDialogs
$shell.MinimizeAll()
Start-Sleep 2
$boxProcess = Start-Process pwsh "-NoProfile -WindowStyle Hidden -File `"$folder\box.ps1`" `"$folder`"" -PassThru
$console = $null
try {
  $box = [long](WaitFor 30 { Get-Content "$folder\window.txt" -ErrorAction SilentlyContinue })
  Start-Sleep 2
  ToFront $box

  Search 'qzpayload' '{ENTER}'
  Arrives 'a snippet arrives unchanged, with the line breaks of Windows' ($payload -replace "`n", "`r`n")
  Check 'the program is in front again' ([Win]::Front() -eq $box)
  $copied = [System.Windows.Forms.Clipboard]::GetDataObject()
  $formats = if ($copied) { $copied.GetFormats() }
  Say "  clipboard: $($formats -join ', ')"
  Check 'the clipboard history of Windows leaves it out' ($formats -contains 'CanIncludeInClipboardHistory')
  # Something else shows that our history works at this moment.
  Set-Clipboard 'a plain note qzcontrol'
  $works = WaitFor 20 { (Test-Path "$data\clipboard.bin") -and (HistoryText).Contains('qzcontrol') }
  Check 'our history takes what is copied' ([bool] $works)
  if ($works) { Check 'our history leaves the snippet out' (-not (HistoryText).Contains('7*7')) }

  ClearBox
  Search 'qzfield' '{ENTER}'
  Shot 'snippets-field'
  Keys 'wert4711{ENTER}'
  Arrives 'the value is in its place, other braces stay' 'ping wert4711 {skip}'
  ClearBox
  Search 'qzfield' '{ENTER}', '{ENTER}'
  Arrives 'the value is still known' 'ping wert4711 {skip}'

  # A new run knows the list, but no value, and never inserts an empty one.
  ClearBox
  $null = StopApp
  StartApp
  ToFront $box
  Search 'qzfield' '{ENTER}', '{ENTER}'
  Shot 'snippets-forgotten'
  $still = Button 'Still empty' "Noch ausf`u{FC}llen"
  Check 'the value is forgotten with the app' ($null -ne $still -and (Typed) -eq '')
  Keys '{ESC}' 1
  Keys '{ESC}'
  $boxProcess | Stop-Process -Force
  Start-Sleep 1

  # The old console runs every line as soon as it arrives.
  Start-Process conhost.exe "cmd.exe /k `"title noble-console & cd /d $folder`""
  $console = WaitFor 20 { Get-Process | Where-Object { $_.MainWindowTitle -like '*noble-console*' } | Select-Object -First 1 }
  if (-not $console) { Say "  windows: $((Get-Process | Where-Object MainWindowTitle | ForEach-Object { "$($_.Name) '$($_.MainWindowTitle)'" }) -join ', ')" }
  Check 'a console is open' ($null -ne $console)
  if ($console) {
    $window = $console.MainWindowHandle.ToInt64()
    Start-Sleep 2
    ToFront $window
    Search 'qzlines' '{ENTER}'
    Shot 'snippets-question'
    $copy = Button 'Copy only' 'Nur kopieren'
    Check 'several lines need an answer first' ($null -ne $copy -and -not (Has 'one.txt') -and -not (Has 'two.txt'))
    if ($copy) {
      ClickOn $copy
      Say "  copied: $(Clip)"
      Check 'the text is only copied' ((Clip) -eq 'echo a> one.txt echo b> two.txt' -and -not (Has 'one.txt'))
      ToFront $window
      Search 'qzlines' '{ENTER}'
      $always = Button 'Insert anyway' "Trotzdem einf`u{FC}gen"
      if ($always) { ClickOn $always }
      Check 'after the question the lines arrive' ([bool](WaitFor 10 { Has 'one.txt' }))
      Check 'the last line waits' (-not (Has 'two.txt'))
      Shot 'snippets-console'
      Keys '{ENTER}'
      Check 'Enter runs the last line' ([bool](WaitFor 10 { Has 'two.txt' }))
    } else { Keys '{ESC}' 1; Keys '{ESC}' }

    ToFront $window
    Search 'qzlast' '{ENTER}'
    Start-Sleep 2
    Check 'a line break at the end is left out in a console' (-not (Has 'three.txt'))
    Keys '{ENTER}'
    Check 'the line itself has arrived' ([bool](WaitFor 10 { Has 'three.txt' }))
  }
}
finally {
  $boxProcess, $console | Where-Object { $_ } | Stop-Process -Force -ErrorAction SilentlyContinue
  Start-Sleep 1
  Remove-Item $folder -Recurse -Force -ErrorAction SilentlyContinue
}

$told = @(LogLines) -match 'qzpayload|qzfield|qzlines|qzlast|wert4711|7\*7|three\.txt'
$told | ForEach-Object { Say "  $_" }
Check 'the log tells nothing about snippets' ($told.Count -eq 0)
