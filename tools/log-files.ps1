# Writes files as text into the log. CI uses it where artifacts cannot be stored or downloaded.
# To get a file back, join the lines between its two markers and decode them as Base64.
#   pwsh tools/log-files.ps1 smoke/*.jpg, target/release/bundle/nsis/*-setup.exe
param([Parameter(Mandatory)] [string[]] $Files)
$ErrorActionPreference = 'Stop'
$width = 8000
foreach ($file in Get-ChildItem $Files) {
  $text = [Convert]::ToBase64String([IO.File]::ReadAllBytes($file.FullName))
  Write-Host "BEGIN-FILE $($file.Name) $((Get-FileHash $file.FullName -Algorithm SHA256).Hash)"
  for ($at = 0; $at -lt $text.Length; $at += $width) {
    Write-Host $text.Substring($at, [Math]::Min($width, $text.Length - $at))
  }
  Write-Host 'END-FILE'
}
