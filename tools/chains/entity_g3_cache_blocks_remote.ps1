# Datei-Bloecke fuer Dateien der zweiten Maschine (s2, Tessa), erst NACH Kopie und Hash-Abgleich
# (tools/chains/entity_g3_generation_remote.md Abschnitt 5). Gleiche Umgebung und gleiche zwei Varianten (ohne und mit
# Chip-Gedaechtnis) wie tools/chains/entity_g3_cache_blocks_main.ps1; Herleitung dort.
# Aufruf aus dem Projektordner, Muster = Regex auf den Dateinamen:
#   pwsh -NoProfile -File tools/chains/entity_g3_cache_blocks_remote.ps1 -Name s2 -Pattern '^selfplay_g2-b90s2-(policy|dice-v2-r1|excursion)_2026121[12]_\d{4}_g\d+\.pkl$'
param(
    [Parameter(Mandatory = $true)][string]$Name,
    [Parameter(Mandatory = $true)][string]$Pattern
)
$ErrorActionPreference = "Stop"
$status = "logs/g3_cache_blocks_$Name.status"
$list = "logs/g3_cache_blocks_${Name}_list.txt"
New-Item -ItemType Directory -Force logs | Out-Null
$env:MOSAIC_CACHE_MARGIN_DIST = "1"
$env:MOSAIC_FEATURES_FROM_RUST = "1"
$env:MOSAIC_IGNORE_POLICY_TARGET_VALID = "1"
$env:MOSAIC_MARGIN_NOW_BOOKED = "1"
$env:MOSAIC_MASK_DICE_PHASE_VALUE = "1"
$env:MOSAIC_MOON_TARGET_SOURCE = "label"
$env:MOSAIC_CACHE_ROOT_MARGIN_MOMENTS = "1"
$files = Get-ChildItem data -File | Where-Object { $_.Name -match $Pattern } | ForEach-Object { $_.Name } | Sort-Object
if (-not $files) { "FEHLER keine Dateien" | Set-Content $status; exit 2 }
$files | Set-Content $list
Write-Host "=== $(Get-Date -Format 'yyyy-MM-dd HH:mm:ss') $Name, $($files.Count) Dateien ==="
foreach ($chip in @("0", "1")) {
    "laeuft chip $chip, $($files.Count) Dateien, $(Get-Date -Format s)" | Set-Content $status
    if ($chip -eq "1") { $env:MOSAIC_CHIP_MEMORY_FEATURES = "1" } else { Remove-Item Env:MOSAIC_CHIP_MEMORY_FEATURES -ErrorAction SilentlyContinue }
    Write-Host "--- Chip-Gedaechtnis $chip ---"
    python -X utf8 -u tools/build_cache_incremental.py --data-dir data --encoder 2d --value-target-variant nortv --workers 4 --file-list $list
    if ($LASTEXITCODE -ne 0) { "FEHLER chip $chip Code $LASTEXITCODE $(Get-Date -Format s)" | Set-Content $status; exit $LASTEXITCODE }
}
"fertig $(Get-Date -Format s)" | Set-Content $status
Write-Host "=== Bloecke $Name fertig ==="
