# Stufe M, Langlauf (evaluations/PREREG_disagreement_search_teacher.md par.3 M): 800 Updates
# Margin-Belohnung ab dem P5b-Endstand u02549 (u02550-u03349), Rezept des Rauchtests
# (tools/chains/ppo_m_smoke.ps1). Danach Messpunkte u02749/u02949/u03149/u03349 gegen u02549 ohne Suche
# und die Wertkopf-Probe am Endstand (Top-3-Vorausschau mit Margin-Wert gegen ohne), je 1.000 Paare,
# Blockgroesse 5, Seed 20265901 (vorher gegrept, unbenutzt), Logs, Standard-Kennzahlen. Exklusiv.
# Aufruf aus dem Repo-Wurzelverzeichnis:
#   powershell -ExecutionPolicy Bypass -File tools/chains/ppo_m_long.ps1
# Nur Messpunkte und Probe (Training schon fertig, par.8.2):
#   powershell -ExecutionPolicy Bypass -File tools/chains/ppo_m_long.ps1 -SkipTraining
param([switch]$SkipTraining)
$p5b = "evaluations/artifacts/ppo_p5b"
$d = "evaluations/artifacts/ppo_m"
if (-not $SkipTraining) {
Write-Host "=== Training M-Langlauf $(Get-Date -Format s) ==="
python -X utf8 -u tools/ppo/ppo_train.py --start-checkpoint models/alphazero_entity-g1-pv.pth `
    --resume "$p5b/ppo_u02549.pth" --out-dir $d --n-envs 512 --updates 3350 `
    --reward margin --margin-beta 1.0 --potential-round penalty --potential-hull-w 0.25 `
    --critic-warmup-updates 5 --kl-decay-updates 25 --pool-snapshot-every 5 --checkpoint-every 25 `
    --temperature-other 0.4 --temperature-tiling 1.0 --opponent-temperature 0.4 --progress-every 1000
if ($LASTEXITCODE -ne 0) { Write-Host "ABBRUCH Training (Exit $LASTEXITCODE)"; exit 1 }
}
foreach ($u in @("02749", "02949", "03149", "03349")) {
    $out = "$d/measure_u${u}_vs_u2549.json"
    Write-Host "=== u$u $(Get-Date -Format s) ==="
    python -X utf8 -u tools/ppo/nosearch_match.py --a "$d/ppo_u$u.pth" --b "$p5b/ppo_u02549.pth" `
        --pairs 1000 --block-size 5 --n-envs 400 --seed 20265901 --name-a "m_u$u" --name-b u2549 --log-games --out $out
    if ($LASTEXITCODE -ne 0) { Write-Host "ABBRUCH u$u (Exit $LASTEXITCODE)"; exit 1 }
    python -X utf8 tools/ppo/nosearch_standard_metrics.py $out --out "$d/measure_u${u}_vs_u2549_metrics.json"
    if ($LASTEXITCODE -ne 0) { Write-Host "ABBRUCH Kennzahlen u$u"; exit 1 }
}
$a = "$d/ppo_u03349.pth"
Write-Host "=== Wertkopf-Probe u03349 $(Get-Date -Format s) ==="
python -X utf8 -u tools/ppo/nosearch_match.py --a $a --b $a --lookahead-a --lookahead-top-k 3 --lookahead-value margin `
    --lookahead-margin-beta 1.0 --pairs 1000 --block-size 5 --n-envs 400 --seed 20265901 `
    --name-a m_u3349_la3 --name-b m_u3349 --log-games --out "$d/lookahead_u3349_top3_vs_plain.json"
if ($LASTEXITCODE -ne 0) { Write-Host "ABBRUCH Vorausschau"; exit 1 }
python -X utf8 tools/ppo/nosearch_standard_metrics.py "$d/lookahead_u3349_top3_vs_plain.json" --out "$d/lookahead_u3349_top3_vs_plain_metrics.json"
if ($LASTEXITCODE -ne 0) { Write-Host "ABBRUCH Kennzahlen Vorausschau"; exit 1 }
Write-Host "=== fertig $(Get-Date -Format s) ==="
