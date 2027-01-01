# Beobachtet, was Windows mit einer versteckten Taskleiste macht, wenn die Windows-Taste in einem Spiel gedrückt wird.
param([string] $Out = 'probe')
$ErrorActionPreference = 'Stop'
New-Item -ItemType Directory -Force $Out | Out-Null
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
Add-Type @'
using System; using System.Collections.Generic; using System.Diagnostics; using System.Runtime.InteropServices; using System.Text; using System.Threading;
public static class P {
  [StructLayout(LayoutKind.Sequential)] public struct RECT { public int L, T, R, B; }
  [StructLayout(LayoutKind.Sequential)] public struct ABD { public int cb; public IntPtr h; public uint msg, edge; public RECT rc; public IntPtr l; }
  [StructLayout(LayoutKind.Sequential)] public struct MSG { public IntPtr h; public uint m; public IntPtr w, l; public uint t; public int x, y; }
  delegate void Ev(IntPtr hook, uint ev, IntPtr h, int obj, int child, uint thread, uint time);
  [DllImport("user32")] static extern IntPtr SetWinEventHook(uint a, uint b, IntPtr m, Ev f, uint p, uint t, uint flags);
  [DllImport("user32")] static extern int GetMessage(out MSG m, IntPtr h, uint a, uint b);
  [DllImport("user32", CharSet = CharSet.Unicode)] static extern IntPtr FindWindow(string c, string n);
  [DllImport("user32")] static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32")] static extern bool IsIconic(IntPtr h);
  [DllImport("user32")] static extern bool GetWindowRect(IntPtr h, out RECT r);
  [DllImport("user32")] static extern IntPtr GetForegroundWindow();
  [DllImport("user32", CharSet = CharSet.Unicode)] static extern int GetClassName(IntPtr h, StringBuilder s, int n);
  [DllImport("user32")] static extern uint GetWindowThreadProcessId(IntPtr h, out uint p);
  [DllImport("user32")] static extern bool ShowWindowAsync(IntPtr h, int how);
  [DllImport("user32")] static extern int GetWindowLong(IntPtr h, int i);
  [DllImport("user32")] static extern int SetWindowLong(IntPtr h, int i, int v);
  [DllImport("user32")] static extern bool SetLayeredWindowAttributes(IntPtr h, uint key, byte a, uint f);
  [DllImport("user32")] static extern void keybd_event(byte vk, byte scan, uint flags, IntPtr extra);
  [DllImport("user32")] static extern bool SetProcessDPIAware();
  [DllImport("dwmapi")] static extern int DwmGetWindowAttribute(IntPtr h, int a, out int v, int n);
  [DllImport("shell32")] static extern IntPtr SHAppBarMessage(uint m, ref ABD d);
  static readonly Stopwatch clock = Stopwatch.StartNew();
  static readonly List<string> log = new List<string>();
  public static volatile bool Fight; public static int Fights;
  static Ev keep;
  static void Note(string s) { lock (log) log.Add(string.Format("{0,7:0.0} {1}", clock.Elapsed.TotalMilliseconds, s)); }
  public static string[] Take() { lock (log) { var a = log.ToArray(); log.Clear(); return a; } }
  public static void Say(string s) { Note("--- " + s); }
  static string Name(IntPtr h) {
    var s = new StringBuilder(200); GetClassName(h, s, 200); uint p; GetWindowThreadProcessId(h, out p);
    string n = "?"; try { n = Process.GetProcessById((int)p).ProcessName; } catch {}
    return s + "/" + n;
  }
  static IntPtr Bar { get { return FindWindow("Shell_TrayWnd", null); } }
  static string State() {
    IntPtr b = Bar, f = GetForegroundWindow(); RECT r; GetWindowRect(b, out r); int c = 0; DwmGetWindowAttribute(b, 14, out c, 4);
    return string.Format("bar visible={0} cloaked={1} top={2} bottom={3} ex={4:x} front={5} min={6}", IsWindowVisible(b), c, r.T, r.B, GetWindowLong(b, -20), Name(f), IsIconic(f));
  }
  public static void Watch() {
    SetProcessDPIAware();
    new Thread(() => { string last = ""; while (true) { try { var s = State(); if (s != last) { last = s; Note(s); } } catch (Exception e) { Note(e.Message); } Thread.Sleep(4); } }) { IsBackground = true }.Start();
    new Thread(() => {
      keep = (hook, ev, h, obj, child, t, time) => {
        if (obj != 0) return;
        if (ev == 3) { Note("event foreground " + Name(h)); return; }
        if (h != Bar) return;
        Note("event " + (ev == 0x8002 ? "show" : ev == 0x8003 ? "hide" : ev.ToString("x")));
        if (ev == 0x8002 && Fight) { Fights++; ShowWindowAsync(h, 0); }
      };
      SetWinEventHook(3, 3, IntPtr.Zero, keep, 0, 0, 0);
      SetWinEventHook(0x8002, 0x8003, IntPtr.Zero, keep, 0, 0, 0);
      MSG m; while (GetMessage(out m, IntPtr.Zero, 0, 0) > 0) { }
    }) { IsBackground = true }.Start();
  }
  [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)] struct DM {
    [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 32)] public string name; public short spec, driver, size, extra; public int fields, x, y, orient, fixedOut;
    public short color, duplex, yres, tt, collate; [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 32)] public string form; public short log; public int bpp, w, h, flags, freq;
    public int a, b, c, d, e, f, g, i;
  }
  [DllImport("user32", CharSet = CharSet.Unicode)] static extern bool EnumDisplaySettings(string d, int n, ref DM m);
  [DllImport("user32", CharSet = CharSet.Unicode)] static extern int ChangeDisplaySettings(ref DM m, int flags);
  [DllImport("user32", EntryPoint = "ChangeDisplaySettingsW")] static extern int ResetDisplay(IntPtr m, int flags);
  public static void Modes() {
    var m = new DM(); m.size = (short)Marshal.SizeOf(m); var all = new HashSet<string>();
    for (int n = 0; EnumDisplaySettings(null, n, ref m); n++) all.Add(m.w + "x" + m.h); Note("modes " + string.Join(" ", all));
  }
  public static void Resize(int w, int h) {
    var m = new DM(); m.size = (short)Marshal.SizeOf(m); EnumDisplaySettings(null, -1, ref m); m.w = w; m.h = h; m.fields = 0x180000;
    Note("resize " + w + "x" + h + " -> " + ChangeDisplaySettings(ref m, 4));
  }
  public static void Back() { Note("back -> " + ResetDisplay(IntPtr.Zero, 0)); }
  [StructLayout(LayoutKind.Sequential)] struct FL { public int cb; public IntPtr h; public int flags, count, time; }
  [DllImport("user32")] static extern bool FlashWindowEx(ref FL f);
  public static void Flash(IntPtr h) { var f = new FL(); f.cb = Marshal.SizeOf(f); f.h = h; f.flags = 3 | 12; f.count = 5; FlashWindowEx(ref f); Note("flash"); }
  public static IntPtr Find(string title) { return FindWindow(null, title); }
  public static void Autohide(bool on) { var d = new ABD(); d.cb = Marshal.SizeOf(d); d.h = Bar; d.l = (IntPtr)(on ? 1 : 2); SHAppBarMessage(10, ref d); }
  public static void Show(bool on) { ShowWindowAsync(Bar, on ? 8 : 0); }
  public static void Alpha(bool clear) {
    IntPtr b = Bar; int ex = GetWindowLong(b, -20);
    if (clear) { SetWindowLong(b, -20, ex | 0x80000); Note("alpha " + SetLayeredWindowAttributes(b, 0, 0, 2)); }
    else { SetLayeredWindowAttributes(b, 0, 255, 2); SetWindowLong(b, -20, ex & ~0x80000); }
  }
  public static void Key(params int[] keys) {
    foreach (var k in keys) keybd_event((byte)k, 0, 0, IntPtr.Zero);
    Thread.Sleep(40);
    for (int i = keys.Length - 1; i >= 0; i--) keybd_event((byte)keys[i], 0, 2, IntPtr.Zero);
  }
}
'@
function Shot([string] $name) {
  $area = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
  $image = New-Object System.Drawing.Bitmap $area.Width, $area.Height
  $graphics = [System.Drawing.Graphics]::FromImage($image)
  $graphics.CopyFromScreen($area.Location, [System.Drawing.Point]::Empty, $area.Size)
  $image.Save("$PWD/$Out/$name.jpg", [System.Drawing.Imaging.ImageFormat]::Jpeg)
  $graphics.Dispose(); $image.Dispose()
}
function Step([string] $name, [scriptblock] $do, [int] $ms = 2500) {
  [P]::Say($name); & $do; Start-Sleep -Milliseconds 350; Shot "$name-a"; Start-Sleep -Milliseconds $ms; Shot "$name-b"
  [P]::Take() | ForEach-Object { Write-Host $_ }
}
# $minimize wie ein Spiel im echten Vollbild, sonst wie eines im Fenster ohne Rahmen.
function Game([bool] $minimize) {
  Set-Content "$PWD/$Out/game.ps1" @'
param([switch] $Leave)
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
$form = New-Object System.Windows.Forms.Form
$form.Text = 'Spiel'; $form.FormBorderStyle = 'None'; $form.StartPosition = 'Manual'
$form.BackColor = [System.Drawing.Color]::DarkGreen
$form.Bounds = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
$form.Add_Shown({ $this.TopMost = $true; $this.TopMost = $false; $this.Activate() })
if ($Leave) { $form.Add_Deactivate({ $this.WindowState = 'Minimized' }) }
[System.Windows.Forms.Application]::Run($form)
'@
  $process = Start-Process pwsh "-NoProfile -WindowStyle Hidden -File `"$PWD/$Out/game.ps1`" $(if ($minimize) { '-Leave' })" -PassThru
  Start-Sleep 5
  $process
}
Write-Host ([Environment]::OSVersion.VersionString)
(New-Object -ComObject Shell.Application).MinimizeAll(); Start-Sleep 2
[P]::Watch(); Start-Sleep 1
Step 'start' { [P]::Modes() } 500
Step 'hide1' { [P]::Autohide($true); [P]::Show($false) } 1500
Step 'hide2' { [P]::Show($false) } 800
Step 'hide3' { [P]::Autohide($true); [P]::Show($false) } 1500
Step 'hide4' { [P]::Show($false) } 800
# Die Leiste ist wieder da, während das Startmenü aufgeht, und wird dann versteckt.
Step 'sichtbar' { [P]::Show($true) } 800
Step 'sichtbar-win' { [P]::Key(0x5B) } 1000
Step 'sichtbar-versteckt' { [P]::Autohide($true); [P]::Show($false) } 1500
Step 'sichtbar-zu' { [P]::Key(0x1B) } 1000
Step 'hide5' { [P]::Show($false) } 800
$game = Game $false
[P]::Flash([P]::Find('Spiel'))
Step 'klein' { [P]::Resize(800, 600) } 2500
Step 'klein-hide' { [P]::Show($false) } 800
Step 'gross' { [P]::Back() } 2500
Step 'gross-hide' { [P]::Show($false) } 800
# So verlässt ein Spiel im echten Vollbild den Bildschirm: Windows-Taste, Auflösung zurück, minimiert.
Step 'spiel-klein' { [P]::Resize(800, 600) } 1500
[P]::Show($false); Start-Sleep 1
Step 'spiel-win' { [P]::Key(0x5B); [P]::Back() } 2500
Step 'spiel-zu' { [P]::Key(0x1B) } 800
[P]::Show($false); Start-Sleep 1
[P]::Fight = $true; [P]::Fights = 0
Step 'kampf-klein' { [P]::Resize(800, 600) } 1500
Step 'kampf-win' { [P]::Key(0x5B); [P]::Back() } 2500
Step 'kampf-zu' { [P]::Key(0x1B) } 800
Write-Host "fights $([P]::Fights)"
Step 'blinken' { Stop-Process -Id $game.Id -Force; $null = Start-Process notepad; Start-Sleep 2; $h = (Get-Process notepad | Select-Object -First 1).MainWindowHandle; (New-Object -ComObject Shell.Application).MinimizeAll(); Start-Sleep 1; [P]::Flash($h) } 2000
[P]::Fight = $false
Step 'blinken-frei' { [P]::Flash((Get-Process notepad | Select-Object -First 1).MainWindowHandle) } 2000
Step 'zurueck' { [P]::Show($true); [P]::Autohide($false) } 800
