# Nachtprogramm 2026-11-27/28 nach R2 (PREREG_coupled_sibling_rollouts.md par.8.5: Rollout-Lehrer
# traegt nicht gegen K2, also K2 als Kandidat; PREREG_ppo_entity_training.md par.9.12).
#   1. P3: K2-Endstand ohne Suche gegen Tessa @400, SPRT p0 0,5 / p1 0,65, alpha = beta = 0,05,
#      Deckel 200 Paare je Seed, Seeds 20266501 und 20266502, 40 Umgebungen, Logs, Kennzahlen.
#   2. Weitertraining der reinen PPO-Linie ab ppo_r2_k2/ppo_u03874.pth, 500 Updates (bis u04374),
#      Rezept models/ppo_entity.recipe.json.
#   3. Fortschrittsmatch u04374 gegen u03874 ohne Suche, 1.000 Paare, Blockgroesse 5, Seed 20266503.
# Exklusiv, Start im Terminal-Tab. Aufruf aus dem Repo-Wurzelverzeichnis:
#   powershell -ExecutionPolicy Bypass -File tools/chains/ppo_night_p3_continue.ps1
$cand = "evaluations/artifacts/ppo_r2_k2/ppo_u03874.pth"
$p3 = "evaluations/artifacts/ppo_p3_k2"
$cont = "evaluations/artifacts/ppo_k2_cont"
$recipe = "models/ppo_entity.recipe.json"
New-Item -ItemType Directory -Force $p3 | Out-Null
foreach ($s in @(20266501, 20266502)) {
    $out = "$p3/p3_k2_u03874_vs_tessa_seed$s.json"
    Write-Host "=== P3 Seed $s $(Get-Date -Format s) ==="
    python -X utf8 -u tools/ppo/nosearch_match.py --a $cand --b models/alphazero_v35-b16_brierbest.onnx --b-tessa `
        --b-spec models/v35-b16_brierbest.spec.json --b-sims 400 --b-c-puct 1.5 --sprt --pairs 200 --block-size 5 `
        --n-envs 40 --seed $s --name-a ppo_k2_u3874 --name-b tessa --log-games --out $out
    if ($LASTEXITCODE -ne 0) { Write-Host "ABBRUCH P3 Seed $s (Exit $LASTEXITCODE)"; exit 1 }
    python -X utf8 tools/ppo/nosearch_standard_metrics.py $out --out "$p3/p3_k2_u03874_vs_tessa_seed${s}_metrics.json"
    if ($LASTEXITCODE -ne 0) { Write-Host "ABBRUCH Kennzahlen P3 Seed $s"; exit 1 }
}
Write-Host "=== Weitertraining ab u03874 $(Get-Date -Format s) ==="
python -X utf8 -u tools/ppo/ppo_train.py --recipe $recipe --resume $cand --out-dir $cont --updates 4375
if ($LASTEXITCODE -ne 0) { Write-Host "ABBRUCH Weitertraining (Exit $LASTEXITCODE)"; exit 1 }
$out = "$cont/measure_u04374_vs_u03874.json"
Write-Host "=== Fortschrittsmatch $(Get-Date -Format s) ==="
python -X utf8 -u tools/ppo/nosearch_match.py --a "$cont/ppo_u04374.pth" --b $cand --pairs 1000 --block-size 5 `
    --n-envs 400 --seed 20266503 --name-a ppo_u4374 --name-b ppo_u3874 --log-games --out $out
if ($LASTEXITCODE -ne 0) { Write-Host "ABBRUCH Fortschrittsmatch (Exit $LASTEXITCODE)"; exit 1 }
python -X utf8 tools/ppo/nosearch_standard_metrics.py $out --out "$cont/measure_u04374_vs_u03874_metrics.json"
Write-Host "=== fertig $(Get-Date -Format s) ==="
