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
  struct Rect { public int L, T, R, B; }
  static string Describe(IntPtr h, string where) {
    var title = new StringBuilder(200); GetWindowText(h, title, 200);
    var name = new StringBuilder(200); GetClassName(h, name, 200);
    Rect r; GetWindowRect(h, out r);
    return string.Format("{0} [{1}] '{2}' visible={3} rect={4},{5} {6}x{7} ex=0x{8:X}", where, name, title, IsWindowVisible(h), r.L, r.T, r.R - r.L, r.B - r.T, GetWindowLong(h, -20));
  }
  static bool Owns(IntPtr h, uint pid) { uint p; GetWindowThreadProcessId(h, out p); return p == pid; }
  public static List<string> Of(uint pid) {
    var list = new List<string>();
    EnumWindows((h, _) => { if (Owns(h, pid) && IsWindowVisible(h)) list.Add(Describe(h, "top")); return true; }, IntPtr.Zero);
    EnumChildWindows(FindWindow("Progman", null), (h, _) => { if (Owns(h, pid)) list.Add(Describe(h, "desktop")); return true; }, IntPtr.Zero);
    return list;
  }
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
  $image.Save("$PWD/$Out/$name.png")
  $graphics.Dispose(); $image.Dispose()
}
function App { Get-Process nobledesktop -ErrorAction SilentlyContinue | Sort-Object StartTime | Select-Object -First 1 }

$cursorKey = 'HKCU:\Control Panel\Cursors'
$cursorBefore = (Get-Item $cursorKey).GetValue('Arrow', '')

Say "Windows build $([Environment]::OSVersion.Version)"
Start-Process $Setup '/S' -Wait
$exe = "$env:LOCALAPPDATA\NobleDesktop\nobledesktop.exe"
Check 'installed' (Test-Path $exe)

Start-Process $exe '--hub'
Start-Sleep 25
$app = App
Check 'app is running' ($null -ne $app)
if ($app) {
  $windows = [Win]::Of($app.Id)
  $windows | ForEach-Object { Say "  $_" }
  Check 'hub is open' (@($windows | Where-Object { $_ -match "top .*'NobleDesktop'" }).Count -gt 0)
  Check 'wallpaper sits in the desktop' (@($windows | Where-Object { $_ -like 'desktop*' }).Count -gt 0)
}
Shot '1-hub'

foreach ($step in @(@('2-look', '--look rootshell'), @('3-palette', '--flyout palette'), @('4-clipboard', '--flyout clipboard'))) {
  Start-Process $exe $step[1] -Wait
  Start-Sleep 5
  Shot $step[0]
  Check "alive after $($step[1])" ($null -ne (App))
}

$all = Get-Process nobledesktop, msedgewebview2 -ErrorAction SilentlyContinue
Say ("memory {0:N0} MB in {1} processes" -f (($all | Measure-Object PrivateMemorySize64 -Sum).Sum / 1MB), @($all).Count)

Start-Process $exe '--quit' -Wait
Start-Sleep 6
Check 'ends on --quit' ($null -eq (App))
Check 'taskbar is visible' ([Win]::TaskbarVisible())

$uninstaller = "$env:LOCALAPPDATA\NobleDesktop\uninstall.exe"
Start-Process $uninstaller '/S' -Wait
Start-Sleep 8
Check 'program files removed' (-not (Test-Path $exe))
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
