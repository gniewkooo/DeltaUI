$ErrorActionPreference = 'Stop'
$scanner = Join-Path $env:ProgramFiles 'Windows Defender\MpCmdRun.exe'
if (-not (Get-MpComputerStatus).AntivirusEnabled) { throw 'Microsoft Defender is inactive.' }
if (-not (Test-Path $scanner)) { throw 'Microsoft Defender is unavailable.' }
$paths = 'bin/DeltaUI_Redesign.exe', 'bin/DeltaUI_Redesign-Setup.exe'
# Hosted runners can exclude the checkout and report success for a
# skipped scan. Scan byte-identical copies outside the build tree.
$scanDir = New-Item -ItemType Directory -Path (Join-Path $env:LOCALAPPDATA ([guid]::NewGuid()))
foreach ($path in $paths) {
  $file = (Copy-Item -LiteralPath $path -Destination $scanDir -PassThru).FullName
  $before = (Get-FileHash $path -Algorithm SHA256).Hash
  if ($before -ne (Get-FileHash $file -Algorithm SHA256).Hash) { throw "Copy mismatch: $path" }
  # In a custom scan this option includes archives and excluded files.
  # Fail on detection instead of modifying a binary and distributing it.
  $output = & $scanner -Scan -ScanType 3 -File $file -DisableRemediation 2>&1
  $exitCode = $LASTEXITCODE
  $output | Write-Output
  $report = $output -join [Environment]::NewLine
  if ($exitCode -ne 0 -or $report -match 'skipped' -or
      $report -notmatch 'found no threats|no threats found') {
    throw "Defender did not confirm a clean scan for $path"
  }
  foreach ($item in $file, $path) {
    if ($before -ne (Get-FileHash $item -Algorithm SHA256).Hash) { throw "Changed during scan: $item" }
  }
}
$paths | ForEach-Object {
  "$((Get-FileHash $_ -Algorithm SHA256).Hash.ToLowerInvariant())  $(Split-Path $_ -Leaf)"
} | Set-Content bin/SHA256SUMS.txt -Encoding ascii
