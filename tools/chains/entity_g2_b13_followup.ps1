# Zweite Maschine: g2-b13 (Eingangsskalierung v1 im Netz, Weg B; PREREG_entity_g2_window.md par.5b, Paket) nach dem
# Training. Muster tools/chains/entity_g2_b01s2_followup.ps1 und entity_g2_b26_remote.ps1:
#  - Epoche nach der Auswahlregel des Arena-Stands (par.5b; Nutzer 2026-12-03 "Ja, anpassen"): Kandidaten alle
#    Epochen, Wert gleich wie der Bezugspunkt g2-b01sN (dessen Brier-beste Epoche) in R3-R5 auf dem Tessa-Val-Satz,
#    darunter die kleinste policy_val_loss (tools/select_arena_epoch.py). -Epoch ueberschreibt;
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
if ($Epoch -le 0) {
    python -X utf8 -u tools/select_arena_epoch.py --arm $v --reference-arm $ref --val-list data/window_entity_g1_k12_val.txt --candidate-env tools/chains/entity_g2_tessa_val_eval_env.json --out "evaluations/artifacts/arena_epoch_$v.json"
    $code = $LASTEXITCODE
    if ($code -eq 3) { throw "Auswahlregel: keine Epoche haelt den Wert von $ref (Artefakt arena_epoch_$v.json) -- melden, nicht umgehen" }
    if ($code -ne 0 -and $code -ne 4) { throw "Auswahlregel fehlgeschlagen ($code)" }
    if ($code -eq 4) { Write-Host "Auswahlregel: nichts gewonnen (Policy nicht unter $ref); b13 hat ohnehin keine Arena, A1 und Offline-Vergleich laufen auf der gewaehlten Epoche" }
    $Epoch = [int](Get-Content "evaluations/artifacts/arena_epoch_$v.json" -Raw -Encoding utf8 | ConvertFrom-Json).chosen_epoch
}
Write-Host "A1 auf Epoche $Epoch"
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
