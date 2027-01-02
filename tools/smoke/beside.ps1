# The view for a second screen. There is only one here, so it is opened by hand: it lies behind the programs, a click
# on it leaves them the focus, and it survives Explorer.
if (-not ('Beside' -as [type])) {
Add-Type @'
using System;
using System.Runtime.InteropServices;
public static class Beside {
  struct Point { public int X, Y; }
  [DllImport("user32.dll")] static extern IntPtr WindowFromPoint(Point p);
  [DllImport("user32.dll")] static extern IntPtr GetAncestor(IntPtr h, uint flags);
  [DllImport("user32.dll")] static extern int GetWindowLong(IntPtr h, int i);
  [DllImport("user32.dll")] static extern bool IsIconic(IntPtr h);
  // The window a click at this point belongs to. The page inside of it is a window of the browser.
  public static long At(int x, int y) { return GetAncestor(WindowFromPoint(new Point { X = x, Y = y }), 2).ToInt64(); }
  public static int Style(long h) { return GetWindowLong(new IntPtr(h), -20); }
  public static bool IsMinimized(long h) { return IsIconic(new IntPtr(h)); }
}
'@
}
$width = [System.Windows.Forms.SystemInformation]::PrimaryMonitorSize.Width

# How many of our windows as wide as the screen lie behind this one. The widgets are always among them.
function Wide([long] $window, [string] $when) {
  $places = @([Win]::Behind((App).Id, $window))
  Say "  $when behind it: $(($places | ForEach-Object { '{0},{1} {2}x{3}' -f $_[0], $_[1], ($_[2] - $_[0]), ($_[3] - $_[1]) }) -join ' | ')"
  @($places | Where-Object { $_[2] - $_[0] -eq $width }).Count
}
# A small window of another program in the upper left corner, with the focus.
function Open-Small {
  $job = Start-Job {
    Add-Type -AssemblyName System.Windows.Forms
    $form = New-Object System.Windows.Forms.Form
    $form.Text = 'Smoke test'
    $form.StartPosition = 'Manual'
    $form.Bounds = New-Object System.Drawing.Rectangle 0, 0, 260, 160
    $form.Add_Shown({ $this.TopMost = $true; $this.TopMost = $false; $this.Activate() })
    $form.Handle.ToInt64()
    [System.Windows.Forms.Application]::Run($form)
  }
  Start-Sleep 8
  @{ Job = $job; Window = [long](Receive-Job $job | Select-Object -First 1) }
}
# The first button with one of these names.
function FindButton([string[]] $names, $windows = (Windows)) {
  foreach ($window in $windows) {
    foreach ($name in $names) {
      $found = $window.FindFirst('Descendants', [System.Windows.Automation.AndCondition]::new(
          [System.Windows.Automation.PropertyCondition]::new($automation::NameProperty, $name),
          [System.Windows.Automation.PropertyCondition]::new($automation::ControlTypeProperty, [System.Windows.Automation.ControlType]::Button)))
      if ($found) { return $found }
    }
  }
}
# Clicks on the button of the view that closes it. False when there is none.
function Click-Close([long] $view) {
  $button = WaitFor 20 { FindButton 'Close', 'Schließen' @($automation::FromHandle([IntPtr] $view)) }
  if (-not $button) { Say "  it only has: $((Names @($automation::FromHandle([IntPtr] $view))) -join ', ')"; return $false }
  $box = $button.Current.BoundingRectangle
  [Win]::MoveTo([int]($box.X + $box.Width / 2), [int]($box.Y + $box.Height / 2))
  Start-Sleep 1
  [Win]::Click()
  $true
}

CloseDialogs
$other = Open-Other $false
$before = Wide $other.Window 'before'
$code = Run '--beside on' 8
$after = Wide $other.Window 'with the view'
Check 'the view for a second screen opens behind the programs' ($code -eq 0 -and $after -eq $before + 1)
Close-Other $other

$shell.MinimizeAll()
Start-Sleep 3
$small = Open-Small
try {
  Shot 'beside'
  # A free place between the widgets of the view. The companion may sit at one of them.
  $view = 0
  foreach ($point in @(440, 300), @(300, 420), @(440, 440), @(600, 300)) {
    [Win]::MoveTo($point[0], $point[1])
    Start-Sleep 1
    $found = [Beside]::At($point[0], $point[1])
    Say "  $([Win]::Describe([IntPtr] $found, "at $point"))"
    $place = [Win]::Place($found)
    if ($place[2] - $place[0] -eq $width -and -not ([Beside]::Style($found) -band 8)) { $view = $found; break }
  }
  Check 'the view lies in front of the desktop and not above everything' ($view -ne 0)
  if ($view) {
    Check 'it never takes the focus by its style' (([Beside]::Style($view) -band 0x08000000) -ne 0)
    $front = [Win]::Front()
    Say "  $([Win]::Describe([IntPtr] $front, 'in front'))"
    [Win]::Click()
    Start-Sleep 2
    Say "  $([Win]::Describe([IntPtr] ([Win]::Front()), 'after the click'))"
    Check 'a click on it leaves the focus where it was' ($front -eq $small.Window -and [Win]::Front() -eq $front)
    Check 'and the other program in front' ((Wide $small.Window 'after the click') -eq $before + 1)
    $clicked = Click-Close $view
    $closed = WaitFor 10 { (Wide $small.Window 'after closing') -eq $before }
    Check 'its button closes it' ($clicked -and $closed)
    Check 'also without the focus' ([Win]::Front() -eq $front)
  }

  # Explorer takes it along, like the widgets.
  $null = Run '--beside on' 8
  Get-Process explorer | Stop-Process -Force
  Start-Sleep 15
  if (-not (Get-Process explorer -ErrorAction SilentlyContinue)) { Start-Process explorer; Start-Sleep 10 }
  $back = WaitFor 30 { (Wide $small.Window 'after Explorer') -eq $before + 1 }
  Shot 'beside-explorer'
  Check 'the view comes back after Explorer' ($null -ne (App) -and $back)
  $code = Run '--beside off' 4
  Check 'and closes on request' ($code -eq 0 -and (Wide $small.Window 'after --beside off') -eq $before)

  # From the hub it shows itself in front of the programs, and the hub makes room as long as it is open.
  $null = Run '--hub games' 8
  $hub = (Windows | Where-Object { -not ([Beside]::Style($_.Current.NativeWindowHandle) -band 0x80) } | Select-Object -First 1).Current.NativeWindowHandle
  $button = WaitFor 30 { FindButton 'Have a look', 'Ansehen' }
  Check 'the hub offers a look at the view' ($null -ne $button)
  if ($button) {
    $button.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
    $opened = WaitFor 15 { Start-Sleep 1; $at = [Beside]::At(100, 100); if ([Win]::Place($at)[2] -eq $width -and [Beside]::Style($at) -band 0x08000000) { $at } }
    Say "  $([Win]::Describe([IntPtr] ([Beside]::At(100, 100)), 'at 100 100'))"
    Shot 'beside-hub'
    Check 'then it lies in front of the programs' ($opened -and -not ([Beside]::Style($opened) -band 8))
    Check 'and the hub is out of the way' ([Beside]::IsMinimized($hub))
    if ($opened) { $null = Click-Close $opened }
    Check 'which comes back afterwards' ([bool](WaitFor 10 { -not [Beside]::IsMinimized($hub) }))
  }
}
finally {
  $null = Run '--beside off' 2
  Close-Other $small
}
