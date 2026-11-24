# PPO-P2, langer Lauf (evaluations/PREREG_ppo_entity_training.md par.5, vorregistriert 2026-11-24).
# Setzt P1 Lauf 2 ab Update 149 fort (Gewichte, Optimizer, Pool), Rezept wie Lauf 2
# (512 Partien je Update), bis Update 949 = 800 weitere Updates, 409.600 Partien.
# Aufruf aus dem Repo-Wurzelverzeichnis:
#   powershell -ExecutionPolicy Bypass -File tools/chains/ppo_p2.ps1
$out = "evaluations/artifacts/ppo_p2"
Write-Host "=== PPO-P2 $(Get-Date -Format s) ==="
python -X utf8 -u tools/ppo/ppo_train.py --start-checkpoint models/alphazero_entity-g1-pv.pth --resume evaluations/artifacts/ppo_p1_run2/ppo_u00149.pth --out-dir $out --n-envs 512 --updates 950 --kl-decay-updates 25 --pool-snapshot-every 5 --checkpoint-every 25 --temperature-other 0.4 --temperature-tiling 1.0 --opponent-temperature 0.4 --progress-every 1000
if ($LASTEXITCODE -ne 0) { Write-Host "ABBRUCH Training (Exit $LASTEXITCODE)"; exit 1 }
Write-Host "=== fertig $(Get-Date -Format s) ==="
