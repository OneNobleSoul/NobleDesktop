# Docks on several monitors. The runner has one monitor, so this checks that it gets exactly one dock whatever is
# chosen, and that the edge of the screen and the taskbars of all monitors come back after a crash and after the end.
Add-Type @'
using System;
using System.Runtime.InteropServices;
public static class Edge {
  [StructLayout(LayoutKind.Sequential)] struct Rect { public int L, T, R, B; }
  [DllImport("user32.dll")] static extern bool SystemParametersInfo(uint action, uint value, out Rect r, uint update);
  [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr h);
  // What maximized windows get. Windows Forms remembers an old value.
  public static int[] WorkArea() { Rect r; SystemParametersInfo(0x30, 0, out r, 0); return new[] { r.L, r.T, r.R, r.B }; }
  public static bool IsVisible(long h) { return IsWindowVisible(new IntPtr(h)); }
}
'@

# Stands in for the taskbar of a second monitor. Only the name of its class counts.
function Open-SecondTaskbar {
  $job = Start-Job {
    Add-Type -AssemblyName System.Windows.Forms
    Add-Type @'
using System;
using System.Runtime.InteropServices;
public static class Bar {
  delegate IntPtr Procedure(IntPtr h, uint message, IntPtr w, IntPtr l);
  [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)] struct Class {
    public uint Style; public Procedure Call; public int Extra, WindowExtra; public IntPtr Instance, Icon, Cursor, Background; public string Menu, Name;
  }
  [DllImport("user32.dll", CharSet = CharSet.Unicode, SetLastError = true)] static extern ushort RegisterClassW(ref Class c);
  [DllImport("user32.dll", CharSet = CharSet.Unicode, SetLastError = true)] static extern IntPtr CreateWindowExW(uint ex, string c, string title, uint style, int x, int y, int w, int h, IntPtr parent, IntPtr menu, IntPtr instance, IntPtr extra);
  [DllImport("user32.dll")] static extern IntPtr DefWindowProcW(IntPtr h, uint message, IntPtr w, IntPtr l);
  // Kept, because Windows calls it as long as the window lives.
  static readonly Procedure Default = DefWindowProcW;
  // A visible popup that is in neither the taskbar nor Alt+Tab and never takes the focus.
  public static long Open() {
    var c = new Class { Call = Default, Background = new IntPtr(6), Name = "Shell_SecondaryTrayWnd" };
    if (RegisterClassW(ref c) == 0) throw new System.ComponentModel.Win32Exception();
    IntPtr h = CreateWindowExW(0x08000080, c.Name, "Smoke test", 0x90000000, 40, 40, 200, 40, IntPtr.Zero, IntPtr.Zero, IntPtr.Zero, IntPtr.Zero);
    if (h == IntPtr.Zero) throw new System.ComponentModel.Win32Exception();
    return h.ToInt64();
  }
}
'@
    [Bar]::Open()
    [System.Windows.Forms.Application]::Run()
  }
  $window = WaitFor 30 { Receive-Job $job | Select-Object -First 1 }
  @{ Job = $job; Window = [long]$window }
}
function Test-OneDock {
  $docks = @([Win]::Docks((App).Id))
  Say "  docks $(($docks | ForEach-Object { $_ -join ',' }) -join ' and ')"
  $docks.Count -eq 1
}
# Windows needs a moment to move the edge, and the watching process to notice the end of the app.
function Test-AreaIsBack {
  $null = WaitFor 15 { "$([Edge]::WorkArea())" -eq "$areaBefore" }
  Say "  work area $([Edge]::WorkArea()), before $areaBefore"
  "$([Edge]::WorkArea())" -eq "$areaBefore"
}
function Test-Taskbars([bool] $visible) {
  $null = WaitFor 15 { [Win]::TaskbarVisible() -eq $visible -and [Edge]::IsVisible($second.Window) -eq $visible }
  Say "  taskbar visible $([Win]::TaskbarVisible()), second one $([Edge]::IsVisible($second.Window)), wanted $visible"
  [Win]::TaskbarVisible() -eq $visible -and [Edge]::IsVisible($second.Window) -eq $visible
}

$dockBefore = (Settings).dock
$areaBefore = [Edge]::WorkArea()
$second = $null
try {
  ChangeSettings { param($s) $s.dock.screens = 'all'; $s.dock.reserve = $true }
  Check 'one monitor has one dock, also with a dock on every one' (Test-OneDock)
  Check 'this dock takes clicks' (Test-DockOnTop)
  $other = Open-Other $false
  $area = [Edge]::WorkArea()
  $place = [Win]::Place($other.Window)
  Say "  work area $area, before $areaBefore, maximized $place"
  Shot 'docks-reserved'
  Check 'the dock reserves its strip' ($area[3] -lt $areaBefore[3] - 40 -and $area[3] -gt $areaBefore[3] - 140)
  # A maximized window reaches a few pixels over the edge, which nobody sees.
  Check 'a maximized window ends there' ([Math]::Abs($place[3] - $area[3]) -le 16)
  Close-Other $other
  $null = StopApp
  Check 'the strip is free again after the end' (Test-AreaIsBack)

  $second = Open-SecondTaskbar
  Check 'the second taskbar is there' ($second.Window -ne 0 -and [Edge]::IsVisible($second.Window))
  ChangeSettings { param($s) $s.dock.screens = 'chosen'; $s.dock.monitors = 1, 3; $s.dock.hideTaskbar = $true }
  Check 'the main monitor has the dock until a chosen one is there' (Test-OneDock)
  Check 'the choice is kept meanwhile' ("$((Settings).dock.monitors)" -eq '1 3')
  Check 'the taskbars of all monitors are hidden' (Test-Taskbars $false)
  Shot 'docks-hidden'

  # Only the app, not the process that watches over it.
  $app = App
  Stop-Process -Id $app.Id -Force
  $null = $app.WaitForExit(5000)
  Check 'a crash brings back the taskbars of all monitors' (Test-Taskbars $true)
  Check 'and gives back the strip of the dock' (Test-AreaIsBack)
  Shot 'docks-crash'

  StartApp
  Check 'they are hidden again after the next start' (Test-Taskbars $false)
  $null = StopApp
  Check 'the end brings them back' (Test-Taskbars $true)
  Check 'and the whole work area' (Test-AreaIsBack)
}
finally {
  if ($second) { Remove-Job $second.Job -Force }
  ChangeSettings { param($s) $s.dock = $dockBefore }
}
