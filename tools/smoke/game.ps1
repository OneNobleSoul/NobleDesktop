# What Windows does when somebody leaves a fullscreen game with the Windows key. Needs a window that fills the
# screen in front, and the app with the taskbar hidden.
Add-Type @'
using System; using System.Diagnostics; using System.Runtime.InteropServices; using System.Threading;
public static class Game {
  [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)] struct Mode {
    [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 32)] public string Device; public short Spec, Driver, Size, Extra; public int Fields, X, Y, Turned, Fixed;
    public short Color, Duplex, YRes, TrueType, Collate; [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 32)] public string Form; public short Log; public int Bits, Width, Height, Flags, Rate;
    public int A, B, C, D, E, F, G, H;
  }
  [DllImport("user32", CharSet = CharSet.Unicode)] static extern bool EnumDisplaySettings(string device, int index, ref Mode mode);
  [DllImport("user32", CharSet = CharSet.Unicode)] static extern int ChangeDisplaySettings(ref Mode mode, int flags);
  [DllImport("user32", EntryPoint = "ChangeDisplaySettingsW")] static extern int ResetDisplay(IntPtr mode, int flags);
  [DllImport("user32")] static extern void keybd_event(byte key, byte scan, uint flags, IntPtr extra);
  [DllImport("user32", CharSet = CharSet.Unicode)] static extern IntPtr FindWindow(string type, string title);
  [DllImport("user32")] static extern bool IsWindowVisible(IntPtr window);
  public static void Press(byte key) { keybd_event(key, 0, 0, IntPtr.Zero); Thread.Sleep(40); keybd_event(key, 0, 2, IntPtr.Zero); }
  // The way a game changes it, only for the time it runs. 0 is fine.
  public static int Resize(int width, int height) {
    var mode = new Mode(); mode.Size = (short)Marshal.SizeOf(mode); EnumDisplaySettings(null, -1, ref mode);
    mode.Width = width; mode.Height = height; mode.Fields = 0x180000;
    return ChangeDisplaySettings(ref mode, 4);
  }
  public static int Restore() { return ResetDisplay(IntPtr.Zero, 0); }
  // For how many milliseconds of this time the taskbar could be seen.
  public static long TaskbarSeen(int time) {
    var clock = Stopwatch.StartNew(); long last = 0, seen = 0;
    while (last < time) {
      Thread.Sleep(3); long now = clock.ElapsedMilliseconds;
      if (IsWindowVisible(FindWindow("Shell_TrayWnd", null))) seen += now - last;
      last = now;
    }
    return seen;
  }
}
'@
function Test-Dock { $null -ne [Win]::Dock((App).Id) }

Check 'the taskbar is hidden in a game' (-not [Win]::TaskbarVisible())
[Game]::Press(0x5B)
$seen = [Game]::TaskbarSeen(2000)
Shot '7-game-start'
Check 'the dock is there as soon as the start menu opens' (Test-Dock)
Check "the taskbar stays away meanwhile ($seen ms)" ($seen -lt 50)
[Game]::Press(0x1B)
Start-Sleep 2
Shot '7-game-back'
Check 'the dock leaves again with the start menu' (-not (Test-Dock))

# A click gives the dock the focus. It must not take that for a return to the game.
[Game]::Press(0x5B)
Start-Sleep 2
$dock = [Win]::Dock((App).Id)
if ($dock) {
  $x = [int](($dock[0] + $dock[2]) / 2); $y = $dock[3] - 40
  [Win]::MoveTo($x, $y)
  Start-Sleep 1
  [Win]::RightClick()
  Start-Sleep 2
  Shot '7-game-dock'
  Say "  $([Win]::Under($x, $y))"
}
Check 'the dock can be used after leaving a game' ($dock -and [Win]::Above((App).Id, $x, $y))
[Win]::MoveTo(200, 200)
[Win]::Click()
Start-Sleep 2
Check 'and leaves with a click into the game' (-not (Test-Dock))

# Explorer shows its taskbar whenever the resolution changes.
$changed = [Game]::Resize(800, 600)
$seen = [Game]::TaskbarSeen(3000)
Shot '7-game-small'
Check "the resolution changes ($changed)" ($changed -eq 0)
Check "the taskbar is hidden again at once ($seen ms)" ($seen -lt 400 -and -not [Win]::TaskbarVisible())
[Game]::Press(0x5B)
$null = [Game]::Restore()
$seen = [Game]::TaskbarSeen(3000)
Shot '7-game-left'
Check "also with the start menu open ($seen ms)" ($seen -lt 400 -and -not [Win]::TaskbarVisible())
Check 'and the dock is there' (Test-Dock)
[Game]::Press(0x1B)
Start-Sleep 2

# A program counts as a game by its name alone. Its time is saved when it ends.
$fake = "$env:TEMP\cs2.exe"
Copy-Item "$env:SystemRoot\System32\cmd.exe" $fake
$game = Start-Process $fake '/k' -WindowStyle Hidden -PassThru
Start-Sleep 14
Check 'the stand-in for a game runs' (-not $game.HasExited)
$game | Stop-Process -Force
$played = 0
for ($i = 0; $i -lt 30 -and $played -eq 0; $i++) {
  Start-Sleep -Milliseconds 500
  $days = Get-Content "$data\playtime.json" -Raw -ErrorAction SilentlyContinue
  if ($days) { $played = [int]($($days | ConvertFrom-Json -AsHashtable).Values | ForEach-Object { $_['cs2'] } | Select-Object -First 1) }
}
Check "the time of a game is counted ($played s)" ($played -ge 5 -and $played -le 25)
Remove-Item $fake -ErrorAction SilentlyContinue
