# Discreet mode and copying text from the screen. A plain sheet of another program lies under our windows, so
# every other colour on a picture of it is a window of ours that should be missing.
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes, System.Security.Cryptography.ProtectedData
Add-Type @'
using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Runtime.InteropServices;
using System.Text;
public static class Seen {
  delegate bool Callback(IntPtr h, IntPtr p);
  [StructLayout(LayoutKind.Sequential)] struct Rect { public int L, T, R, B; }
  [StructLayout(LayoutKind.Sequential)] struct Header { public int Size, W, H; public short Planes, Bits; public int Compression, Image, X, Y, Used, Important; }
  [DllImport("user32.dll")] static extern bool EnumWindows(Callback c, IntPtr p);
  [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
  [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr h, out Rect r);
  [DllImport("user32.dll")] static extern bool GetWindowDisplayAffinity(IntPtr h, out uint affinity);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetClassName(IntPtr h, StringBuilder s, int n);
  [DllImport("dwmapi.dll")] static extern int DwmGetWindowAttribute(IntPtr h, int attribute, out int value, int size);
  [DllImport("user32.dll")] static extern IntPtr GetDC(IntPtr h);
  [DllImport("user32.dll")] static extern int ReleaseDC(IntPtr h, IntPtr dc);
  [DllImport("gdi32.dll")] static extern IntPtr CreateCompatibleDC(IntPtr dc);
  [DllImport("gdi32.dll")] static extern IntPtr CreateDIBSection(IntPtr dc, ref Header header, uint usage, out IntPtr bits, IntPtr section, uint offset);
  [DllImport("gdi32.dll")] static extern IntPtr SelectObject(IntPtr dc, IntPtr o);
  [DllImport("gdi32.dll")] static extern bool DeleteObject(IntPtr o);
  [DllImport("gdi32.dll")] static extern bool DeleteDC(IntPtr dc);
  [DllImport("gdi32.dll")] static extern bool BitBlt(IntPtr to, int x, int y, int w, int h, IntPtr from, int sx, int sy, uint rop);
  [DllImport("user32.dll")] static extern bool SetCursorPos(int x, int y);
  [DllImport("user32.dll")] static extern void mouse_event(uint flags, uint x, uint y, uint data, IntPtr extra);

  // Event loops of Tauri. They count as visible, but are layered windows without content, so nobody ever sees them.
  static readonly string[] Empty = { "io.github.onenoblesoul.nobledesktop-sic", "Tao Thread Event Target" };

  // Visible windows of these processes whose state is not the wanted one: 0x11 is missing in captures, 0 is not.
  public static List<string> Other(int[] pids, uint wanted) {
    var list = new List<string>();
    EnumWindows((h, _) => {
      uint pid, affinity; Rect r; int cloaked;
      GetWindowThreadProcessId(h, out pid);
      if (Array.IndexOf(pids, (int)pid) < 0 || !IsWindowVisible(h)) return true;
      GetWindowRect(h, out r);
      if (r.R <= r.L || r.B <= r.T) return true;
      if (DwmGetWindowAttribute(h, 14, out cloaked, 4) == 0 && cloaked != 0) return true;
      if (GetWindowDisplayAffinity(h, out affinity) && affinity == wanted) return true;
      var name = new StringBuilder(200); GetClassName(h, name, 200);
      if (Array.IndexOf(Empty, name.ToString()) >= 0) return true;
      list.Add(string.Format("[{0}] affinity=0x{1:X} {2},{3} {4}x{5}", name, affinity, r.L, r.T, r.R - r.L, r.B - r.T));
      return true;
    }, IntPtr.Zero);
    return list;
  }

  // Takes pictures of an area for some time. Returns how many there were, on how many something else than the
  // colour was, and the most places with it. Leaves out the places covered by other programs: left, top, right
  // and bottom of each.
  public static int[] Watch(int x, int y, int w, int h, int colour, int milliseconds, int[] covered) {
    var skip = new bool[w * h];
    for (int c = 0; c < covered.Length; c += 4)
      for (int row = Math.Max(0, covered[c + 1] - y); row < Math.Min(h, covered[c + 3] - y); row++)
        for (int i = Math.Max(0, covered[c] - x); i < Math.Min(w, covered[c + 2] - x); i++) skip[row * w + i] = true;
    var header = new Header { Size = 40, W = w, H = -h, Planes = 1, Bits = 32 };
    IntPtr screen = GetDC(IntPtr.Zero), memory = CreateCompatibleDC(screen), bits;
    IntPtr bitmap = CreateDIBSection(screen, ref header, 0, out bits, IntPtr.Zero, 0), before = SelectObject(memory, bitmap);
    var pixels = new int[w * h];
    int pictures = 0, bad = 0, most = 0;
    var clock = Stopwatch.StartNew();
    do {
      if (!BitBlt(memory, 0, 0, w, h, screen, x, y, 0x40CC0020)) continue;
      Marshal.Copy(bits, pixels, 0, pixels.Length);
      int other = 0;
      for (int row = 0; row < h; row += 4) for (int i = row * w; i < (row + 1) * w; i += 4) if ((pixels[i] & 0xFFFFFF) != colour && !skip[i]) other++;
      pictures++;
      if (other > 0) bad++;
      most = Math.Max(most, other);
    } while (clock.ElapsedMilliseconds < milliseconds);
    SelectObject(memory, before); DeleteObject(bitmap); DeleteDC(memory); ReleaseDC(IntPtr.Zero, screen);
    return new[] { pictures, bad, most };
  }

  static void Move(int x, int y) { SetCursorPos(x, y); mouse_event(1, 0, 0, 0, IntPtr.Zero); System.Threading.Thread.Sleep(40); }
  public static void Drag(int x, int y, int toX, int toY) {
    Move(x, y);
    mouse_event(2, 0, 0, 0, IntPtr.Zero);
    for (int i = 1; i <= 8; i++) Move(x + (toX - x) * i / 8, y + (toY - y) * i / 8);
    mouse_event(4, 0, 0, 0, IntPtr.Zero);
  }
}
'@

$area = [System.Windows.Forms.Screen]::PrimaryScreen.WorkingArea
$colour = 0xC83C8C
$file = "$env:TEMP\noble-sheet.ps1"
# Two notes at the top of the sheet. The rest has one colour.
@'
Add-Type -AssemblyName System.Drawing, System.Windows.Forms
$area = [System.Windows.Forms.Screen]::PrimaryScreen.WorkingArea
$form = [System.Windows.Forms.Form]@{ FormBorderStyle = 'None'; StartPosition = 'Manual'; Bounds = $area; BackColor = [System.Drawing.Color]::FromArgb(0xC8, 0x3C, 0x8C) }
foreach ($note in @(40, "Invoice 4711`nTea 450`nMilk 120"), @(480, 'otpauth://totp/Smoke')) {
  $form.Controls.Add([System.Windows.Forms.Label]@{
    Left = $note[0]; Top = 60; Width = 400; Height = 150; BackColor = 'White'; ForeColor = 'Black'; Padding = 14
    Font = [System.Drawing.Font]::new('Segoe UI', 20); Text = $note[1]
  })
}
# In front of everything that does not stay on top, whoever has the focus.
$form.Add_Shown({ $form.TopMost = $true; $form.TopMost = $false; $form.Activate() })
[System.Windows.Forms.Application]::Run($form)
'@ | Set-Content $file

function OpenSheet {
  $shell.MinimizeAll()
  Start-Sleep 2
  $script:sheet = Start-Process pwsh "-NoProfile -WindowStyle Hidden -File `"$file`"" -PassThru
  Start-Sleep 6
  # A message of Windows itself stays in front of the sheet.
  $script:covered = @(foreach ($dialog in [Win]::Dialogs((App).Id)) { Say "  $([Win]::Describe($dialog, 'covers the sheet'))"; [Win]::Place($dialog) })
}
function CloseSheet { $script:sheet | Stop-Process -Force -ErrorAction SilentlyContinue; Start-Sleep 1 }
# Starts a command and takes pictures of the sheet below its notes at once.
function Watch([string] $arguments, [int] $seconds) {
  if ($arguments) { Start-Process $exe $arguments }
  $result = [Seen]::Watch($area.X, $area.Y + 230, $area.Width, $area.Height - 230, $colour, 1000 * $seconds, $script:covered)
  Say "  '$arguments': $($result[0]) pictures, $($result[1]) with something else, at most $($result[2]) places"
  $result
}
function IsClean([int[]] $result) { $result[0] -gt 0 -and $result[1] -eq 0 }
function AllMissing {
  $others = [Seen]::Other(@((App).Id), 0x11)
  $others | ForEach-Object { Say "  still there: $_" }
  $others.Count -eq 0
}
function Clip { "$(Get-Clipboard -Raw)" -replace '\s+', ' ' }
function HistoryText {
  $sealed = [IO.File]::ReadAllBytes("$data\clipboard.bin")
  $plain = [System.Security.Cryptography.ProtectedData]::Unprotect($sealed, [Text.Encoding]::UTF8.GetBytes('NobleDesktop/secret/v1'), 'CurrentUser')
  [Text.Encoding]::UTF8.GetString($plain)
}
function Times([string] $text, [string] $word) { [regex]::Matches($text, $word).Count }
function LogLines { @(Get-Content "$data\nobledesktop.log" -ErrorAction SilentlyContinue) }

# Colours of the desktop beside its icons and widgets, in 8 by 8 fields. Our wallpaper moves only a little.
function Scene {
  $shell.MinimizeAll()
  Start-Sleep 3
  $large = [System.Drawing.Bitmap]::new(440, 410)
  $small = [System.Drawing.Bitmap]::new(8, 8)
  $graphics = [System.Drawing.Graphics]::FromImage($large)
  $graphics.CopyFromScreen(560, 150, 0, 0, $large.Size)
  $graphics.Dispose()
  $graphics = [System.Drawing.Graphics]::FromImage($small)
  $graphics.InterpolationMode = 'HighQualityBicubic'
  $graphics.DrawImage($large, 0, 0, 8, 8)
  $graphics.Dispose()
  foreach ($y in 0..7) { foreach ($x in 0..7) { $small.GetPixel($x, $y) } }
}
function Distance($one, $other) {
  $all = foreach ($i in 0..63) { [Math]::Abs($one[$i].R - $other[$i].R) + [Math]::Abs($one[$i].G - $other[$i].G) + [Math]::Abs($one[$i].B - $other[$i].B) }
  ($all | Measure-Object -Average).Average
}
$scene = Scene

# Without the mode the same pictures show our windows, so they would show a mistake as well.
OpenSheet
$null = Run '--hub settings' 6
Shot 'screen-off'
Check 'without the mode our windows are on a picture' ((Watch '' 1)[1] -gt 0)

$code = Run '--discreet on' 4
Shot 'screen-on'
Check 'discreet mode switches on' ($code -eq 0 -and (Settings).discreet.enabled)
Check 'every window is missing in captures' (AllMissing)
Check 'nothing of ours is on a picture' (IsClean (Watch '' 2))

# Opening is the moment in which a window could be seen.
$shell.MinimizeAll()
CloseSheet
OpenSheet
Check 'the hub is never seen while it opens' (IsClean (Watch '--hub looks' 7))
Check 'the hub is open' ([Win]::Count((App).Id, 0, 0x80) -eq 1)
foreach ($panel in 'clipboard', 'quick', 'text') { Check "the panel $panel is never seen while it opens" (IsClean (Watch "--flyout $panel" 5)) }
Check 'a new window is missing in captures as well' (AllMissing)

# Windows draws lists and tooltips in windows of their own, which would be seen.
$null = Run '--hub capture' 5
$automation = [System.Windows.Automation.AutomationElement]
function FindPart([System.Windows.Automation.AutomationProperty] $property, $value) {
  $ours = [System.Windows.Automation.PropertyCondition]::new($automation::ProcessIdProperty, (App).Id)
  foreach ($try in 1..15) {
    foreach ($window in $automation::RootElement.FindAll('Children', $ours)) {
      $found = $window.FindFirst('Descendants', [System.Windows.Automation.PropertyCondition]::new($property, $value))
      if ($found -and -not $found.Current.BoundingRectangle.IsEmpty) { return $found }
    }
    Start-Sleep 1
  }
}
function ClickOn($element) {
  $box = $element.Current.BoundingRectangle
  [Win]::MoveTo([int]($box.X + $box.Width / 2), [int]($box.Y + $box.Height / 2))
  Start-Sleep 1
  [Win]::Click()
  Start-Sleep 2
}
$tab = FindPart $automation::NameProperty 'Text from the screen'
if (-not $tab) { $tab = FindPart $automation::NameProperty 'Text vom Bildschirm' }
if ($tab) { ClickOn $tab }
$list = FindPart $automation::ControlTypeProperty ([System.Windows.Automation.ControlType]::ComboBox)
if ($list) {
  ClickOn $list
  $views = @(Get-Process msedgewebview2 -ErrorAction SilentlyContinue).Id
  $popups = [Seen]::Other($views, 0x11)
  $popups | ForEach-Object { Say "  popup: $_" }
  Check 'a list of choices opens inside of the window' ($popups.Count -eq 0 -and (IsClean (Watch '' 1)))
  [System.Windows.Forms.SendKeys]::SendWait('{ESC}')
} else { Say '  no list of choices to open' }

# The mode outlives the app and Explorer.
$null = StopApp
Check 'nothing is seen while the app starts' (IsClean (Watch '--autostart' 15))
Check 'the mode is still on after a start' (AllMissing)
Get-Process explorer | Stop-Process -Force
Start-Sleep 15
if (-not (Get-Process explorer -ErrorAction SilentlyContinue)) { Start-Process explorer; Start-Sleep 10 }
Check 'the mode outlives Explorer' ($null -ne (App) -and (AllMissing))
CloseSheet
# Explorer took the wallpaper along, and the new one is not ready for it at once.
foreach ($try in 1..10) {
  $distance = Distance $scene (Scene)
  Say "  the desktop differs by $([int] $distance)"
  if ($distance -lt 60) { break }
  [Win]::Layers() | ForEach-Object { Say "  $_" }
  Start-Sleep 3
}
Shot 'screen-explorer'
Check 'the wallpaper comes back after Explorer' ($distance -lt 60)

# The selection is never on a picture, with the mode or without it.
function DragOver([int] $left) { [Seen]::Drag($area.X + $left - 15, $area.Y + 45, $area.X + $left + 415, $area.Y + 222) }
foreach ($mode in 'on', 'off') {
  $null = Run "--discreet $mode" 3
  OpenSheet
  Set-Clipboard 'untouched'
  $before = (LogLines).Count
  $watched = Watch '--copy-text' 4
  $news = (LogLines) | Select-Object -Skip $before
  if (@($news | Where-Object { $_ -like '*no language for text recognition*' }).Count) {
    Say '  no language for text recognition here'
    Check 'a language is found where one is installed' ($env:NOBLE_OCR -ne '1')
    Check 'without a language nothing is copied' ((Clip) -eq 'untouched')
    CloseSheet
    continue
  }
  # Without the mode other windows of ours may lie on the sheet.
  if ($mode -eq 'on') { Check 'the selection is on no picture' (IsClean $watched) }
  [System.Windows.Forms.SendKeys]::SendWait('{ESC}')
  Start-Sleep 2
  Check "Esc copies nothing, mode $mode" ((Clip) -eq 'untouched')

  $null = Run '--copy-text' 3
  DragOver 40
  Start-Sleep 5
  Shot "screen-copied-$mode"
  Say "  read: $(Clip)"
  Check "the text in the frame is copied, mode $mode" ((Clip) -like '*Invoice 4711*' -and (Clip) -like '*450*')
  CloseSheet
}
if ((Clip) -like '*Invoice*') {
  $null = Run '--flyout text' 4
  Shot 'screen-panel'
  [System.Windows.Forms.SendKeys]::SendWait('{ESC}')
  Check 'the history has the text once' ((Times (HistoryText) 'Invoice') -eq 1)
  OpenSheet
  $null = Run '--copy-text' 3
  DragOver 480
  Start-Sleep 5
  Shot 'screen-secret'
  Check 'a secret is copied' ((Clip) -like '*otpauth*')
  Check 'a secret is not in the history' ((Times (HistoryText) 'otpauth') -eq 0)
  CloseSheet
}

$null = Run '--hub settings' 5
Check 'the mode is off again' (-not (Settings).discreet.enabled)
$left = [Seen]::Other(@((App).Id), 0)
$left | ForEach-Object { Say "  still missing in captures: $_" }
Check 'every window is in captures again' ($left.Count -eq 0)

$private = @('Invoice', '4711', 'otpauth', $env:USERNAME) | Where-Object { ((LogLines) -join "`n").Contains($_, [StringComparison]::OrdinalIgnoreCase) }
Say "  found in the log: $private"
Check 'the log names no text from the screen' (-not $private)
Set-Clipboard 'smoke'
Remove-Item $file -ErrorAction SilentlyContinue
