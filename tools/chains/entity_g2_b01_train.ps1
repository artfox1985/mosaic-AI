# Basis-Training des Arms g2-b01, beide Seeds nacheinander auf der GPU (Nutzer 2026-12-03: "Starten").
# Rezept models/entity_g2_train.recipe.json, Klasse base; Fenster data/window_entity_g2.txt (2.600 Dateien,
# PREREG_entity_g2_window.md par.5), Trainings-Monolith .cache_d8f5cca700e7.h5 (Schluessel aus
# tools/window_train_split.py, train.py findet ihn ueber den Namen). Namen nach docs/generation_naming.md: der Stand
# VOR dem A1-Nachtraining heisst g2-b01sN_p, das A1 speichert g2-b01sN. Netz-Audit vorher: par.5c.
# Abbruch: train.py --resume mit demselben --name.

$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")

foreach ($seed in 1, 2) {
    $name = "g2-b01s${seed}_p"
    Write-Host "=== $(Get-Date -Format s) Start $name (Seed $seed) ==="
    python -X utf8 -u train.py --recipe models/entity_g2_train.recipe.json --class base --name $name --seed $seed
    $code = $LASTEXITCODE
    Write-Host "=== $(Get-Date -Format s) Ende $name (Exit $code) ==="
    if ($code -ne 0) { exit $code }
}
