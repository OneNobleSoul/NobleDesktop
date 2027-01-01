# Installs the setup, drives the real app and removes it again.
# Runs in CI on Windows. Writes screenshots and a report to -Out.
#   pwsh tools/smoke.ps1 -Setup target/release/bundle/nsis/NobleDesktop_0.1.0_x64-setup.exe -Out smoke
param(
  [Parameter(Mandatory)] [string] $Setup,
  [string] $Out = 'smoke'
)
$ErrorActionPreference = 'Stop'
New-Item -ItemType Directory -Force $Out | Out-Null
$failures = [System.Collections.Generic.List[string]]::new()

Add-Type -AssemblyName System.Drawing, System.Windows.Forms
Add-Type @'
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
using System.Text;
public static class Win {
  delegate bool Callback(IntPtr h, IntPtr p);
  [DllImport("user32.dll")] static extern bool EnumWindows(Callback c, IntPtr p);
  [DllImport("user32.dll")] static extern bool EnumChildWindows(IntPtr h, Callback c, IntPtr p);
  [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetWindowText(IntPtr h, StringBuilder s, int n);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetClassName(IntPtr h, StringBuilder s, int n);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern IntPtr FindWindow(string c, string t);
  [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr h, out Rect r);
  [DllImport("user32.dll")] static extern int GetWindowLong(IntPtr h, int i);
  [DllImport("user32.dll")] static extern IntPtr WindowFromPoint(Point p);
  [DllImport("user32.dll")] static extern IntPtr GetAncestor(IntPtr h, uint flags);
  [DllImport("user32.dll")] static extern bool SetCursorPos(int x, int y);
  [DllImport("user32.dll")] static extern void mouse_event(uint flags, uint x, uint y, uint data, IntPtr extra);
  struct Point { public int X, Y; }
  struct Rect { public int L, T, R, B; }
  static string Describe(IntPtr h, string where) {
    var title = new StringBuilder(200); GetWindowText(h, title, 200);
    var name = new StringBuilder(200); GetClassName(h, name, 200);
    Rect r; GetWindowRect(h, out r);
    return string.Format("{0} [{1}] '{2}' visible={3} rect={4},{5} {6}x{7} style=0x{8:X} ex=0x{9:X}", where, name, title, IsWindowVisible(h), r.L, r.T, r.R - r.L, r.B - r.T, GetWindowLong(h, -16), GetWindowLong(h, -20));
  }
  static bool Owns(IntPtr h, uint pid) { uint p; GetWindowThreadProcessId(h, out p); return p == pid; }
  public static List<string> Of(uint pid) {
    var list = new List<string>();
    EnumWindows((h, _) => { if (Owns(h, pid) && IsWindowVisible(h)) list.Add(Describe(h, "top")); return true; }, IntPtr.Zero);
    EnumChildWindows(FindWindow("Progman", null), (h, _) => { if (Owns(h, pid)) list.Add(Describe(h, "desktop")); return true; }, IntPtr.Zero);
    return list;
  }
  // Our own top-level windows that have all (or none) of these extended styles.
  public static int Count(uint pid, int all, int none) {
    int count = 0;
    EnumWindows((h, _) => {
      int ex = GetWindowLong(h, -20);
      var title = new StringBuilder(200); GetWindowText(h, title, 200);
      if (Owns(h, pid) && IsWindowVisible(h) && title.Length > 0 && (ex & all) == all && (ex & none) == 0) count++;
      return true;
    }, IntPtr.Zero);
    return count;
  }
  // A topmost window of ours that takes clicks lies at this point.
  public static bool Above(uint pid, int x, int y) {
    IntPtr top = GetAncestor(WindowFromPoint(new Point { X = x, Y = y }), 2);
    return Owns(top, pid) && (GetWindowLong(top, -20) & 8) != 0;
  }
  public static string Under(int x, int y) { return Describe(WindowFromPoint(new Point { X = x, Y = y }), "under " + x + "," + y); }
  public static void MoveTo(int x, int y) { SetCursorPos(x, y); mouse_event(1, 0, 0, 0, IntPtr.Zero); }
  public static void Click() { mouse_event(2, 0, 0, 0, IntPtr.Zero); mouse_event(4, 0, 0, 0, IntPtr.Zero); }
  public static bool TaskbarVisible() { return IsWindowVisible(FindWindow("Shell_TrayWnd", null)); }
}
'@

function Say([string] $text) { Write-Host $text; Add-Content "$Out/report.txt" $text }
function Check([string] $what, [bool] $ok) {
  Say ("{0} {1}" -f ($(if ($ok) { 'ok  ' } else { 'FAIL' })), $what)
  if (-not $ok) { $failures.Add($what) }
}
function Shot([string] $name) {
  $area = [System.Windows.Forms.SystemInformation]::VirtualScreen
  $image = New-Object System.Drawing.Bitmap $area.Width, $area.Height
  $graphics = [System.Drawing.Graphics]::FromImage($image)
  $graphics.CopyFromScreen($area.Location, [System.Drawing.Point]::Empty, $area.Size)
  $image.Save("$PWD/$Out/$name.jpg", [System.Drawing.Imaging.ImageFormat]::Jpeg)
  $graphics.Dispose(); $image.Dispose()
}
function App { Get-Process nobledesktop -ErrorAction SilentlyContinue | Sort-Object StartTime | Select-Object -First 1 }

$cursorKey = 'HKCU:\Control Panel\Cursors'
$cursorBefore = (Get-Item $cursorKey).GetValue('Arrow', '')

Say "Windows build $([Environment]::OSVersion.Version)"
Start-Process $Setup '/S' -Wait
$exe = "$env:LOCALAPPDATA\NobleDesktop\nobledesktop.exe"
Check 'installed' (Test-Path $exe)

# The first start as Windows does it: only the desktop, no window in front.
Start-Process $exe '--autostart'
Start-Sleep 20
$app = App
Check 'app is running' ($null -ne $app)
# The runner has a console in front. This also shows whether the desktop survives "show desktop".
$shell = New-Object -ComObject Shell.Application
$shell.MinimizeAll()
Start-Sleep 6
Shot '1-desktop'
$shell.ToggleDesktop()
Start-Sleep 4
Shot '1-win-d'
$shell.ToggleDesktop()
Start-Sleep 2
if ($app) {
  $windows = [Win]::Of($app.Id)
  $windows | ForEach-Object { Say "  $_" }
  Check 'wallpaper sits in the desktop' (@($windows | Where-Object { $_ -like 'desktop*' }).Count -gt 0)
  # Tool windows (0x80) are not in Alt+Tab, app windows (0x40000) are.
  Check 'nothing of the desktop is in Alt+Tab' ([Win]::Count($app.Id, 0, 0x80) -eq 0 -and [Win]::Count($app.Id, 0x40000, 0) -eq 0)
  # Topmost, layered, transparent for the mouse.
  Check 'overlay lets clicks through' ([Win]::Count($app.Id, 0x80028, 0) -gt 0)
  foreach ($x in 12, 500) { Say "  $([Win]::Under($x, 420))" }
}

# The bar at the top edge opens when the pointer rests there and closes when it leaves.
if ($app) {
  $middle = [int]([System.Windows.Forms.SystemInformation]::PrimaryMonitorSize.Width / 2)
  $shell.MinimizeAll()
  Start-Sleep 2
  [Win]::MoveTo($middle, 300)
  Start-Sleep 1
  Check 'closed island lets clicks through' (-not [Win]::Above($app.Id, $middle, 90))
  [Win]::MoveTo($middle, 0)
  Start-Sleep 2
  Say "  $([Win]::Under($middle, 90))"
  Shot '1-island'
  Check 'island opens at the top edge' ([Win]::Above($app.Id, $middle, 90))
  [Win]::MoveTo($middle, 500)
  Start-Sleep 2
  Check 'island closes again' (-not [Win]::Above($app.Id, $middle, 90))
}

$found = "$([Environment]::GetFolderPath('MyDocuments'))\Rauchprobe.txt"
Set-Content $found 'smoke'
foreach ($step in @(@('2-look', '--look papierwerk'), @('3-palette', '--flyout palette'), @('4-clipboard', '--flyout clipboard'), @('4-quick', '--flyout quick'), @('5-hub', '--hub'))) {
  Start-Process $exe $step[1] -Wait
  Start-Sleep 8
  Shot $step[0]
  Check "alive after $($step[1])" ($null -ne (App))
}
# Finds a file by its name, once the index had time to notice it.
Start-Process $exe '--flyout palette' -Wait
Start-Sleep 5
[System.Windows.Forms.SendKeys]::SendWait('rauchprobe')
Start-Sleep 3
Shot '3-files'
[System.Windows.Forms.SendKeys]::SendWait('{ESC}')
Remove-Item $found
# Types into the task widget of this look. Its place belongs to a screen of 1024 x 768.
$screen = [System.Windows.Forms.SystemInformation]::PrimaryMonitorSize
if ($screen.Width -eq 1024 -and $screen.Height -eq 768) {
  $shell.MinimizeAll()
  Start-Sleep 3
  [Win]::MoveTo(214, 331)
  Start-Sleep 1
  Say "  $([Win]::Under(214, 331))"
  [Win]::Click()
  Start-Sleep 1
  [System.Windows.Forms.SendKeys]::SendWait('Smoke test{ENTER}')
  Start-Sleep 3
  Shot '5-typing'
  $tasks = Get-Content "$env:APPDATA\NobleDesktop\tasks.json" -Raw -ErrorAction SilentlyContinue
  Check 'a desktop widget takes text' ("$tasks" -like '*Smoke test*')
  Start-Process $exe '--hub' -Wait
  Start-Sleep 5
}
$app = App
if ($app) {
  [Win]::Of($app.Id) | ForEach-Object { Say "  $_" }
  Check 'only the hub is in Alt+Tab' ([Win]::Count($app.Id, 0, 0x80) -eq 1)
}

$all = Get-Process nobledesktop, msedgewebview2 -ErrorAction SilentlyContinue
Say ("memory {0:N0} MB in {1} processes" -f (($all | Measure-Object PrivateMemorySize64 -Sum).Sum / 1MB), @($all).Count)

# Waits for the end by itself, only the watching process needs a moment longer.
$quit = Start-Process $exe '--quit' -Wait -PassThru
Start-Sleep 2
Check 'ends on --quit' ($quit.ExitCode -eq 0 -and $null -eq (App))
Check 'taskbar is visible' ([Win]::TaskbarVisible())

Start-Process $exe '--autostart'
Start-Sleep 12
Start-Process $Setup '/S' -Wait
Check 'an update ends the running app' ($null -eq (App))
Check 'an update keeps the taskbar' ([Win]::TaskbarVisible())

# As if the introduction was done, so the pages open.
$file = "$env:APPDATA\NobleDesktop\settings.json"
$settings = Get-Content $file -Raw | ConvertFrom-Json -AsHashtable
$settings.onboarded = $true
$settings | ConvertTo-Json -Depth 20 | Set-Content $file
Start-Process $exe '--autostart'
Start-Sleep 12
Check 'starts after the update' ($null -ne (App))
foreach ($page in 'looks', 'notes', 'board', 'downloads', 'focus', 'cleanup', 'disk', 'apps', 'settings') {
  Start-Process $exe "--hub $page" -Wait
  Start-Sleep 7
  Shot "6-$page"
}
Start-Process "$env:LOCALAPPDATA\NobleDesktop\uninstall.exe" '/S' -Wait
Start-Sleep 12
Check 'uninstalling ends the running app' ($null -eq (App))
Check 'program files removed' (-not (Test-Path $exe))
Check 'taskbar is visible afterwards' ([Win]::TaskbarVisible())
Check 'mouse pointer restored' ((Get-Item $cursorKey).GetValue('Arrow', '') -eq $cursorBefore)
$run = Get-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run' -ErrorAction SilentlyContinue
Check 'no autostart left' (-not ($run.PSObject.Properties.Name -contains 'NobleDesktop'))

$log = "$env:APPDATA\NobleDesktop\nobledesktop.log"
if (Test-Path $log) { Say '--- log'; Get-Content $log -Tail 60 | ForEach-Object { Say $_ } }

# Annotations stay readable in the check without downloading the artifact.
if ($env:GITHUB_ACTIONS) {
  $report = (Get-Content "$Out/report.txt" -Raw).Replace('%', '%25').Replace("`r", '').Replace("`n", '%0A')
  Write-Host "::notice title=Smoke test::$report"
}
if ($failures.Count) { Write-Host "::error title=Smoke test::$($failures -join ', ')"; exit 1 }
