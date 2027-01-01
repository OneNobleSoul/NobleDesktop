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
Step 'start' { }
Step 'hidden' { [P]::Autohide($true); [P]::Show($false) }
foreach ($minimize in $false, $true) {
  foreach ($fight in $false, $true) {
    $tag = "$(if ($minimize) { 'voll' } else { 'rahmenlos' })-$(if ($fight) { 'kampf' } else { 'frei' })"
    [P]::Show($false); [P]::Fight = $fight; [P]::Fights = 0
    $game = Game $minimize
    Step "$tag-spiel" { } 300
    Step "$tag-win" { [P]::Key(0x5B) }
    Step "$tag-esc" { [P]::Key(0x1B) } 1500
    if (-not $fight) { Step "$tag-hide" { [P]::Show($false) } 800; Step "$tag-win2" { [P]::Key(0x5B) } 800; Step "$tag-hide-offen" { [P]::Show($false) } 1500; Step "$tag-zu" { [P]::Key(0x1B) } 800 }
    Step "$tag-alttab" { [P]::Key(0x12, 0x09) } 1200
    Write-Host "fights $([P]::Fights)"
    Stop-Process -Id $game.Id -Force; Start-Sleep 1
  }
}
[P]::Fight = $false
[P]::Show($false)
Step 'alpha' { [P]::Alpha($true) } 600
Step 'alpha-win' { [P]::Key(0x5B) }
Step 'alpha-esc' { [P]::Key(0x1B) } 900
[P]::Fight = $true
Step 'alpha-kampf-win' { [P]::Key(0x5B) }
Step 'alpha-kampf-esc' { [P]::Key(0x1B) } 900
Step 'schnell' { foreach ($i in 1..6) { [P]::Key(0x5B); Start-Sleep -Milliseconds 250 } }
[P]::Fight = $false
Step 'zurueck' { [P]::Alpha($false); [P]::Show($true); [P]::Autohide($false) }
