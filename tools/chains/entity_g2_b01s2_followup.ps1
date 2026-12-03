# Zweite Maschine: g2-b01 Seed 2 nach dem Basis-Training (Nutzer 2026-12-03: "a1 training fuer seed 2 und die arena
# spiele dann auf maschine 2 gleich mitlaufen"). Gleiche Schritte wie tools/chains/entity_g2_b01s1_a1_tessa.ps1 und
# entity_g2_b01s1_gate.ps1 auf der Hauptmaschine, Arena-Seeds eigene (je Netz ein Seed, Muster g1):
# 1) A1 auf der Brier-besten Epoche (Argument -Epoch, aus epoch_history von g2-b01s2_p) -> g2-b01s2
# 2) Export E[u], 3) Paritaet, 4) Fortschrittsmarke gegen Tessa (eigene Spec, PREREG_entity_g2_window.md par.9),
# 5) Tor gegen g1-b58. Arenen mit 14 Threads (16 Kerne); die Threadzahl steht im Artefakt.
param([Parameter(Mandatory = $true)][int]$Epoch, [int]$Threads = 14)
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
$v = "g2-b01s2"
if (-not (Test-Path "models/alphazero_$($v)_p_ep$Epoch.pth")) { throw "fehlt: models/alphazero_$($v)_p_ep$Epoch.pth" }
if (-not (Test-Path "models/$v.spec.json")) { Copy-Item models/g1-b58.spec.json "models/$v.spec.json" }
Write-Host "=== $(Get-Date -Format s) Start A1 $($v)_p ep$Epoch -> $v"
python -X utf8 -u tools/probes/round_block_probe.py --checkpoint "models/alphazero_$($v)_p_ep$Epoch.pth" --recipe models/entity_g2_train.recipe.json --recipe-class base --train-list data/window_entity_g2_train.txt --val-list data/window_entity_g1_k12_val.txt --out "evaluations/artifacts/round_block_posttrain_$v.json" --save-checkpoint "models/alphazero_$v.pth" --save-version $v --device cuda
if ($LASTEXITCODE -ne 0) { throw "A1 $v fehlgeschlagen ($LASTEXITCODE)" }
python -X utf8 export_onnx.py --version $v --margin-leaf-mode eu
if ($LASTEXITCODE -ne 0) { throw "Export $v fehlgeschlagen ($LASTEXITCODE)" }
python -X utf8 -u tools/probes/entity_native_margin_parity.py --checkpoints "models/alphazero_$v.pth" --out "evaluations/artifacts/entity_native_margin_parity_$v.json"
if ($LASTEXITCODE -ne 0) { throw "Paritaet $v fehlgeschlagen ($LASTEXITCODE)" }
$env:MOSAIC_ENTITY_NATIVE = "1"
$runs = @(
    @{ seed = 20262003; tag = "tessa"; out = "evaluations/artifacts/paired_$($v)_vs_tessa_live_s20262003.json";
       args = @("--model-a", "models/alphazero_$($v)_leafeu.onnx", "--model-b", "models/alphazero_v35-b16_brierbest.onnx",
                "--name-a", $v, "--name-b", "tessa_live", "--spec-a", "models/$v.spec.json",
                "--spec-b", "models/v35-b16_brierbest.spec.json", "--max-pairs", "50") },
    @{ seed = 20262004; tag = "gate"; out = "evaluations/artifacts/paired_gate_g1-b58_vs_$($v)_s20262004.json";
       args = @("--model-a", "models/alphazero_g1-b58_leafeu.onnx", "--model-b", "models/alphazero_$($v)_leafeu.onnx",
                "--name-a", "g1-b58", "--name-b", $v, "--spec-a", "models/g1-b58.spec.json",
                "--spec-b", "models/$v.spec.json", "--max-pairs", "200") }
)
foreach ($r in $runs) {
    Write-Host "=== $(Get-Date -Format s) Start Arena $($r.tag) Seed $($r.seed)"
    python -X utf8 -u tools/paired_gating.py @($r.args) --sims 400 --c-puct 1.5 --block-size 5 --h1 0.65 --seed $r.seed --threads $Threads --log-games --out $r.out
    if ($LASTEXITCODE -ne 0) { throw "Arena $($r.tag) fehlgeschlagen ($LASTEXITCODE)" }
    python -X utf8 -u tools/probes/arena_column_probe.py --artifact $r.out --out "evaluations/artifacts/arena_columns_$($r.tag)_$($v)_s$($r.seed).json"
    python -X utf8 -u tools/plate_points_from_arena.py $r.out --block 5 --out "evaluations/artifacts/plate_points_$($r.tag)_$($v)_s$($r.seed).json"
}
Write-Host "=== $(Get-Date -Format s) Kette $v fertig"
