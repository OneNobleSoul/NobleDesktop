# Widgets from other people: nothing reaches the network, loops and floods are stopped.
# The test of the app with the same page (src-tauri/src/guests/probe.rs) shows that it does get through without
# our header. Here the page runs on the real desk.
$widgets = "$data\widgets"
$tools = Split-Path $PSScriptRoot

Add-Type @'
using System;
using System.Collections.Generic;
using System.Net;
using System.Net.Sockets;
using System.Text;
using System.Threading;
// Notes whatever arrives at one port by TCP or UDP.
public class Ear {
  public readonly int Port;
  readonly List<string> heard = new List<string>();
  public Ear() {
    TcpListener streams; UdpClient packets;
    for (;;) {
      streams = new TcpListener(IPAddress.Any, 0); streams.Start();
      Port = ((IPEndPoint)streams.LocalEndpoint).Port;
      // The port is free for TCP, for UDP it may be taken.
      try { packets = new UdpClient(Port); break; } catch (SocketException) { streams.Stop(); }
    }
    Run(() => { var stream = streams.AcceptTcpClient(); Run(() => Note("tcp", Start(stream)), false); }, true);
    Run(() => { var from = new IPEndPoint(IPAddress.Any, 0); Note("udp", packets.Receive(ref from)); }, true);
  }
  static byte[] Start(TcpClient stream) {
    var start = new byte[60]; int length = 0;
    stream.ReceiveTimeout = 500;
    try { length = stream.GetStream().Read(start, 0, 60); } catch (Exception) { }
    stream.Close();
    return start.AsSpan(0, length).ToArray();
  }
  static void Run(Action act, bool again) {
    new Thread(() => { do { try { act(); } catch (Exception) { Thread.Sleep(50); } } while (again); }) { IsBackground = true }.Start();
  }
  void Note(string kind, byte[] content) {
    var text = new StringBuilder(kind + " ");
    foreach (byte b in content) { if (b < 32 && text.Length > 20) break; text.Append(b < 32 || b > 126 ? '.' : (char)b); }
    lock (heard) heard.Add(text.ToString());
  }
  public string[] Heard() { lock (heard) return heard.ToArray(); }
  public void Forget() { lock (heard) heard.Clear(); }
  // Address of this PC in its network. Nothing is sent for that.
  public static string Address() {
    using (var socket = new Socket(AddressFamily.InterNetwork, SocketType.Dgram, ProtocolType.Udp)) {
      socket.Connect("192.0.2.1", 9);
      return ((IPEndPoint)socket.LocalEndPoint).Address.ToString();
    }
  }
}
'@

# Waits until the block returns something and returns that.
function WaitFor([int] $seconds, [scriptblock] $block) {
  $end = (Get-Date).AddSeconds($seconds)
  while ((Get-Date) -lt $end) {
    $found = & $block
    if ($found) { return $found }
    Start-Sleep -Milliseconds 500
  }
}
# An ear for both kinds that has shown that it hears.
function TestedEar {
  $ear = [Ear]::new()
  [System.Net.Sockets.TcpClient]::new($address, $ear.Port).Close()
  $null = [System.Net.Sockets.UdpClient]::new().Send([byte[]](1, 2, 3), 3, $address, $ear.Port)
  $kinds = WaitFor 5 { $heard = $ear.Heard(); if ($heard -like 'tcp*' -and $heard -like 'udp*') { 'both' } }
  Check 'the listener hears TCP and UDP' ($kinds -eq 'both')
  $ear.Forget()
  $ear
}
# Installs a folder of tools and makes it the only widget on the desk.
function Place([string] $folder, [string] $id, [hashtable] $config) {
  ChangeSettings {
    param($s)
    New-Item -ItemType Directory -Force $widgets | Out-Null
    Compress-Archive "$tools\$folder\*" "$widgets\$id.zip" -Force
    Move-Item "$widgets\$id.zip" "$widgets\$id.noblewidget" -Force
    $s.appearance.widgets = @(@{ id = "smoke-$id"; kind = "guest-$id"; monitor = 0; x = 0.35; y = 0.3; w = 260; h = 140; config = $config })
  }
  $shell.MinimizeAll()
}
function Stopped([string] $reason) {
  (Get-Content "$data\nobledesktop.log" -Raw) -match "widget noble-loop stopped: $reason"
}
# A second process ends as soon as the thread of our windows has taken its arguments.
function AnswerTime {
  $watch = [Diagnostics.Stopwatch]::StartNew()
  if ((Run '--autostart') -eq 0) { $watch.ElapsedMilliseconds } else { 99999 }
}
function AnswersFast([string] $when) {
  $time = AnswerTime
  Say "  answer after $time ms $when, otherwise $calm ms"
  Check "the app answers $when" ($time - $calm -lt 2000)
}
# Seconds of work of every page process since the app has started.
function Renderers {
  $all = @{}
  Get-CimInstance Win32_Process -Filter "Name = 'msedgewebview2.exe'" | Where-Object CommandLine -Like '*--type=renderer*' |
    ForEach-Object { $all[$_.ProcessId] = ($_.KernelModeTime + $_.UserModeTime) / 1e7 }
  $all
}

$client = 'Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}'
$version = "HKLM:\SOFTWARE\WOW6432Node\$client", "HKLM:\SOFTWARE\$client", "HKCU:\Software\$client" |
  ForEach-Object { (Get-ItemProperty $_ -ErrorAction SilentlyContinue).pv } | Where-Object { $_ } | Select-Object -First 1
