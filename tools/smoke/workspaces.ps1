# Workspaces: start one from the command line, the question before the first start.
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
Add-Type @'
using System;
using System.Runtime.InteropServices;
public static class Place {
  struct Rect { public int L, T, R, B; }
  [DllImport("user32.dll")] static extern bool SystemParametersInfo(uint action, uint value, out Rect r, uint update);
  [DllImport("user32.dll")] static extern bool SetWindowPos(IntPtr h, IntPtr after, int x, int y, int w, int t, uint flags);
  [DllImport("dwmapi.dll")] static extern int DwmGetWindowAttribute(IntPtr h, int attribute, out Rect r, int size);
  static int[] Numbers(Rect r) { return new[] { r.L, r.T, r.R - r.L, r.B - r.T }; }
  public static int[] WorkArea() { Rect r; SystemParametersInfo(0x30, 0, out r, 0); return Numbers(r); }
  // What is seen of a window, without the invisible border around it.
  public static int[] Of(IntPtr h) { Rect r; DwmGetWindowAttribute(h, 9, out r, 16); return Numbers(r); }
  public static void Move(IntPtr h, int x, int y, int w, int t) { SetWindowPos(h, IntPtr.Zero, x, y, w, t, 0x14); }
}
'@
$list = "$data\workspaces.json"
# The folder for temporary files has a short name here, Explorer tells the long one.
$folder = "$env:LOCALAPPDATA\noble-workspace"
$notepad = "$env:SystemRoot\System32\notepad.exe"
# The runner has an empty Notepad open, and the app would take its window instead of starting the program.
Get-Process notepad -ErrorAction SilentlyContinue | ForEach-Object {
  Say "  Notepad $($_.Id) runs already, its window: '$($_.MainWindowTitle)'"
  $null = $_.CloseMainWindow()
  if (-not $_.WaitForExit(5000)) { Say '  it stays open' }
}
$before = @(Get-Process notepad -ErrorAction SilentlyContinue).Id

function WaitFor([int] $seconds, [scriptblock] $block) {
  $end = (Get-Date).AddSeconds($seconds)
  do {
    $found = & $block
    if ($found) { return $found }
    Start-Sleep 1
  } while ((Get-Date) -lt $end)
}
function Entry([string] $id, [string] $kind, [string] $target, [double] $x) {
  $window = @{ monitor = @{ name = ''; nth = 0; index = 0; primary = $true }; x = $x; y = 0; w = 0.5; h = 1; state = 'normal' }
  @{ id = $id; kind = $kind; name = $id; target = $target; args = ''; identity = ''; window = $window }
}
# Windows of Notepad that were not open before.
function Notes { @(Get-Process notepad -ErrorAction SilentlyContinue | Where-Object { $_.Id -notin $before -and $_.MainWindowHandle -ne 0 }) }
function Folders { @((New-Object -ComObject Shell.Application).Windows() | Where-Object { $_.Document.Folder.Self.Path -eq $folder }) }
function Near([int[]] $now, [int[]] $wanted) {
  Say "  $($now -join ',') wanted $($wanted -join ',')"
  @(0..3 | Where-Object { [Math]::Abs($now[$_] - $wanted[$_]) -gt 4 }).Count -eq 0
}
# The left or right half of the screen without taskbar and dock.
function Half([int] $n) {
  $x, $y, $width, $height = [Place]::WorkArea()
  ($x + $n * [int]($width / 2)), $y, ([int]($width / 2)), $height
}
$automation = [System.Windows.Automation.AutomationElement]
function Press([string[]] $names) {
  $button = WaitFor 30 {
    $ours = [System.Windows.Automation.PropertyCondition]::new($automation::ProcessIdProperty, (App).Id)
    foreach ($window in $automation::RootElement.FindAll('Children', $ours)) {
      foreach ($name in $names) {
        $found = $window.FindFirst('Descendants', [System.Windows.Automation.PropertyCondition]::new($automation::NameProperty, $name))
        if ($found) { return $found }
      }
    }
  }
  if ($button) { $button.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke() }
  Check "there is a button '$($names[0])'" ($null -ne $button)
}

New-Item -ItemType Directory -Force $folder | Out-Null
$null = StopApp
$workspaces = @(
  @{ id = '00000000000000a1'; name = 'Zwei Worte'; entries = @((Entry 'note' 'app' $notepad 0), (Entry 'folder' 'folder' $folder 0.5)); look = ''; hotkey = 'Ctrl+Alt+9'; confirmed = $true },
  @{ id = '00000000000000a2'; name = 'Fremd'; entries = @(, (Entry 'note' 'app' $notepad 0)); look = ''; hotkey = ''; confirmed = $false }
)
ConvertTo-Json -InputObject $workspaces -Depth 10 | Set-Content $list
StartApp

# One from a file starts nothing before somebody has agreed.
$code = Run '--workspace Fremd' 8
Shot 'workspaces-question'
Check 'a workspace from a file starts nothing' ($code -eq 0 -and (Notes).Count -eq 0)
Press 'Looks right, allow', 'Passt, freigeben'
Start-Sleep 2
Check 'agreeing is stored' (@((Get-Content $list -Raw | ConvertFrom-Json) | Where-Object { -not $_.confirmed }).Count -eq 0)
Check 'agreeing alone starts nothing' ((Notes).Count -eq 0)

$code = Run '--workspace "zwei worte"' 3
$note = WaitFor 30 { Notes }
$null = WaitFor 30 { Folders }
# The places are checked once more by the app after a moment.
Start-Sleep 6
Shot 'workspaces-started'
Check 'a workspace starts its program' ($code -eq 0 -and (Notes).Count -eq 1)
Check 'a workspace opens its folder' ((Folders).Count -eq 1)
if ($note) { Check 'the program is on the left half' (Near ([Place]::Of(@(Notes)[0].MainWindowHandle)) (Half 0)) }
if (Folders) { Check 'the folder is on the right half' (Near ([Place]::Of([IntPtr]@(Folders)[0].HWND)) (Half 1)) }

# A hotkey brings the windows back that are open already, and the page takes that back.
if ($note) {
  $handle = @(Notes)[0].MainWindowHandle
  [Place]::Move($handle, 200, 150, 420, 320)
  Start-Sleep 1
  $moved = [Place]::Of($handle)
  [System.Windows.Forms.SendKeys]::SendWait('^%9')
  Start-Sleep 8
  Check 'the hotkey moves the open program back' (Near ([Place]::Of($handle)) (Half 0))
  Check 'nothing is opened twice' ((Notes).Count -eq 1 -and (Folders).Count -eq 1)
  $null = Run '--hub workspaces' 6
  Shot 'workspaces-done'
  Press 'Undo', 'Rückgängig'
  Start-Sleep 3
  Check 'undo puts the window where it was' (Near ([Place]::Of($handle)) $moved)
  Check 'undo closes nothing' ((Notes).Count -eq 1 -and (Folders).Count -eq 1)
}

$private = @($env:USERNAME, 'Zwei Worte', 'noble-workspace', ':\') | Where-Object { (Get-Content "$data\nobledesktop.log" -Raw).Contains($_, [StringComparison]::OrdinalIgnoreCase) }
Say "  found in the log: $private"
Check 'the log names no workspace and no folder' (-not $private)

# The next checks find the desktop as it was.
Notes | Stop-Process -Force
Folders | ForEach-Object { $_.Quit() }
$null = StopApp
Remove-Item $list, "$data\workspace-last.txt" -ErrorAction SilentlyContinue
Remove-Item $folder -Recurse -ErrorAction SilentlyContinue
