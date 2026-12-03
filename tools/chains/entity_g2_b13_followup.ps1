# Zweite Maschine: g2-b13 (Eingangsskalierung v1 im Netz, Weg B; PREREG_entity_g2_window.md par.5b, Paket) nach dem
# Training. Muster tools/chains/entity_g2_b01s2_followup.ps1 und entity_g2_b26_remote.ps1:
#  - Epoche = Brier-Minimum der epoch_history (wie bei g2-b01: select_by_brier, gleiches Rezept bis auf das Netz);
#    ohne -Epoch liest die Kette sie aus dem Manifest und gibt alle Epochen aus;
#  - A1 mit dem eigenen Rezept und dem eigenen Manifest; Merkmale und Caches sind die von g2-b01 (Weg B skaliert im
#    Netz), der Tessa-Val-Cache von g2-b01 passt (HERLEITUNG aus gleicher Umgebung, nicht gemessen);
#  - danach Offline-Vergleich gegen das A1-Netz g2-b01sN auf dem Tessa-Val-Satz (Pruefhaelfte und alle Dateien).
#    g2-b13 ist laut Arm-Tabelle offline entscheidbar: KEINE Arena.
# Start im Terminal-Tab, ohne Pipe und ohne Umleitung:  & .\tools\chains\entity_g2_b13_followup.ps1 -Seed 1
param([Parameter(Mandatory = $true)][ValidateSet(1, 2)][int]$Seed, [int]$Epoch = 0)
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
function Assert-Ok($what) { if ($LASTEXITCODE -ne 0) { throw "$what fehlgeschlagen ($LASTEXITCODE)" } }
$v = "g2-b13s$Seed"
$ref = "g2-b01s$Seed"
$man = Get-ChildItem "models/manifest_train_$($v)_p_*.json" | Sort-Object LastWriteTime | Select-Object -Last 1
if (-not $man) { throw "kein Trainings-Manifest fuer $($v)_p" }
$eh = (Get-Content $man.FullName -Raw -Encoding utf8 | ConvertFrom-Json).epoch_history
foreach ($e in $eh) { Write-Host ("  Epoche {0}: policy_val {1:N4}  brier {2:N4}" -f $e.epoch, [double]$e.policy_val_loss, [double]$e.value_val_brier) }
$brierBest = $eh | Sort-Object { [double]$_.value_val_brier } | Select-Object -First 1
if ($Epoch -le 0) { $Epoch = [int]$brierBest.epoch }
Write-Host "Manifest $($man.Name): Brier-Minimum Epoche $($brierBest.epoch); A1 auf Epoche $Epoch"
$ckpt = "models/alphazero_$($v)_p_ep$Epoch.pth"
if (-not (Test-Path $ckpt)) { throw "fehlt: $ckpt" }
if (-not (Test-Path "models/alphazero_$ref.pth")) { throw "fehlt: models/alphazero_$ref.pth (aus der Freigabe der Hauptmaschine holen)" }
if (-not (Test-Path "models/$v.spec.json")) { Copy-Item "models/$ref.spec.json" "models/$v.spec.json" }

Write-Host "=== $(Get-Date -Format s) A1 $ckpt -> $v"
python -X utf8 -u tools/probes/round_block_probe.py --checkpoint $ckpt --recipe models/entity_g2_b13.recipe.json --recipe-class base --train-list data/window_entity_g2_train.txt --val-list data/window_entity_g1_k12_val.txt --out "evaluations/artifacts/round_block_posttrain_$v.json" --save-checkpoint "models/alphazero_$v.pth" --save-version $v --device cuda
Assert-Ok "A1 (bei Abbruch NICHT reparieren, Log melden)"
python -X utf8 export_onnx.py --version $v --margin-leaf-mode eu
Assert-Ok "Export"
python -X utf8 -u tools/probes/entity_native_margin_parity.py --checkpoints "models/alphazero_$v.pth" --out "evaluations/artifacts/entity_native_margin_parity_$v.json"
Assert-Ok "Paritaet"

Write-Host "=== $(Get-Date -Format s) Offline-Vergleich gegen das A1-Netz $ref"
$eval = "evaluations/artifacts/b13s$($Seed)_vs_b01_tessa_eval.json"
python -X utf8 -u tools/checkpoint_val_eval.py --checkpoints "models/alphazero_$ref.pth" "models/alphazero_$v.pth" --val-list data/window_entity_g1_k12_val.txt --train-manifest tools/chains/entity_g2_tessa_val_eval_env.json --device cuda --out $eval
Assert-Ok "Val-Auswertung"
python -X utf8 tools/probes/dose_curve_pairs.py --artifact $eval --check-half --pairs "$($ref):$v" --out "evaluations/artifacts/b13s$($Seed)_vs_b01_pairs_checkhalf.json"
Assert-Ok "Paare Pruefhaelfte"
python -X utf8 tools/probes/dose_curve_pairs.py --artifact $eval --pairs "$($ref):$v" --out "evaluations/artifacts/b13s$($Seed)_vs_b01_pairs_all.json"
Assert-Ok "Paare alle"
Write-Host "=== $(Get-Date -Format s) Kette $v fertig"
