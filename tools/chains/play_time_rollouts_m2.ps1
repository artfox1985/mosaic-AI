# M2 der Rollouts zur Spielzeit (PREREG_play_time_rollouts.md par.4, Nutzer-Entscheid 2026-11-28:
# M2 ohne vorheriges M1). Kandidat ppo_k2_cont/ppo_u04374.pth mit Rollouts (Top-3, K 8) gegen
# Tessa @400, SPRT p0 0,5 / p1 0,65, alpha = beta = 0,05, Deckel 200 Paare je Seed, Seeds
# 20266604 und 20266605, 40 Umgebungen, Logs, Kennzahlen, Geschwister-Daten je Seed.
# Exklusiv, Start im Terminal-Tab. Aufruf aus dem Repo-Wurzelverzeichnis:
#   powershell -ExecutionPolicy Bypass -File tools/chains/play_time_rollouts_m2.ps1
$cand = "evaluations/artifacts/ppo_k2_cont/ppo_u04374.pth"
$dir = "evaluations/artifacts/play_time_rollouts"
New-Item -ItemType Directory -Force $dir | Out-Null
foreach ($s in @(20266604, 20266605)) {
    $out = "$dir/m2_u04374_rollouts_vs_tessa_seed$s.json"
    Write-Host "=== M2 Seed $s $(Get-Date -Format s) ==="
    python -X utf8 -u tools/ppo/nosearch_match.py --a $cand --b models/alphazero_v35-b16_brierbest.onnx --b-tessa `
        --b-spec models/v35-b16_brierbest.spec.json --b-sims 400 --b-c-puct 1.5 --sprt --pairs 200 --block-size 5 `
        --n-envs 40 --seed $s --name-a ppo_u4374_ro --name-b tessa --log-games `
        --rollouts-a --rollout-top-k 3 --rollout-k 8 --rollout-sibling-log "$dir/m2_siblings_seed$s.npz" --out $out
    if ($LASTEXITCODE -ne 0) { Write-Host "ABBRUCH M2 Seed $s (Exit $LASTEXITCODE)"; exit 1 }
    python -X utf8 tools/ppo/nosearch_standard_metrics.py $out --out "$dir/m2_u04374_rollouts_vs_tessa_seed${s}_metrics.json"
    if ($LASTEXITCODE -ne 0) { Write-Host "ABBRUCH Kennzahlen M2 Seed $s"; exit 1 }
}
Write-Host "=== fertig $(Get-Date -Format s) ==="
