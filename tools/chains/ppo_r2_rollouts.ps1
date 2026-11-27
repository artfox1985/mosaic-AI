# Geschwister-Rollouts R2 (evaluations/PREREG_coupled_sibling_rollouts.md par.3 R2, par.8.4): ab u03349
# drei Arme mit dem Rezept models/ppo_entity.recipe.json, Seed 1 wie M.
#   1. Rollout-Arm: 200 Updates (u03350-u03549), Rollout-Lehrer p 0,25 %, K 8, Top-3.
#   2. K1 (gleiche Updates): 200 Updates reines PPO.
#   3. K2 (gleiche Wanduhr): K1 fortgesetzt ab u03549 bis zur Updatezahl, die in die gemessene Wanduhr
#      des Rollout-Arms passt (Wanduhr Arm / Wanduhr je K1-Update, abgerundet auf volle 25).
# Danach Arm gegen K1 und Arm gegen K2 ohne Suche (je 1.000 Paare, Blockgroesse 5, Seed 20266401,
# Logs, Standard-Kennzahlen) und die Wertkopf-Probe an allen drei Endstaenden. Exklusiv,
# Start im Terminal-Tab.
# Aufruf aus dem Repo-Wurzelverzeichnis:
#   powershell -ExecutionPolicy Bypass -File tools/chains/ppo_r2_rollouts.ps1
param([switch]$SkipTraining)
$m = "evaluations/artifacts/ppo_m"
$ra = "evaluations/artifacts/ppo_r2_rollout"
$k1 = "evaluations/artifacts/ppo_r2_k1"
$k2 = "evaluations/artifacts/ppo_r2_k2"
$recipe = "models/ppo_entity.recipe.json"
if (-not $SkipTraining) {
    Write-Host "=== Rollout-Arm $(Get-Date -Format s) ==="
    python -X utf8 -u tools/ppo/ppo_train.py --recipe $recipe --resume "$m/ppo_u03349.pth" --out-dir $ra `
        --updates 3550 --rollout-teacher-prob 0.0025 --rollout-teacher-k 8 --rollout-teacher-top-k 3
    if ($LASTEXITCODE -ne 0) { Write-Host "ABBRUCH Rollout-Arm (Exit $LASTEXITCODE)"; exit 1 }
    Write-Host "=== K1 $(Get-Date -Format s) ==="
    python -X utf8 -u tools/ppo/ppo_train.py --recipe $recipe --resume "$m/ppo_u03349.pth" --out-dir $k1 --updates 3550
    if ($LASTEXITCODE -ne 0) { Write-Host "ABBRUCH K1 (Exit $LASTEXITCODE)"; exit 1 }
}
$k2end = python -X utf8 -c "import json; a=json.load(open('$ra/ppo_manifest.json',encoding='utf-8'))['laufzeit']['wanduhr_s']; b=json.load(open('$k1/ppo_manifest.json',encoding='utf-8'))['laufzeit']['wanduhr_s']/200; n=int(a/b)//25*25; print(3350+n)"
if ($LASTEXITCODE -ne 0) { Write-Host "ABBRUCH K2-Laenge"; exit 1 }
$k2last = "{0:D5}" -f ([int]$k2end - 1)
Write-Host "=== K2 bis Update $k2end (Endstand u$k2last) $(Get-Date -Format s) ==="
if (-not $SkipTraining) {
    python -X utf8 -u tools/ppo/ppo_train.py --recipe $recipe --resume "$k1/ppo_u03549.pth" --out-dir $k2 --updates $k2end
    if ($LASTEXITCODE -ne 0) { Write-Host "ABBRUCH K2 (Exit $LASTEXITCODE)"; exit 1 }
}
$a = "$ra/ppo_u03549.pth"
$pairs = @(@("k1", "$k1/ppo_u03549.pth"), @("k2", "$k2/ppo_u$k2last.pth"))
foreach ($p in $pairs) {
    $name = $p[0]; $b = $p[1]
    $out = "$ra/measure_rollout_vs_$name.json"
    Write-Host "=== Arm gegen $name $(Get-Date -Format s) ==="
    python -X utf8 -u tools/ppo/nosearch_match.py --a $a --b $b --pairs 1000 --block-size 5 --n-envs 400 `
        --seed 20266401 --name-a r2_rollout --name-b "r2_$name" --log-games --out $out
    if ($LASTEXITCODE -ne 0) { Write-Host "ABBRUCH Messung $name (Exit $LASTEXITCODE)"; exit 1 }
    python -X utf8 tools/ppo/nosearch_standard_metrics.py $out --out "$ra/measure_rollout_vs_${name}_metrics.json"
    if ($LASTEXITCODE -ne 0) { Write-Host "ABBRUCH Kennzahlen $name"; exit 1 }
}
$probes = @(@("rollout", $a), @("k1", "$k1/ppo_u03549.pth"), @("k2", "$k2/ppo_u$k2last.pth"))
foreach ($p in $probes) {
    $name = $p[0]; $c = $p[1]
    $out = "$ra/lookahead_${name}_top3_vs_plain.json"
    Write-Host "=== Wertkopf-Probe $name $(Get-Date -Format s) ==="
    python -X utf8 -u tools/ppo/nosearch_match.py --a $c --b $c --lookahead-a --lookahead-top-k 3 --lookahead-value margin `
        --lookahead-margin-beta 1.0 --pairs 1000 --block-size 5 --n-envs 400 --seed 20266401 `
        --name-a "r2_${name}_la3" --name-b "r2_$name" --log-games --out $out
    if ($LASTEXITCODE -ne 0) { Write-Host "ABBRUCH Probe $name"; exit 1 }
    python -X utf8 tools/ppo/nosearch_standard_metrics.py $out --out "$ra/lookahead_${name}_top3_vs_plain_metrics.json"
    if ($LASTEXITCODE -ne 0) { Write-Host "ABBRUCH Kennzahlen Probe $name"; exit 1 }
}
Write-Host "=== fertig $(Get-Date -Format s) ==="
