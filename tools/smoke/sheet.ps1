# A plain sheet of another program that lies under our windows, and what the checks with it need: pictures of the
# screen, the clipboard and its history, the log. For ". sheet.ps1" in the scripts of the features.
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes, System.Security.Cryptography.ProtectedData
if (-not ('Seen' -as [type])) {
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
}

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
function Keys([string] $keys, [int] $seconds = 2) { [System.Windows.Forms.SendKeys]::SendWait($keys); Start-Sleep $seconds }
function Clip { "$(Get-Clipboard -Raw)" -replace '\s+', ' ' }
function HistoryText {
  $sealed = [IO.File]::ReadAllBytes("$data\clipboard.bin")
  $plain = [System.Security.Cryptography.ProtectedData]::Unprotect($sealed, [Text.Encoding]::UTF8.GetBytes('NobleDesktop/secret/v1'), 'CurrentUser')
  [Text.Encoding]::UTF8.GetString($plain)
}
function Times([string] $text, [string] $word) { [regex]::Matches($text, $word).Count }
function LogLines { @(Get-Content "$data\nobledesktop.log" -ErrorAction SilentlyContinue) }
# The first part of our windows with this name or of this kind, by UI Automation.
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
# Over the note that begins there: 40 or 480.
function DragOver([int] $left) { [Seen]::Drag($area.X + $left - 15, $area.Y + 45, $area.X + $left + 415, $area.Y + 222) }
