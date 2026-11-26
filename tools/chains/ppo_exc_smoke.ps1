# Ausflugs-Lauf, Rauchtest (evaluations/PREREG_critic_excursions.md par.3): 40 Updates ab dem M-Endstand
# u03349 mit Margin-Belohnung, Ausfluegen 0,05 und Spur-Schnitt, danach u03389 gegen u03349 ohne Suche
# und die Wertkopf-Probe an u03389 (Top-3, Margin-Wert), je 200 Paare, Blockgroesse 5, Seed 20266001,
# Logs, Standard-Kennzahlen. Laeuft exklusiv, nacheinander.
# Aufruf aus dem Repo-Wurzelverzeichnis:
#   powershell -ExecutionPolicy Bypass -File tools/chains/ppo_exc_smoke.ps1
$m = "evaluations/artifacts/ppo_m"
$d = "evaluations/artifacts/ppo_exc_smoke"
Write-Host "=== Training Ausflug-Rauchtest $(Get-Date -Format s) ==="
python -X utf8 -u tools/ppo/ppo_train.py --start-checkpoint models/alphazero_entity-g1-pv.pth `
    --resume "$m/ppo_u03349.pth" --out-dir $d --n-envs 512 --updates 3390 `
    --reward margin --margin-beta 1.0 --potential-round penalty --potential-hull-w 0.25 `
    --excursion-prob 0.05 --excursion-trace-cut `
    --kl-decay-updates 25 --pool-snapshot-every 5 --checkpoint-every 10 `
    --temperature-other 0.4 --temperature-tiling 1.0 --opponent-temperature 0.4 --progress-every 1000
if ($LASTEXITCODE -ne 0) { Write-Host "ABBRUCH Training (Exit $LASTEXITCODE)"; exit 1 }
$a = "$d/ppo_u03389.pth"
Write-Host "=== Match u03389 gegen u03349 $(Get-Date -Format s) ==="
python -X utf8 -u tools/ppo/nosearch_match.py --a $a --b "$m/ppo_u03349.pth" --pairs 200 --block-size 5 `
    --n-envs 400 --seed 20266001 --name-a exc_u3389 --name-b m_u3349 --log-games --out "$d/match_u3389_vs_u3349.json"
if ($LASTEXITCODE -ne 0) { Write-Host "ABBRUCH Match"; exit 1 }
python -X utf8 tools/ppo/nosearch_standard_metrics.py "$d/match_u3389_vs_u3349.json" --out "$d/match_u3389_vs_u3349_metrics.json"
if ($LASTEXITCODE -ne 0) { Write-Host "ABBRUCH Kennzahlen Match"; exit 1 }
Write-Host "=== Wertkopf-Probe u03389 $(Get-Date -Format s) ==="
python -X utf8 -u tools/ppo/nosearch_match.py --a $a --b $a --lookahead-a --lookahead-top-k 3 --lookahead-value margin `
    --lookahead-margin-beta 1.0 --pairs 200 --block-size 5 --n-envs 400 --seed 20266001 `
    --name-a exc_u3389_la3 --name-b exc_u3389 --log-games --out "$d/lookahead_u3389_top3_vs_plain.json"
if ($LASTEXITCODE -ne 0) { Write-Host "ABBRUCH Vorausschau"; exit 1 }
python -X utf8 tools/ppo/nosearch_standard_metrics.py "$d/lookahead_u3389_top3_vs_plain.json" --out "$d/lookahead_u3389_top3_vs_plain_metrics.json"
if ($LASTEXITCODE -ne 0) { Write-Host "ABBRUCH Kennzahlen Vorausschau"; exit 1 }
Write-Host "=== fertig $(Get-Date -Format s) ==="
