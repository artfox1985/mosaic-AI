# Datei-Bloecke des g2-Fensters (Arm g2-b01) WAEHREND der Erzeugung bauen (Nutzer 2026-12-03: "parallel kannst den
# cache builder schon laufen lassen", "tu es jetzt"; Werkzeug tools/build_cache_incremental.py, PREREG_cache_build_time.md
# Hebel 4). Entity trainiert ueber den 2D-Datenpfad (train.py: encoder entity -> "2d"), daher --encoder 2d.
#
# Umgebung = Cache-relevante Knoepfe des Trainingsrezepts models/entity_g2_train.recipe.json plus die Werte, die
# train.py selbst setzt (MOSAIC_CACHE_MARGIN_DIST=1 bei value_head margin, MOSAIC_MOON_TARGET_SOURCE=label);
# Vergleich: Manifest von g1-b56 (gleiches Rezept), Feld env. Teilliste aus
# tools/build_window_entity_g2.py --available-out (nur vollstaendige Klassen). Nach weiteren Klassen erneut aufrufen:
# fertige Bloecke werden uebersprungen. 2 Worker, damit die Erzeugung (10 Threads auf 12 logischen Kernen) Luft behaelt;
# ihre Laufzeit ist trotzdem als gebremst zu markieren.

$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")

$env:MOSAIC_FEATURES_FROM_RUST = "1"
$env:MOSAIC_IGNORE_POLICY_TARGET_VALID = "1"
$env:MOSAIC_MASK_DICE_PHASE_VALUE = "1"
$env:MOSAIC_MARGIN_NOW_BOOKED = "1"
$env:MOSAIC_CACHE_MARGIN_DIST = "1"
$env:MOSAIC_MOON_TARGET_SOURCE = "label"

python -X utf8 tools/build_window_entity_g2.py --available-out data/window_entity_g2_available.txt
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

Write-Host "=== $(Get-Date -Format s) Start Block-Bau ==="
python -X utf8 -u tools/build_cache_incremental.py --encoder 2d --value-target-variant nortv --workers 2 --file-list data/window_entity_g2_available.txt
Write-Host "=== $(Get-Date -Format s) Ende Block-Bau (Exit $LASTEXITCODE) ==="
exit $LASTEXITCODE
