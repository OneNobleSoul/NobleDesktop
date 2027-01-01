# Updates: no question before the user allows it, one question afterwards, and a setup that is installed over the
# running app as the app itself starts it. The signature is checked by the tests and in the workflow.
$hosts = "$env:SystemRoot\System32\drivers\etc\hosts"
$memory = "$data\update.json"
$log = "$data\nobledesktop.log"

# Waits until the block returns something and returns that.
function WaitFor([int] $seconds, [scriptblock] $block) {
  $end = (Get-Date).AddSeconds($seconds)
  do {
    $found = & $block
    if ($found) { return $found }
    Start-Sleep 1
  } while ((Get-Date) -lt $end)
}
function Memory { if (Test-Path $memory) { Get-Content $memory -Raw | ConvertFrom-Json } }

# The service looks for the first time after a minute.
$ran = (Get-Date) - (App).StartTime
if ($ran.TotalSeconds -lt 80) { Start-Sleep (80 - $ran.TotalSeconds) }
Check 'no question to GitHub while the setting is off' (-not (Test-Path $memory))

ChangeSettings { param($s) $s.startup.checkUpdates = $true }
$found = WaitFor 120 { Memory | Where-Object { $_.askedAt -gt 0 -and $_.answeredAt -ge $_.askedAt } }
Say "  $($found | ConvertTo-Json -Compress)"
Check 'GitHub is asked once the setting is on' ($null -ne $found)
# Until the first release GitHub knows nothing, later it knows at least this version.
Check 'this version is not offered as an update' ($found.version -ne (Get-Item $exe).VersionInfo.ProductVersion)
$null = Run '--hub about' 7
Shot 'updates-about'

# Where the app puts the setup. It has to be gone afterwards.
$null = New-Item -ItemType Directory -Force "$data\update"
$copy = "$data\update\$(Split-Path $Setup -Leaf)"
Copy-Item $Setup $copy
$before = @{
  settings = (Get-FileHash "$data\settings.json").Hash
  hosts    = (Get-FileHash $hosts).Hash
  journal  = Get-Content "$data\restore.json" -Raw -ErrorAction SilentlyContinue
  lines    = @(Get-Content $log).Count
}
$old = (App).Id
$process = Start-Process $copy '/P', '/UPDATE', '/R' -WorkingDirectory "$env:SystemRoot\System32" -PassThru
$null = $process.Handle
$ended = $process.WaitForExit(120000)
Say "  the setup ended: $ended, code $($process.ExitCode)"
Check 'the setup works without a question' ($ended -and $process.ExitCode -eq 0)
Check 'the old app has ended' ($null -eq (Get-Process -Id $old -ErrorAction SilentlyContinue))
$new = WaitFor 30 { App }
Check 'the new app starts by itself' ($null -ne $new -and $new.Id -ne $old)
Start-Sleep 12
Shot 'updates-after'
Check 'the taskbar is visible after an update' ([Win]::TaskbarVisible())
Check 'the settings survive an update' ((Get-FileHash "$data\settings.json").Hash -eq $before.settings)
Check 'the block list survives an update' ((Get-FileHash $hosts).Hash -eq $before.hosts)
Check 'the restore list survives an update' ((Get-Content "$data\restore.json" -Raw -ErrorAction SilentlyContinue) -eq $before.journal)
# The app tries again after a minute when the setup was still running at its start.
$null = WaitFor 75 { -not (Test-Path "$data\update") }
Check 'the setup is cleaned up' (-not (Test-Path "$data\update"))
$lines = @(Get-Content $log | Select-Object -Skip $before.lines)
Check 'the setup lets the old app end by itself' ([bool]($lines -like '*NobleDesktop ends*') -and -not ($lines -like '*did not end normally*'))

ChangeSettings { param($s) $s.startup.checkUpdates = $false }
