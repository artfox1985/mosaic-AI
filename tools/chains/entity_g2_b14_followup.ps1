# Zweite Maschine: g2-b14 (Chip-Gedaechtnis) und sein Zwilling g2-b29 (ohne) nach beiden Trainings eines Seeds
# (PREREG_entity_g2_window.md par.5b, Absatz "g2-b14 auf dem Teilfenster"; Nutzer 2026-12-03 "Teilfenster + Kontrolle").
# Beide trainieren auf data/window_entity_g2_chipmem.txt (2.000 Dateien mit hidden_bonus_chip_kinds); Val und A1 auf
# den 40 g2-Val-Dateien (data/window_entity_g2_chipmem_val.txt), weil der Tessa-Val-Satz die Chip-Felder nicht traegt.
# Epochen nach der Auswahlregel des Arena-Stands (par.5b; Nutzer 2026-12-03 "Ja, anpassen"): g2-b29 ist Bezugspunkt
# und geht mit seiner Brier-besten Epoche; g2-b14 waehlt per tools/select_arena_epoch.py (Wert R3-R5 auf den 40
# g2-Val-Dateien nicht schlechter als b29, darunter die kleinste policy_val_loss). Faellt b14 durch (Exit 3), endet
# die Kette nach b29; "nichts gewonnen" (Exit 4) laesst A1 und Offline-Vergleich laufen, die Arena nicht.
# Je Arm: A1 mit eigenem Rezept und Manifest, Export, Paritaet (Korpus mit Chip-Feldern). Danach Offline-Vergleich b29 gegen b14 (je Arm eine Auswertung in SEINER Umgebung, gepaart ueber
# beide Artefakte) und die gespiegelte Arena A = g2-b29sN, B = g2-b14sN (400 Sims, feste 200 Paare mit
# mitgeschriebenem SPRT, --fixed-length, docs/working_rules.md: Vergleich zweier Arme; Seed 20261401 + 10 x Seed).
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
$arenaAllowed = $true
foreach ($a in $arms) {
    $v = $a.v
    $man = Get-ChildItem "models/manifest_train_$($v)_p_*.json" | Sort-Object LastWriteTime | Select-Object -Last 1
    if (-not $man) { throw "kein Trainings-Manifest fuer $($v)_p" }
    $eh = (Get-Content $man.FullName -Raw -Encoding utf8 | ConvertFrom-Json).epoch_history
    foreach ($e in $eh) { Write-Host ("  $v Epoche {0}: policy_val {1:N4}  brier {2:N4}" -f $e.epoch, [double]$e.policy_val_loss, [double]$e.value_val_brier) }
    if ($a.cls -eq "twin") {
        $epoch = [int]($eh | Sort-Object { [double]$_.value_val_brier } | Select-Object -First 1).epoch
    } else {
        $twin = "g2-b29s$Seed"
        $twinMan = Get-ChildItem "models/manifest_train_$($twin)_p_*.json" | Sort-Object LastWriteTime | Select-Object -Last 1
        python -X utf8 -u tools/select_arena_epoch.py --arm $v --reference-arm $twin --val-list $valList --candidate-env $man.FullName --reference-env $twinMan.FullName --allow-build --out "evaluations/artifacts/arena_epoch_$v.json"
        $code = $LASTEXITCODE
        if ($code -eq 3) { Write-Host "Auswahlregel: keine Epoche von $v haelt den Wert von $twin -- kein Arena-Stand, Kette endet (melden)"; exit 3 }
        if ($code -ne 0 -and $code -ne 4) { throw "Auswahlregel fehlgeschlagen ($code)" }
        if ($code -eq 4) { Write-Host "Auswahlregel: nichts gewonnen (Policy nicht unter $twin) -- A1 und Offline ja, Arena nein"; $arenaAllowed = $false }
        $epoch = [int](Get-Content "evaluations/artifacts/arena_epoch_$v.json" -Raw -Encoding utf8 | ConvertFrom-Json).chosen_epoch
    }
    $ckpt = "models/alphazero_$($v)_p_ep$epoch.pth"
    if (-not (Test-Path $ckpt)) { throw "fehlt: $ckpt" }
    if (-not (Test-Path "models/$v.spec.json")) { Copy-Item "models/g2-b01s$Seed.spec.json" "models/$v.spec.json" }
    Write-Host "=== $(Get-Date -Format s) A1 $ckpt -> $v (Manifest $($man.Name), Epoche $epoch)"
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
if (-not $arenaAllowed) { Write-Host "=== Arena entfaellt nach der Auswahlregel (nichts gewonnen)"; exit 4 }

$env:MOSAIC_ENTITY_NATIVE = "1"
$seedArena = 20261401 + 10 * $Seed
$a = "g2-b29s$Seed"; $b = "g2-b14s$Seed"
$outA = "evaluations/artifacts/paired_$($a)_vs_$($b)_s$seedArena.json"
Write-Host "=== $(Get-Date -Format s) Arena $a gegen $b Seed $seedArena"
python -X utf8 -u tools/paired_gating.py --model-a "models/alphazero_$($a)_leafeu.onnx" --model-b "models/alphazero_$($b)_leafeu.onnx" --name-a $a --name-b $b --spec-a "models/$a.spec.json" --spec-b "models/$b.spec.json" --max-pairs 200 --fixed-length --sims 400 --c-puct 1.5 --block-size 5 --h1 0.65 --seed $seedArena --threads $Threads --log-games --out $outA
Assert-Ok "Arena"
python -X utf8 -u tools/probes/arena_column_probe.py --artifact $outA --out "evaluations/artifacts/arena_columns_b14_$($b)_s$seedArena.json"
python -X utf8 -u tools/plate_points_from_arena.py $outA --block 5 --out "evaluations/artifacts/plate_points_b14_$($b)_s$seedArena.json"
Write-Host "=== $(Get-Date -Format s) Kette b14/b29 Seed $Seed fertig"
