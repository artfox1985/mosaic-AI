# Ausflugs-Lauf, Langlauf (evaluations/PREREG_critic_excursions.md par.3): 800 Updates ab dem M-Endstand
# u03349 (u03350-u04149), Margin-Belohnung, Ausfluege 0,05 mit Spur-Schnitt. Danach Messpunkte
# u03549/u03749/u03949/u04149 gegen u03349 ohne Suche und die Wertkopf-Probe an u04149 (Top-3,
# Margin-Wert), je 1.000 Paare, Blockgroesse 5, Seed 20266101, Logs, Standard-Kennzahlen. Exklusiv,
# Start im Terminal-Tab.
# Aufruf aus dem Repo-Wurzelverzeichnis:
#   powershell -ExecutionPolicy Bypass -File tools/chains/ppo_exc_long.ps1
# Nur Messpunkte und Probe (Training schon fertig):
#   powershell -ExecutionPolicy Bypass -File tools/chains/ppo_exc_long.ps1 -SkipTraining
param([switch]$SkipTraining)
$m = "evaluations/artifacts/ppo_m"
$d = "evaluations/artifacts/ppo_exc"
if (-not $SkipTraining) {
Write-Host "=== Training Ausflug-Langlauf $(Get-Date -Format s) ==="
python -X utf8 -u tools/ppo/ppo_train.py --start-checkpoint models/alphazero_entity-g1-pv.pth `
    --resume "$m/ppo_u03349.pth" --out-dir $d --n-envs 512 --updates 4150 `
    --reward margin --margin-beta 1.0 --potential-round penalty --potential-hull-w 0.25 `
    --excursion-prob 0.05 --excursion-trace-cut --kl-decay-updates 25 --pool-snapshot-every 5 --checkpoint-every 25 `
    --temperature-other 0.4 --temperature-tiling 1.0 --opponent-temperature 0.4 --progress-every 1000
if ($LASTEXITCODE -ne 0) { Write-Host "ABBRUCH Training (Exit $LASTEXITCODE)"; exit 1 }
}
foreach ($u in @("03549", "03749", "03949", "04149")) {
    $out = "$d/measure_u${u}_vs_u3349.json"
    Write-Host "=== u$u $(Get-Date -Format s) ==="
    python -X utf8 -u tools/ppo/nosearch_match.py --a "$d/ppo_u$u.pth" --b "$m/ppo_u03349.pth" `
        --pairs 1000 --block-size 5 --n-envs 400 --seed 20266101 --name-a "exc_u$u" --name-b m_u3349 --log-games --out $out
    if ($LASTEXITCODE -ne 0) { Write-Host "ABBRUCH u$u (Exit $LASTEXITCODE)"; exit 1 }
    python -X utf8 tools/ppo/nosearch_standard_metrics.py $out --out "$d/measure_u${u}_vs_u3349_metrics.json"
    if ($LASTEXITCODE -ne 0) { Write-Host "ABBRUCH Kennzahlen u$u"; exit 1 }
}
$a = "$d/ppo_u04149.pth"
Write-Host "=== Wertkopf-Probe u04149 $(Get-Date -Format s) ==="
python -X utf8 -u tools/ppo/nosearch_match.py --a $a --b $a --lookahead-a --lookahead-top-k 3 --lookahead-value margin `
    --lookahead-margin-beta 1.0 --pairs 1000 --block-size 5 --n-envs 400 --seed 20266101 `
    --name-a exc_u4149_la3 --name-b exc_u4149 --log-games --out "$d/lookahead_u4149_top3_vs_plain.json"
if ($LASTEXITCODE -ne 0) { Write-Host "ABBRUCH Vorausschau"; exit 1 }
python -X utf8 tools/ppo/nosearch_standard_metrics.py "$d/lookahead_u4149_top3_vs_plain.json" --out "$d/lookahead_u4149_top3_vs_plain_metrics.json"
if ($LASTEXITCODE -ne 0) { Write-Host "ABBRUCH Kennzahlen Vorausschau"; exit 1 }
Write-Host "=== fertig $(Get-Date -Format s) ==="
