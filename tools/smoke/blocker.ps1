# Site blocker: helper program, hosts file, uninstall. Leaves a list behind for the next checks.
$hosts = "$env:SystemRoot\System32\drivers\etc\hosts"
$shipped = "$env:LOCALAPPDATA\NobleDesktop\helper\nobledesktop-hosts.exe"
$folder = "$env:ProgramFiles\NobleDesktop"
$installed = "$folder\nobledesktop-hosts.exe"
$before = "$env:TEMP\noble-hosts-before"
$unsafe = 0x20000001

# The helper has no window and no output, its exit code says everything.
function Helper([string] $program, [string] $arguments) {
  $process = Start-Process $program $arguments -PassThru
  $null = $process.Handle
  if (-not $process.WaitForExit(60000)) { throw "the helper does not end: $arguments" }
  Say "  $arguments -> $($process.ExitCode)"
  $process.ExitCode
}
function SameHosts { (Get-FileHash $hosts).Hash -eq (Get-FileHash $before).Hash }
# Everyone who may change, delete or take over a file or folder.
function Writers([string] $path) {
  $rules = (Get-Acl $path).GetAccessRules($true, $true, [System.Security.Principal.SecurityIdentifier])
  $rules | Where-Object { $_.AccessControlType -eq 'Allow' -and ([int] $_.FileSystemRights -band 0xD0156) } | ForEach-Object { $_.IdentityReference.Value } | Sort-Object -Unique
}

# What Windows answers for a name. For 0.0.0.0 it says that there is no address, as for a name without one.
function Address([string] $name) {
  try { "$([System.Net.Dns]::GetHostAddresses($name).IPAddressToString)" }
  catch [System.Net.Sockets.SocketException] { "$($_.Exception.SocketErrorCode)" }
}
$address = Address 'www.example.com'

# Tests that ran before leave a folder behind that Windows would remove at the next start.
if (Test-Path $folder) { Remove-Item $folder -Recurse -Force }
Copy-Item $hosts $before -Force

Check 'the helper comes with the app' (Test-Path $shipped)
$sum = (Get-FileHash $shipped -Algorithm SHA256).Hash.ToLowerInvariant()
$program = [System.Text.Encoding]::Latin1.GetString([System.IO.File]::ReadAllBytes($exe))
Check 'the app knows the checksum of exactly this helper' ($program.Contains($sum, [StringComparison]::Ordinal))
Check 'the helper names its revision' ((Helper $shipped '--revision') -eq 1001)
Check 'the app itself cannot write the hosts file' ((Run '--write-hosts example.com') -eq 2 -and (SameHosts))

# What must be refused, and leaves nothing behind.
$wrong = @{
  'another checksum'        = "--install $('0' * 64) example.com"
  'no checksum'             = '--install example.com'
  'a bad domain'            = "--install $sum example.com 1.2.3.4"
  'a list before the setup' = '--write example.com'
  'an unknown option'       = '--help'
}
foreach ($case in $wrong.GetEnumerator()) {
  $code = Helper $shipped $case.Value
  Check "the helper refuses $($case.Key)" ($code -ne 0 -and (SameHosts) -and -not (Test-Path $folder))
}

$null = New-Item -ItemType Directory $folder
icacls $folder /grant '*S-1-5-32-545:(OI)(CI)F' | Out-Null
Set-Content "$folder\foreign.txt" 'foreign'
$code = Helper $shipped "--install $sum example.com"
Check 'a folder that everyone can change is refused' ($code -eq $unsafe -and (SameHosts) -and -not (Test-Path $installed) -and (Test-Path "$folder\foreign.txt"))
Remove-Item $folder -Recurse -Force

$elsewhere = "$env:TEMP\noble-elsewhere"
$null = New-Item -ItemType Directory $elsewhere -Force
$null = New-Item -ItemType Junction $folder -Target $elsewhere
$code = Helper $shipped "--install $sum example.com"
Check 'a folder that leads elsewhere is refused' ($code -eq $unsafe -and (SameHosts) -and -not (Get-ChildItem $elsewhere))
[System.IO.Directory]::Delete($folder)
Remove-Item $elsewhere -Recurse -Force

