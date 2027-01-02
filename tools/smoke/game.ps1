# What Windows does when somebody leaves a fullscreen game with the Windows key, and what a game gets for its time.
# Needs a window that fills the screen in front, and the app with the taskbar hidden.
. "$PSScriptRoot/sheet.ps1"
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

# The frame for a part of the screen may lie on a video, but never on a game.
function Test-Selecting { @([Win]::Of((App).Id) -like '*NobleScreenText*').Count -gt 0 }
$null = Run '--screenshot' 3
Check 'a picture of a video can be taken' (Test-Selecting)
[Game]::Press(0x1B)
Start-Sleep 2
Check 'and Esc leaves it' (-not (Test-Selecting))

# A program counts as a game by its name alone. This one has a profile with a look and discreet mode.
$null = Run '--look papierwerk' 3
$own = Settings
$look = Get-Content "$PSScriptRoot/../../looks/01-nordlicht.json" -Raw | ConvertFrom-Json -AsHashtable
$kept = "$data\game-profile.json"
function Colours($appearance) { ($appearance.palette.GetEnumerator() | Sort-Object Key | ForEach-Object { "$($_.Key) $($_.Value)" }) -join ', ' }
# The file is missing for a moment while it is replaced.
function Now { try { Settings } catch { @{ appearance = @{ palette = @{} } } } }
function Test-GameLook { (Colours (Now).appearance) -eq (Colours $look.appearance) }
function Test-OwnLook {
  $now = Now
  $back = (Colours $now.appearance) -eq (Colours $own.appearance) -and $now.activeLook -eq $own.activeLook
  $left = @(Get-ChildItem "$kept*").Name
  Say "  look '$($now.activeLook)', $(Colours $now.appearance), left over: $left"
  $back -and -not $left
}
ChangeSettings { param($s) $s.games.profiles = @(@{ game = 'cs2'; lookId = 'nordlicht'; turbo = $false; trueColors = $true; discreet = $true; volumes = @() }) }
$fake = "$env:TEMP\cs2.exe"
Copy-Item "$env:SystemRoot\System32\cmd.exe" $fake
$game = Start-Process $fake '/k' -WindowStyle Hidden -PassThru
$clock = [System.Diagnostics.Stopwatch]::StartNew()
Check 'a game gets the look of its profile' ([bool] (WaitFor 30 { Test-GameLook }))
Check 'the stand-in for a game runs' (-not $game.HasExited)
$now = Now
Say "  look '$($now.activeLook)', $(Colours $now.appearance)"
Check 'the settings name no look meanwhile' ($null -eq $now.activeLook)
foreach ($part in 'dock', 'cursor') { Check "the $part stays as it was" (($now.appearance[$part] | ConvertTo-Json -Depth 20) -eq ($own.appearance[$part] | ConvertTo-Json -Depth 20)) }
Check 'the look from before is in a file' (Test-Path $kept)
Check 'discreet mode is on for the game' ([bool] (WaitFor 10 { AllMissing }) -and -not $now.discreet.enabled)
foreach ($tool in '--screenshot', '--copy-text') {
  $lines = (LogLines).Count
  $code = Run $tool 3
  $news = @(LogLines | Select-Object -Skip $lines)
  Say "  $news"
  Check "$tool opens nothing over a game" ($code -eq 0 -and -not (Test-Selecting) -and $news -like '*a game fills the screen*')
}
# Its time is saved when it ends.
$game | Stop-Process -Force
$lasted = [int] $clock.Elapsed.TotalSeconds
Check 'the own look comes back after the game' ([bool] (WaitFor 20 { Test-OwnLook }))
Check 'and our windows are in captures again' ([bool] (WaitFor 10 { [Seen]::Other(@((App).Id), 0).Count -eq 0 }))
$played = 0
for ($i = 0; $i -lt 30 -and $played -eq 0; $i++) {
  Start-Sleep -Milliseconds 500
  $days = Get-Content "$data\playtime.json" -Raw -ErrorAction SilentlyContinue
  if ($days) { $played = [int]($($days | ConvertFrom-Json -AsHashtable).Values | ForEach-Object { $_['cs2'] } | Select-Object -First 1) }
}
Check "the time of a game is counted ($played of $lasted s)" ($played -ge $lasted - 9 -and $played -le $lasted + 11)

# The app crashes during the game. The next start finds the file.
$game = Start-Process $fake '/k' -WindowStyle Hidden -PassThru
Check 'the next game gets the look as well' ([bool] (WaitFor 30 { Test-GameLook }))
$app = App
Stop-Process -Id $app.Id -Force
$null = $app.WaitForExit(5000)
$game | Stop-Process -Force
Start-Sleep 3
Check 'after a crash the look from before is still in its file' (Test-Path $kept)
StartApp
Check 'the next start brings the own look back' (Test-OwnLook)
Remove-Item $fake, $file -ErrorAction SilentlyContinue
