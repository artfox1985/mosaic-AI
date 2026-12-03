# g2-b01 Seed 1 nach dem Basis-Training (Nutzer 2026-12-03: "hier kannst dann s1 nachtrainieren und einen kurzen
# arenalauf gegen tessa starten"). Muster: Kette entity_margin_booked.ps1 / _arena.ps1 aus der Git-Historie (vor 63e89e88).
# 1) A1-Nachtraining auf der Brier-besten Epoche (ep2, value_val_brier 0,18325) -> g2-b01s1 (docs/generation_naming.md)
#    Trainingsliste = g2-Fenster minus Val (Monolith d8f5cca700e7), Val-Liste = fester Tessa-Val-Satz (150 Dateien,
#    Pruefhaelfte wie par.10.36); beide ausdruecklich, der Werkzeug-Default ist das g1-Fenster.
# 2) Export mit Blattwert E[u] (_leafeu), 3) Paritaet nativ gegen PyTorch,
# 4) kurze Fortschrittsmarke gegen die ehrliche Live-Tessa (PREREG_entity_g2_window.md par.9): @400, Tessa-Spec fuer
#    Tessa, Spec models/g2-b01s1.spec.json (= g1-b58.spec.json) fuer g2-b01s1, Blockgroesse 5, SPRT, Deckel 50 Paare.
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
$env:MOSAIC_ENTITY_NATIVE = "1"
$v = "g2-b01s1"
# 0) Val-Cache des Tessa-Val-Satzes unter der g2-Umgebung (Schluessel 10f6b881c9b9, von round_block_probe.py gemeldet;
#    die Sonde baut ihn absichtlich nicht selbst). Bauform tools/window_train_split.py: Bloecke plus Zusammenfuegen mit
#    ABSOLUTEM data-Pfad; Umgebung = Cache-Knoepfe des Rezepts wie tools/chains/entity_g2_block_build.ps1 plus Traeger-Manifest.
$valCache = "data/.cache_10f6b881c9b9.h5"
if (-not (Test-Path $valCache)) {
    $saved = @{}
    $cacheEnv = @{ MOSAIC_FEATURES_FROM_RUST = "1"; MOSAIC_IGNORE_POLICY_TARGET_VALID = "1"; MOSAIC_MASK_DICE_PHASE_VALUE = "1";
        MOSAIC_MARGIN_NOW_BOOKED = "1"; MOSAIC_CACHE_MARGIN_DIST = "1"; MOSAIC_MOON_TARGET_SOURCE = "label";
        MOSAIC_CARRIER_MANIFEST = "policy_carrier_manifest_entity_g2.json" }
    foreach ($k in $cacheEnv.Keys) { $saved[$k] = [Environment]::GetEnvironmentVariable($k); [Environment]::SetEnvironmentVariable($k, $cacheEnv[$k]) }
    $dataAbs = (Resolve-Path data).Path
    Write-Host "=== $(Get-Date -Format s) Start Val-Cache $valCache"
    python -X utf8 -u tools/build_cache_incremental.py --data-dir $dataAbs --encoder 2d --value-target-variant nortv --workers 6 --file-list data/window_entity_g1_k12_val.txt --merge-out (Join-Path $dataAbs ".cache_10f6b881c9b9.h5")
    $code = $LASTEXITCODE
    foreach ($k in $cacheEnv.Keys) { if ($null -eq $saved[$k]) { Remove-Item "Env:$k" -ErrorAction SilentlyContinue } else { Set-Item "Env:$k" $saved[$k] } }  # $null an SetEnvironmentVariable wird in PowerShell zu "" (leer statt ungesetzt)
    if ($code -ne 0) { throw "Val-Cache fehlgeschlagen ($code)" }
}Write-Host "=== $(Get-Date -Format s) Start A1 $($v)_p ep2 -> $v"
python -X utf8 -u tools/probes/round_block_probe.py --checkpoint "models/alphazero_$($v)_p_ep2.pth" --recipe models/entity_g2_train.recipe.json --recipe-class base --train-list data/window_entity_g2_train.txt --val-list data/window_entity_g1_k12_val.txt --out "evaluations/artifacts/round_block_posttrain_$v.json" --save-checkpoint "models/alphazero_$v.pth" --save-version $v --device cuda
if ($LASTEXITCODE -ne 0) { throw "A1 $v fehlgeschlagen ($LASTEXITCODE)" }
python -X utf8 export_onnx.py --version $v --margin-leaf-mode eu
if ($LASTEXITCODE -ne 0) { throw "Export $v fehlgeschlagen ($LASTEXITCODE)" }
python -X utf8 -u tools/probes/entity_native_margin_parity.py --checkpoints "models/alphazero_$v.pth" --out "evaluations/artifacts/entity_native_margin_parity_$v.json"
if ($LASTEXITCODE -ne 0) { throw "Paritaet $v fehlgeschlagen ($LASTEXITCODE)" }
$seed = 20262001
$out = "evaluations/artifacts/paired_$($v)_vs_tessa_live_s$seed.json"
Write-Host "=== $(Get-Date -Format s) Start Arena $v gegen Tessa, Seed $seed"
python -X utf8 -u tools/paired_gating.py --model-a "models/alphazero_$($v)_leafeu.onnx" --model-b models/alphazero_v35-b16_brierbest.onnx --name-a $v --name-b tessa_live --spec-a "models/$v.spec.json" --spec-b models/v35-b16_brierbest.spec.json --sims 400 --c-puct 1.5 --block-size 5 --max-pairs 50 --h1 0.65 --seed $seed --threads 10 --log-games --out $out
if ($LASTEXITCODE -ne 0) { throw "Arena fehlgeschlagen ($LASTEXITCODE)" }
python -X utf8 -u tools/probes/arena_column_probe.py --artifact $out --out "evaluations/artifacts/arena_columns_$($v)_vs_tessa_s$seed.json"
python -X utf8 -u tools/plate_points_from_arena.py $out --block 5 --out "evaluations/artifacts/plate_points_$($v)_vs_tessa_s$seed.json"
Write-Host "=== $(Get-Date -Format s) Kette $v fertig"



