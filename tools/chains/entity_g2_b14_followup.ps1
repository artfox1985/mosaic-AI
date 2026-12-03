# Zweite Maschine: g2-b14 (Chip-Gedaechtnis) und sein Zwilling g2-b29 (ohne) nach beiden Trainings eines Seeds
# (PREREG_entity_g2_window.md par.5b, Absatz "g2-b14 auf dem Teilfenster"; Nutzer 2026-12-03 "Teilfenster + Kontrolle").
# Beide trainieren auf data/window_entity_g2_chipmem.txt (2.000 Dateien mit hidden_bonus_chip_kinds); Val und A1 auf
# den 40 g2-Val-Dateien (data/window_entity_g2_chipmem_val.txt), weil der Tessa-Val-Satz die Chip-Felder nicht traegt.
# Je Arm: Epoche = Brier-Minimum (wie g2-b01), A1 mit eigenem Rezept und Manifest, Export, Paritaet (Korpus mit
# Chip-Feldern). Danach Offline-Vergleich b29 gegen b14 (je Arm eine Auswertung in SEINER Umgebung, gepaart ueber
# beide Artefakte) und die gespiegelte Arena A = g2-b29sN, B = g2-b14sN (Stammdatei par.4m: 400 Sims, Deckel 200
# Paare, SPRT mit Fruehstopp; Seed 20261401 + 10 x Seed).
# Start im Terminal-Tab, ohne Pipe und ohne Umleitung:  & .\tools\chains\entity_g2_b14_followup.ps1 -Seed 1
param([Parameter(Mandatory = $true)][ValidateSet(1, 2)][int]$Seed, [int]$Threads = 14, [switch]$SkipArena)
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
function Assert-Ok($what) { if ($LASTEXITCODE -ne 0) { throw "$what fehlgeschlagen ($LASTEXITCODE)" } }
$valList = "data/window_entity_g2_chipmem_val.txt"
$trainList = "data/window_entity_g2_chipmem_train.txt"
foreach ($f in @($valList, $trainList)) { if (-not (Test-Path $f)) { throw "fehlt: $f (python tools/build_window_entity_g2_chipmem.py)" } }
$corpus = "data/selfplay_g1-b58-policy_*.pkl"
$arms = @(@{ v = "g2-b29s$Seed"; cls = "twin" }, @{ v = "g2-b14s$Seed"; cls = "chipmem" })
$evals = @()
foreach ($a in $arms) {
    $v = $a.v
    $man = Get-ChildItem "models/manifest_train_$($v)_p_*.json" | Sort-Object LastWriteTime | Select-Object -Last 1
    if (-not $man) { throw "kein Trainings-Manifest fuer $($v)_p" }
    $eh = (Get-Content $man.FullName -Raw -Encoding utf8 | ConvertFrom-Json).epoch_history
    foreach ($e in $eh) { Write-Host ("  $v Epoche {0}: policy_val {1:N4}  brier {2:N4}" -f $e.epoch, [double]$e.policy_val_loss, [double]$e.value_val_brier) }
    $epoch = [int]($eh | Sort-Object { [double]$_.value_val_brier } | Select-Object -First 1).epoch
    $ckpt = "models/alphazero_$($v)_p_ep$epoch.pth"
    if (-not (Test-Path $ckpt)) { throw "fehlt: $ckpt" }
    if (-not (Test-Path "models/$v.spec.json")) { Copy-Item "models/g2-b01s$Seed.spec.json" "models/$v.spec.json" }
    Write-Host "=== $(Get-Date -Format s) A1 $ckpt -> $v (Manifest $($man.Name), Brier-Minimum Epoche $epoch)"
    python -X utf8 -u tools/probes/round_block_probe.py --checkpoint $ckpt --recipe models/entity_g2_b14.recipe.json --recipe-class $a.cls --train-list $trainList --val-list $valList --out "evaluations/artifacts/round_block_posttrain_$v.json" --save-checkpoint "models/alphazero_$v.pth" --save-version $v --device cuda
    Assert-Ok "A1 $v (bei Abbruch NICHT reparieren, Log melden)"
    python -X utf8 export_onnx.py --version $v --margin-leaf-mode eu
    Assert-Ok "Export $v"
    python -X utf8 -u tools/probes/entity_native_margin_parity.py --checkpoints "models/alphazero_$v.pth" --corpus-glob $corpus --out "evaluations/artifacts/entity_native_margin_parity_$v.json"
    Assert-Ok "Paritaet $v"
    # Offline-Auswertung in der Umgebung DIESES Arms (ein Lauf kennt nur eine Umgebung; 890 und 920 lassen sich
    # nicht aus demselben Vektor schneiden)
    $out = "evaluations/artifacts/$($v)_g2val_eval.json"
    python -X utf8 -u tools/checkpoint_val_eval.py --checkpoints "models/alphazero_$v.pth" --val-list $valList --train-manifest $man.FullName --allow-build --device cuda --out $out
    Assert-Ok "Val-Auswertung $v"
    $evals += $out
}
$pair = "g2-b29s$($Seed):g2-b14s$Seed"
python -X utf8 tools/probes/dose_curve_pairs.py --artifact $evals[0] $evals[1] --check-half --pairs $pair --out "evaluations/artifacts/b14s$($Seed)_vs_b29_pairs_checkhalf.json"
Assert-Ok "Paare Pruefhaelfte"
python -X utf8 tools/probes/dose_curve_pairs.py --artifact $evals[0] $evals[1] --pairs $pair --out "evaluations/artifacts/b14s$($Seed)_vs_b29_pairs_all.json"
Assert-Ok "Paare alle"
if ($SkipArena) { Write-Host "=== Arena uebersprungen (-SkipArena)"; exit 0 }

$env:MOSAIC_ENTITY_NATIVE = "1"
$seedArena = 20261401 + 10 * $Seed
$a = "g2-b29s$Seed"; $b = "g2-b14s$Seed"
$outA = "evaluations/artifacts/paired_$($a)_vs_$($b)_s$seedArena.json"
Write-Host "=== $(Get-Date -Format s) Arena $a gegen $b Seed $seedArena"
python -X utf8 -u tools/paired_gating.py --model-a "models/alphazero_$($a)_leafeu.onnx" --model-b "models/alphazero_$($b)_leafeu.onnx" --name-a $a --name-b $b --spec-a "models/$a.spec.json" --spec-b "models/$b.spec.json" --max-pairs 200 --sims 400 --c-puct 1.5 --block-size 5 --h1 0.65 --seed $seedArena --threads $Threads --log-games --out $outA
Assert-Ok "Arena"
python -X utf8 -u tools/probes/arena_column_probe.py --artifact $outA --out "evaluations/artifacts/arena_columns_b14_$($b)_s$seedArena.json"
python -X utf8 -u tools/plate_points_from_arena.py $outA --block 5 --out "evaluations/artifacts/plate_points_b14_$($b)_s$seedArena.json"
Write-Host "=== $(Get-Date -Format s) Kette b14/b29 Seed $Seed fertig"