# Broken DLLs next to the helper. It would not start if it looked for them there.
$crowd = "$env:TEMP\noble-crowd"
$null = New-Item -ItemType Directory $crowd -Force
Copy-Item $shipped $crowd
foreach ($name in 'advapi32', 'apphelp', 'bcrypt', 'bcryptprimitives', 'combase', 'cryptbase', 'cryptsp', 'dnsapi', 'iphlpapi', 'ntmarta', 'ole32', 'profapi', 'propsys', 'shcore', 'shell32', 'userenv', 'version', 'windows.storage', 'wldp') {
  Set-Content "$crowd\$name.dll" 'not a library'
}
Check 'the helper blocks a site and installs itself' ((Helper "$crowd\nobledesktop-hosts.exe" "--install $sum example.com") -eq 0 -and (Test-Path $installed))
Remove-Item $crowd -Recurse -Force
Check 'the installed helper is the same file' ((Get-FileHash $installed -Algorithm SHA256).Hash -eq $sum)
foreach ($path in $folder, $installed) {
  $writers = Writers $path
  Say "  $((Get-Acl $path).Sddl)"
  Check "only Windows and administrators can change $(Split-Path $path -Leaf)" ((Get-Acl $path).Sddl.StartsWith('O:BA') -and "$writers" -eq 'S-1-5-18 S-1-5-32-544')
}
$now = Address 'www.example.com'
Say "  www.example.com was $address and is $now"
Check 'Windows no longer finds the blocked site' ($now -in '0.0.0.0', 'NoData')

Check 'the installed helper names its revision' ((Helper $installed '--revision') -eq 1001)
$null = Helper $installed '--write example.org'
$text = Get-Content $hosts -Raw
Check 'the installed helper changes the list' ($text -match '0\.0\.0\.0 example\.org' -and $text -notmatch 'example\.com')
$code = Helper $installed '--write example.org localhost'
Check 'the installed helper refuses a bad domain' ($code -eq 13 -and (Get-Content $hosts -Raw) -eq $text)
$code = Helper $installed '--write'
Check 'an empty list leaves the hosts file as it was' ($code -eq 0 -and (SameHosts) -and (Test-Path $installed) -and -not (Test-Path "$hosts.nobledesktop.bak"))

# The build sets both, this looks at what really came out.
$vswhere = "${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer\vswhere.exe"
$dumpbin = if (Test-Path $vswhere) { & $vswhere -latest -products * -find 'VC\Tools\MSVC\**\bin\Hostx64\x64\dumpbin.exe' | Select-Object -First 1 }
if ($dumpbin) {
  $config = & $dumpbin /nologo /loadconfig $installed | Out-String
  Check 'the helper takes DLLs from System32 only' ($config -match '0*800 Dependent Load Flag')
  $needs = & $dumpbin /nologo /dependents $installed | Select-String '\S+\.dll' | ForEach-Object { $_.Matches.Value }
  Say "  the helper needs $needs"
  Check 'the helper needs no extra runtime' (@($needs).Count -gt 0 -and -not ($needs -match '^(vcruntime|msvcp|ucrtbase|api-ms-win-crt)'))
} else {
  Check 'dumpbin is there' $false
}

$code = Helper $installed '--remove'
# A running program cannot delete itself, so Windows removes the rest at its next start.
$left = Get-ChildItem $folder -ErrorAction SilentlyContinue | Where-Object Extension -ne '.tmp'
Check 'removing takes the helper away' ($code -eq 0 -and (SameHosts) -and -not (Test-Path $installed) -and -not $left)

# A list for the update and the uninstaller, entered in the journal as the app does it.
$null = StopApp
Check 'the site blocker can be set up again' ((Helper $shipped "--install $sum example.com") -eq 0)
$journal = @(if (Test-Path "$data\restore.json") { Get-Content "$data\restore.json" -Raw | ConvertFrom-Json -AsHashtable })
$journal += [ordered]@{ id = 'hosts'; label = [ordered]@{ de = 'Websperre'; en = 'Site blocker' }; detail = ''; original = $null; changedAt = [DateTimeOffset]::UtcNow.ToUnixTimeMilliseconds() }
ConvertTo-Json -InputObject $journal -Depth 20 | Set-Content "$data\restore.json"
ChangeSettings { param($s) $s.blocker.domains = @('example.com') }
$null = Run '--hub blocker' 7
Shot 'blocker-active'
Check 'the list survives a restart of the app' ((Get-Content $hosts -Raw) -match 'example\.com' -and (Get-Content "$data\restore.json" -Raw) -match '"hosts"')

AfterUninstall {
  $hosts = "$env:SystemRoot\System32\drivers\etc\hosts"
  $folder = "$env:ProgramFiles\NobleDesktop"
  Check 'the uninstaller puts the hosts file back' ((Get-FileHash $hosts).Hash -eq (Get-FileHash "$env:TEMP\noble-hosts-before").Hash)
  $left = @(Get-ChildItem $folder -ErrorAction SilentlyContinue).FullName
  $pending = (Get-ItemProperty 'HKLM:\SYSTEM\CurrentControlSet\Control\Session Manager').PendingFileRenameOperations
  Say "  left until the next start of Windows: $left"
  Check 'the uninstaller takes the helper away' (-not (Test-Path "$folder\nobledesktop-hosts.exe") -and -not ($left | Where-Object { "$pending" -notlike "*$_*" }))
}
