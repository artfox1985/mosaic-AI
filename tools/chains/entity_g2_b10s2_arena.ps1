# g2-b10s2 gegen das A1-Netz g2-b01s2 (PREREG_entity_g2_value_head_retrain.md par.2, Absatz "Erstlauf g2-b10s2" und
# "Arena g2-b10s2"). Gleicher Rumpf und gleiche Policy-Basis bis auf die Epoche (b10: Epoche 3, A1: Epoche 1),
# gleiche Spec; GESPIEGELT wie die g2-Tore: A = Bestand (g2-b01s2), SPRT prueft "A besser".
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
$seed = 20263101
$out = "evaluations/artifacts/paired_g2-b01s2_vs_g2-b10s2_s$seed.json"
$env:MOSAIC_ENTITY_NATIVE = "1"
Write-Host "=== $(Get-Date -Format s) Start Arena g2-b01s2 gegen g2-b10s2, Seed $seed"
python -X utf8 -u tools/paired_gating.py --model-a models/alphazero_g2-b01s2_leafeu.onnx --model-b models/alphazero_g2-b10s2_leafeu.onnx --name-a g2-b01s2 --name-b g2-b10s2 --spec-a models/g2-b01s2.spec.json --spec-b models/g2-b10s2.spec.json --sims 400 --c-puct 1.5 --block-size 5 --max-pairs 200 --h1 0.65 --seed $seed --threads 10 --log-games --out $out
if ($LASTEXITCODE -ne 0) { throw "Arena fehlgeschlagen ($LASTEXITCODE)" }
python -X utf8 -u tools/probes/arena_column_probe.py --artifact $out --out "evaluations/artifacts/arena_columns_b10s2_s$seed.json"
python -X utf8 -u tools/plate_points_from_arena.py $out --block 5 --out "evaluations/artifacts/plate_points_b10s2_s$seed.json"
Write-Host "=== $(Get-Date -Format s) Kette fertig"
