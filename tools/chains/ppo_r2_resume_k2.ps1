# Geschwister-Rollouts R2: Fortsetzung nach der Pause vom 2026-11-27 (K2 bei Checkpoint u03724
# angehalten, Maschine fuer einen fremden Lauf freigegeben). K2 laeuft ab u03724 bis zum von der Kette
# bestimmten Ende 3875 weiter (Optimizer-Zustand steckt im Checkpoint, ppo_train.py:871/334), danach
# die Messungen ueber ppo_r2_rollouts.ps1 -SkipTraining (rechnet das K2-Ende aus denselben Manifesten
# nach). Aufruf aus dem Repo-Wurzelverzeichnis:
#   powershell -ExecutionPolicy Bypass -File tools/chains/ppo_r2_resume_k2.ps1
$k2 = "evaluations/artifacts/ppo_r2_k2"
Write-Host "=== K2-Fortsetzung ab u03724 $(Get-Date -Format s) ==="
python -X utf8 -u tools/ppo/ppo_train.py --recipe models/ppo_entity.recipe.json --resume "$k2/ppo_u03724.pth" `
    --out-dir $k2 --updates 3875
if ($LASTEXITCODE -ne 0) { Write-Host "ABBRUCH K2-Fortsetzung (Exit $LASTEXITCODE)"; exit 1 }
powershell -ExecutionPolicy Bypass -File tools/chains/ppo_r2_rollouts.ps1 -SkipTraining
