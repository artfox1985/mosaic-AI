# PPO-P5 Messpunkte (evaluations/PREREG_ppo_entity_training.md par.5, P5): wartet auf den letzten
# Checkpoint des Langlaufs, dann u01149/u01349/u01549/u01749 gegen u00949 ohne Suche, je 1.000 Paare,
# Blockgroesse 5, Seed 20265401, Logs und Standard-Kennzahlen. Laeuft NACH dem Training (exklusiv).
# Aufruf aus dem Repo-Wurzelverzeichnis:
#   powershell -ExecutionPolicy Bypass -File tools/chains/ppo_p5_measure.ps1
$d = "evaluations/artifacts/ppo_p5"
$last = "$d/ppo_manifest.json"
Write-Host "warte auf $last (Ende des Langlaufs) $(Get-Date -Format s)"
while (-not (Test-Path $last) -or -not (Test-Path "$d/ppo_u01749.pth")) { Start-Sleep -Seconds 120 }
Start-Sleep -Seconds 60
foreach ($u in @("01149", "01349", "01549", "01749")) {
    $out = "$d/measure_u${u}_vs_u949.json"
    Write-Host "=== u$u $(Get-Date -Format s) ==="
    python -X utf8 -u tools/ppo/nosearch_match.py --a "$d/ppo_u$u.pth" --b evaluations/artifacts/ppo_p2/ppo_u00949.pth `
        --pairs 1000 --block-size 5 --n-envs 400 --seed 20265401 --name-a "p5_u$u" --name-b u949 --log-games --out $out
    if ($LASTEXITCODE -ne 0) { Write-Host "ABBRUCH u$u (Exit $LASTEXITCODE)"; exit 1 }
    python -X utf8 tools/ppo/nosearch_standard_metrics.py $out --out "$d/measure_u${u}_vs_u949_metrics.json"
    if ($LASTEXITCODE -ne 0) { Write-Host "ABBRUCH Kennzahlen u$u"; exit 1 }
}
Write-Host "=== fertig $(Get-Date -Format s) ==="