Say "  WebView2 $version"
Check 'WebView2 is new enough for widgets of others' ($version -and ([version] $version).Major -ge 152)

$address = [Ear]::Address()
$before = (Settings).appearance.widgets
$temp = New-Item -ItemType Directory "$env:TEMP\noble-guests-$PID"
try {
  # In a browser without any of our headers, so that it is clear what the page can do. From a file it only
  # loads its script with the right to its own origin.
  $ear = TestedEar
  $page = ([uri] "$tools\guest-probe\index.html").AbsoluteUri
  Set-Content "$temp\control.html" "<iframe sandbox='allow-scripts allow-same-origin' src='$page#host=$address&port=$($ear.Port)&name=control.noble-probe.invalid'></iframe>"
  $arguments = '--headless=new', '--no-first-run', "--user-data-dir=$temp\edge",
    '--disable-features=LocalNetworkAccessChecks,LocalNetworkAccessChecksWebRTC', ([uri] "$temp\control.html").AbsoluteUri
  Start-Process "${env:ProgramFiles(x86)}\Microsoft\Edge\Application\msedge.exe" $arguments
  Start-Sleep 15
  Get-CimInstance Win32_Process -Filter "Name = 'msedge.exe'" | Where-Object CommandLine -Like "*$($temp.Name)*" |
    ForEach-Object { Stop-Process $_.ProcessId -Force -ErrorAction SilentlyContinue }
  $heard = $ear.Heard() | Group-Object { ($_ -split ' ')[0] } -AsHashTable
  $ear.Heard() | Select-Object -Unique -First 50 | ForEach-Object { Say "  control: $_" }
  Check 'without our headers the page gets out by TCP and UDP' ($heard -and $heard.tcp -and $heard.udp)
  $sees = @(Get-DnsClientCache -ErrorAction SilentlyContinue | Where-Object Entry -Like '*.control.noble-probe.invalid').Count
  Say "  $sees names of the control in the cache of Windows"
  $calm = AnswerTime

  # The same page as a widget.
  $ear = TestedEar
  Place 'guest-probe' 'noble-probe' @{ host = $address; port = $ear.Port }
  $result = WaitFor 60 {
    $text = Get-Content "$widgets\noble-probe.json" -Raw -ErrorAction SilentlyContinue
    if ($text) { $text | ConvertFrom-Json }
  }
  # Last it tries to lead its frame away, and what it has started may take a moment.
  Start-Sleep 8
  Shot '7-guest-probe'
  Check 'the probe ran on the desk and tried everything' ($result.done -and @($result.tried).Count -gt 60)
  Check "the probe got nothing ($(@($result.reached) -join ', '))" ($null -ne $result -and @($result.reached).Count -eq 0)
  $ear.Heard() | ForEach-Object { Say "  heard: $_" }
  Check 'nothing of a widget reaches the network' ($ear.Heard().Count -eq 0)
  $names = @(Get-DnsClientCache -ErrorAction SilentlyContinue | Where-Object Entry -Like '*.noble-probe.invalid' | Where-Object Entry -NotLike '*.control.*')
  # When not even the control is in there, the browser asks by itself and the cache tells nothing.
  if ($sees) { Check 'no name of a widget was looked up' ($names.Count -eq 0) }
  $now = Settings
  Check 'a widget changes no settings' ($now.onboarded -eq $true -and $now.appearance.widgets[0].id -eq 'smoke-noble-probe')
  $all = Get-Process nobledesktop, msedgewebview2 -ErrorAction SilentlyContinue
  Say ("  memory with one widget {0:N0} MB in {1} processes" -f (($all | Measure-Object PrivateMemorySize64 -Sum).Sum / 1MB), @($all).Count)

  # One that never stops computing.
  Place 'guest-loop' 'noble-loop' @{ mode = 'loop' }
  $busy = @(WaitFor 30 {
    $first = Renderers
    Start-Sleep 2
    $second = Renderers
    $second.Keys | Where-Object { $first.ContainsKey($_) -and $second[$_] - $first[$_] -gt 1.6 }
  })
  $busy | ForEach-Object { Say "  process $_ computes" }
  Check 'the loop is running' ($busy.Count -gt 0)
  AnswersFast 'while a widget computes without end'
  Check 'a widget that no longer answers is stopped' ([bool] (WaitFor 40 { Stopped 'silent' }))
  $watch = [Diagnostics.Stopwatch]::StartNew()
  $gone = WaitFor 20 {
    $now = Renderers
    $busy | Where-Object { -not $now.ContainsKey($_) }
  }
  Say "  process $gone is gone after $([int] $watch.Elapsed.TotalSeconds) s"
  Shot '7-guest-loop'
  Check 'its process is gone' ($null -ne $gone)

  # One that asks for files without end.
  Place 'guest-loop' 'noble-loop' @{ mode = 'flood' }
  Check 'a widget that floods the app is stopped' ([bool] (WaitFor 40 { Stopped 'flood' }))
  AnswersFast 'after a flood of requests'
  Shot '7-guest-flood'
} finally {
  ChangeSettings {
    param($s)
    $s.appearance.widgets = @($before)
    Remove-Item "$widgets\noble-probe.*", "$widgets\noble-loop.*" -Force -ErrorAction SilentlyContinue
  }
  Remove-Item $temp -Recurse -Force -ErrorAction SilentlyContinue
}
