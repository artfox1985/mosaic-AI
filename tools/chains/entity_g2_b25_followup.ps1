# Zweite Maschine: g2-b25 (ohne Traeger-Maske, 8 Epochen; PREREG_entity_g2_window.md par.5b) nach dem Training.
# Muster tools/chains/entity_g2_b01s2_followup.ps1, mit zwei Unterschieden:
#  - die Epoche ist die mit der KLEINSTEN policy_val_loss (Nutzer 2026-12-03: "damit wir wissen wo das minimum lt.
#    policy ist. mit dem koennen wir dann die arena anwerfen"); ohne -Epoch liest die Kette sie aus dem Manifest;
#  - Arena-Seeds je Trainings-Seed eigen (s1: 20262513/20262514, s2: 20262523/20262524).
# A1 laeuft mit dem Rezept von g2-b01 (Klasse base, Traeger-Manifest der Sockel): A1 trainiert nur die Rundenbloecke
# des Wertkopfs, die Policy-Maske beruehrt es nicht, und die vorhandenen Caches (Trainings-Monolith
# .cache_6efe3bdace3a.h5, Tessa-Val .cache_2867d7ca9ff7.h5) passen dazu (HERLEITUNG, nicht gemessen).
# 1) A1 -> g2-b25sN, 2) Export E[u], 3) Paritaet, 4) Fortschrittsmarke gegen Tessa, 5) Tor gegen g1-b58.
param([Parameter(Mandatory = $true)][ValidateSet(1, 2)][int]$Seed, [int]$Epoch = 0, [int]$Threads = 14)
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
$v = "g2-b25s$Seed"
if ($Epoch -le 0) {
    $man = Get-ChildItem "models/manifest_train_$($v)_p_*.json" | Sort-Object LastWriteTime | Select-Object -Last 1
    if (-not $man) { throw "kein Trainings-Manifest fuer $($v)_p" }
    $eh = (Get-Content $man.FullName -Raw -Encoding utf8 | ConvertFrom-Json).epoch_history
    $best = $eh | Sort-Object { [double]$_.policy_val_loss } | Select-Object -First 1
    $Epoch = [int]$best.epoch
    Write-Host "Policy-val-beste Epoche aus $($man.Name): $Epoch (policy_val_loss $($best.policy_val_loss), value_val_brier $($best.value_val_brier))"
    foreach ($e in $eh) { Write-Host ("  Epoche {0}: policy_val {1:N4}  brier {2:N4}" -f $e.epoch, [double]$e.policy_val_loss, [double]$e.value_val_brier) }
}
if (-not (Test-Path "models/alphazero_$($v)_p_ep$Epoch.pth")) { throw "fehlt: models/alphazero_$($v)_p_ep$Epoch.pth" }
if (-not (Test-Path "models/$v.spec.json")) { Copy-Item models/g1-b58.spec.json "models/$v.spec.json" }
$seedTessa = 20262503 + 10 * $Seed
# Umgebung fuer A1: Trainings-Manifest von g2-b01 desselben Seeds (Nutzer-Hinweis 2026-12-03). round_block_probe liest
# die Umgebung aus dem Manifest des Checkpoints; das von g2-b25 traegt das Manifest pdose2000 und bricht gegen das
# Rezept von g2-b01 ab (recipe_settings), mit dem b25-Rezept fehlte der Tessa-Val-Cache. Das Traeger-Manifest setzt
# nur das Policy-Gewicht (corpus_dataset.py, pol_w), A1 trainiert nur Wert: gleiche Wertdaten, vorhandene Caches.
$envManifest = Get-ChildItem "models/manifest_train_g2-b01s$($Seed)_p_*.json" | Sort-Object Name | Select-Object -First 1
if (-not $envManifest) { throw "fehlt: models/manifest_train_g2-b01s$($Seed)_p_*.json (kommt per git)" }
$seedGate = 20262504 + 10 * $Seed
Write-Host "=== $(Get-Date -Format s) Start A1 $($v)_p ep$Epoch -> $v"
python -X utf8 -u tools/probes/round_block_probe.py --checkpoint "models/alphazero_$($v)_p_ep$Epoch.pth" --recipe models/entity_g2_train.recipe.json --recipe-class base --train-list data/window_entity_g2_train.txt --val-list data/window_entity_g1_k12_val.txt --train-manifest $envManifest.FullName --out "evaluations/artifacts/round_block_posttrain_$v.json" --save-checkpoint "models/alphazero_$v.pth" --save-version $v --device cuda
if ($LASTEXITCODE -ne 0) { throw "A1 $v fehlgeschlagen ($LASTEXITCODE)" }
python -X utf8 export_onnx.py --version $v --margin-leaf-mode eu
if ($LASTEXITCODE -ne 0) { throw "Export $v fehlgeschlagen ($LASTEXITCODE)" }
python -X utf8 -u tools/probes/entity_native_margin_parity.py --checkpoints "models/alphazero_$v.pth" --out "evaluations/artifacts/entity_native_margin_parity_$v.json"
if ($LASTEXITCODE -ne 0) { throw "Paritaet $v fehlgeschlagen ($LASTEXITCODE)" }
$env:MOSAIC_ENTITY_NATIVE = "1"
$runs = @(
    @{ seed = $seedTessa; tag = "tessa"; out = "evaluations/artifacts/paired_$($v)_vs_tessa_live_s$seedTessa.json";
       args = @("--model-a", "models/alphazero_$($v)_leafeu.onnx", "--model-b", "models/alphazero_v35-b16_brierbest.onnx",
                "--name-a", $v, "--name-b", "tessa_live", "--spec-a", "models/$v.spec.json",
                "--spec-b", "models/v35-b16_brierbest.spec.json", "--max-pairs", "50") },
    @{ seed = $seedGate; tag = "gate"; out = "evaluations/artifacts/paired_gate_g1-b58_vs_$($v)_s$seedGate.json";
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
