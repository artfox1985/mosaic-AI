# Stufe M, Rauchtest (evaluations/PREREG_disagreement_search_teacher.md par.3 M): wartet, bis die
# P5b-Messpunkte fertig sind, dann 40 Updates Margin-Belohnung ab dem P5b-Endstand u02549 (Rezept wie
# P5b, dazu --reward margin --margin-beta 1.0, Kritiker-Aufwaermen 5), danach u02589 gegen u02549 ohne
# Suche und die Wertkopf-Probe (Top-3-Vorausschau mit Margin-Wert gegen ohne), je 200 Paare,
# Blockgroesse 5, Seed 20265801, Logs, Standard-Kennzahlen. Laeuft exklusiv, nacheinander.
# Aufruf aus dem Repo-Wurzelverzeichnis:
#   powershell -ExecutionPolicy Bypass -File tools/chains/ppo_m_smoke.ps1
$p5b = "evaluations/artifacts/ppo_p5b"
$d = "evaluations/artifacts/ppo_m_smoke"
$gate = "$p5b/measure_u02549_vs_u1749_metrics.json"
Write-Host "warte auf $gate (Ende der P5b-Messpunkte) $(Get-Date -Format s)"
while (-not (Test-Path $gate)) { Start-Sleep -Seconds 120 }
Start-Sleep -Seconds 60
Write-Host "=== Training M-Rauchtest $(Get-Date -Format s) ==="
python -X utf8 -u tools/ppo/ppo_train.py --start-checkpoint models/alphazero_entity-g1-pv.pth `
    --resume "$p5b/ppo_u02549.pth" --out-dir $d --n-envs 512 --updates 2590 `
    --reward margin --margin-beta 1.0 --potential-round penalty --potential-hull-w 0.25 `
    --critic-warmup-updates 5 --kl-decay-updates 25 --pool-snapshot-every 5 --checkpoint-every 10 `
    --temperature-other 0.4 --temperature-tiling 1.0 --opponent-temperature 0.4 --progress-every 1000
if ($LASTEXITCODE -ne 0) { Write-Host "ABBRUCH Training (Exit $LASTEXITCODE)"; exit 1 }
$a = "$d/ppo_u02589.pth"
Write-Host "=== Match u02589 gegen u02549 $(Get-Date -Format s) ==="
python -X utf8 -u tools/ppo/nosearch_match.py --a $a --b "$p5b/ppo_u02549.pth" --pairs 200 --block-size 5 `
    --n-envs 400 --seed 20265801 --name-a m_u2589 --name-b u2549 --log-games --out "$d/match_u2589_vs_u2549.json"
if ($LASTEXITCODE -ne 0) { Write-Host "ABBRUCH Match"; exit 1 }
python -X utf8 tools/ppo/nosearch_standard_metrics.py "$d/match_u2589_vs_u2549.json" --out "$d/match_u2589_vs_u2549_metrics.json"
if ($LASTEXITCODE -ne 0) { Write-Host "ABBRUCH Kennzahlen Match"; exit 1 }
Write-Host "=== Wertkopf-Probe: u02589 mit Margin-Vorausschau gegen ohne $(Get-Date -Format s) ==="
python -X utf8 -u tools/ppo/nosearch_match.py --a $a --b $a --lookahead-a --lookahead-top-k 3 --lookahead-value margin `
    --lookahead-margin-beta 1.0 --pairs 200 --block-size 5 --n-envs 400 --seed 20265801 `
    --name-a m_u2589_la3 --name-b m_u2589 --log-games --out "$d/lookahead_u2589_top3_vs_plain.json"
if ($LASTEXITCODE -ne 0) { Write-Host "ABBRUCH Vorausschau"; exit 1 }
python -X utf8 tools/ppo/nosearch_standard_metrics.py "$d/lookahead_u2589_top3_vs_plain.json" --out "$d/lookahead_u2589_top3_vs_plain_metrics.json"
if ($LASTEXITCODE -ne 0) { Write-Host "ABBRUCH Kennzahlen Vorausschau"; exit 1 }
Write-Host "=== fertig $(Get-Date -Format s) ==="
