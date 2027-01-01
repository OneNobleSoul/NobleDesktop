# Installs the setup, drives the real app and removes it again.
# Runs in CI on Windows. Writes screenshots and a report to -Out. The checks of single features are in
# tools/smoke/<feature>.ps1 and use the functions below.
#   pwsh tools/smoke.ps1 -Setup target/release/bundle/nsis/NobleDesktop_0.1.0_x64-setup.exe -Out smoke
param(
  [Parameter(Mandatory)] [string] $Setup,
  [string] $Out = 'smoke'
)
$ErrorActionPreference = 'Stop'
New-Item -ItemType Directory -Force $Out | Out-Null
$exe = "$env:LOCALAPPDATA\NobleDesktop\nobledesktop.exe"
$data = "$env:APPDATA\NobleDesktop"
$failures = [System.Collections.Generic.List[string]]::new()
$afterUninstall = [System.Collections.Generic.List[scriptblock]]::new()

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
# Hands a command to the running app, gives it time to act and returns the exit code.
function Run([string] $arguments, [int] $seconds = 0) {
  $process = Start-Process $exe $arguments -PassThru
  # Without the handle the exit code is lost.
  $null = $process.Handle
  if ($process.WaitForExit(20000)) { $process.ExitCode } else { Say "  $arguments does not end" }
  Start-Sleep $seconds
}
function StartApp([string] $arguments = '--autostart', [int] $seconds = 12) {
  Start-Process $exe $arguments
  Start-Sleep $seconds
}
# Waits for the end by itself, only the watching process needs a moment longer.
function StopApp { Run '--quit' 2 }
function Settings { Get-Content "$data\settings.json" -Raw | ConvertFrom-Json -AsHashtable }
# Changes the settings while the app is closed, and starts it: ChangeSettings { param($s) $s.onboarded = $true }
function ChangeSettings([scriptblock] $change) {
  $null = StopApp
  $settings = Settings
  $null = & $change $settings
  $settings | ConvertTo-Json -Depth 20 | Set-Content "$data\settings.json"
  StartApp
}
# For checks of a feature that only make sense once the app is gone. They see $exe, $data and the functions,
# but no variables of the feature.
function AfterUninstall([scriptblock] $block) { $afterUninstall.Add($block) }

$cursorKey = 'HKCU:\Control Panel\Cursors'
$cursorBefore = (Get-Item $cursorKey).GetValue('Arrow', '')

Say "Windows build $([Environment]::OSVersion.Version)"
Start-Process $Setup '/S' -Wait
Check 'installed' (Test-Path $exe)

# The first start as Windows does it: only the desktop, no window in front.
StartApp '--autostart' 20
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
  $code = Run $step[1] 8
  Shot $step[0]
  Check "alive after $($step[1])" ($code -eq 0 -and $null -ne (App))
}
# Finds a file by its name, once the index had time to notice it.
$null = Run '--flyout palette' 5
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
  $tasks = Get-Content "$data\tasks.json" -Raw -ErrorAction SilentlyContinue
  Check 'a desktop widget takes text' ("$tasks" -like '*Smoke test*')
  $null = Run '--hub' 5
}
$app = App
if ($app) {
  [Win]::Of($app.Id) | ForEach-Object { Say "  $_" }
  Check 'only the hub is in Alt+Tab' ([Win]::Count($app.Id, 0, 0x80) -eq 1)
}

$all = Get-Process nobledesktop, msedgewebview2 -ErrorAction SilentlyContinue
Say ("memory {0:N0} MB in {1} processes" -f (($all | Measure-Object PrivateMemorySize64 -Sum).Sum / 1MB), @($all).Count)

$code = StopApp
Check 'ends on --quit' ($code -eq 0 -and $null -eq (App))
Check 'taskbar is visible' ([Win]::TaskbarVisible())

StartApp
Start-Process $Setup '/S' -Wait
Check 'an update ends the running app' ($null -eq (App))
Check 'an update keeps the taskbar' ([Win]::TaskbarVisible())

# As if the introduction was done, so the pages open.
ChangeSettings { param($s) $s.onboarded = $true }
Check 'starts after the update' ($null -ne (App))
foreach ($page in 'looks', 'widgets', 'notes', 'board', 'workspaces', 'downloads', 'focus', 'cleanup', 'disk', 'apps', 'blocker', 'settings', 'about') {
  $code = Run "--hub $page" 7
  Shot "6-$page"
  Check "page $page" ($code -eq 0 -and $null -ne (App))
}

# The blocker comes first: the update and the uninstall are checked with its list.
foreach ($feature in 'blocker', 'updates', 'report', 'calendar', 'workspaces', 'guests', 'screen', 'backup') {
  Say "--- $feature"
  try { & "$PSScriptRoot/smoke/$feature.ps1" } catch { Say "  $($_.ScriptStackTrace)"; Check "${feature}: $_" $false }
  if ($null -eq (App)) { StartApp }
}

Say '--- uninstall'
Check 'runs until the uninstall' ($null -ne (App))
$settingsBefore = (Get-FileHash "$data\settings.json").Hash
Start-Process "$env:LOCALAPPDATA\NobleDesktop\uninstall.exe" '/S' -Wait
Start-Sleep 12
Check 'uninstalling ends the running app' ($null -eq (App))
Check 'program files removed' (-not (Test-Path $exe))
Check 'taskbar is visible afterwards' ([Win]::TaskbarVisible())
Check 'mouse pointer restored' ((Get-Item $cursorKey).GetValue('Arrow', '') -eq $cursorBefore)
$run = Get-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run' -ErrorAction SilentlyContinue
Check 'no autostart left' (-not ($run.PSObject.Properties.Name -contains 'NobleDesktop'))
# A new installation finds everything as it was.
Check 'the settings stay' ((Get-FileHash "$data\settings.json").Hash -eq $settingsBefore)
foreach ($block in $afterUninstall) { try { & $block } catch { Check "after the uninstall: $_" $false } }

$log = "$data\nobledesktop.log"
if (Test-Path $log) { Say '--- log'; Get-Content $log -Tail 60 | ForEach-Object { Say $_ } }

# Annotations stay readable in the check without downloading the artifact.
if ($env:GITHUB_ACTIONS) {
  $report = (Get-Content "$Out/report.txt" -Raw).Replace('%', '%25').Replace("`r", '').Replace("`n", '%0A')
  Write-Host "::notice title=Smoke test::$report"
}
if ($failures.Count) { Write-Host "::error title=Smoke test::$($failures -join ', ')"; exit 1 }
