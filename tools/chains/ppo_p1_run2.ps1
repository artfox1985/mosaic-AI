# PPO-P1, zweiter Lauf (evaluations/PREREG_ppo_entity_training.md par.5, vorregistriert 2026-11-24).
# Gleiche Partienzahl wie Lauf 1 (76.800), doppelt so viele Partien je Update (512 statt 256);
# alle in Updates gezaehlten Fristen halbiert, damit sie in PARTIEN gleich bleiben.
# Aufruf aus dem Repo-Wurzelverzeichnis:
#   powershell -ExecutionPolicy Bypass -File tools/chains/ppo_p1_run2.ps1
$out = "evaluations/artifacts/ppo_p1_run2"
Write-Host "=== PPO-P1 Lauf 2 $(Get-Date -Format s) ==="
python -X utf8 -u tools/ppo/ppo_train.py --start-checkpoint models/alphazero_entity-g1-pv.pth --out-dir $out --n-envs 512 --updates 150 --kl-decay-updates 25 --pool-snapshot-every 5 --checkpoint-every 5 --temperature-other 0.4 --temperature-tiling 1.0 --opponent-temperature 0.4 --progress-every 1000
if ($LASTEXITCODE -ne 0) { Write-Host "ABBRUCH Training (Exit $LASTEXITCODE)"; exit 1 }
Write-Host "=== fertig $(Get-Date -Format s) ==="
