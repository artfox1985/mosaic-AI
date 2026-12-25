# Holt die Ergebnisse der Entdeckungs-Messung (evaluations/PREREG_route_discovery.md) von der zweiten Maschine.
# Wartet auf deren Bericht (wird als letztes geschrieben), liest nur, ueberschreibt nichts.
#   pwsh -NoProfile -File tools/chains/fetch_route_discovery.ps1 -Remote \\ZWEITMASCHINE\mosaic-AI
param([Parameter(Mandatory)][string]$Remote)
$ErrorActionPreference = 'Stop'
$root = Split-Path (Split-Path $PSScriptRoot)
$report = Join-Path $Remote 'data\report_route_discovery.md'
Write-Host "wartet auf den Bericht der zweiten Maschine"
while (-not (Test-Path $report)) { Start-Sleep 60 }
Start-Sleep 30
Copy-Item $report (Join-Path $root 'data\report_route_discovery.md')
foreach ($f in Get-ChildItem (Join-Path $Remote 'evaluations\artifacts\route_discovery_*')) {
    $target = Join-Path $root "evaluations\artifacts\$($f.Name)"
    if (Test-Path $target) { Write-Host "FEHLER, liegt schon hier: $($f.Name)"; exit 1 }
    Copy-Item $f.FullName $target
    Write-Host "$($f.Name) $($f.Length) Byte $((Get-FileHash $target).Hash)"
}
Write-Host "fertig $(Get-Date -Format s)"
