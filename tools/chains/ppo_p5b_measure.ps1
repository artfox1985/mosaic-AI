# PPO-P5b Messpunkte (evaluations/PREREG_ppo_entity_training.md par.5 P5, Verlaengerung): wartet auf das
# Ende des Langlaufs, dann u01949/u02149/u02349/u02549 gegen u01749 (P5-Endstand) ohne Suche, je 1.000
# Paare, Blockgroesse 5, Seed 20265401, Logs und Standard-Kennzahlen. Laeuft NACH dem Training (exklusiv).
# Aufruf aus dem Repo-Wurzelverzeichnis:
#   powershell -ExecutionPolicy Bypass -File tools/chains/ppo_p5b_measure.ps1
$d = "evaluations/artifacts/ppo_p5b"
$ref = "evaluations/artifacts/ppo_p5/ppo_u01749.pth"
Write-Host "warte auf $d/ppo_final.pth (Ende des Langlaufs) $(Get-Date -Format s)"
while (-not (Test-Path "$d/ppo_final.pth") -or -not (Test-Path "$d/ppo_u02549.pth")) { Start-Sleep -Seconds 120 }
Start-Sleep -Seconds 60
foreach ($u in @("01949", "02149", "02349", "02549")) {
    $out = "$d/measure_u${u}_vs_u1749.json"
    Write-Host "=== u$u $(Get-Date -Format s) ==="
    python -X utf8 -u tools/ppo/nosearch_match.py --a "$d/ppo_u$u.pth" --b $ref `
        --pairs 1000 --block-size 5 --n-envs 400 --seed 20265401 --name-a "p5b_u$u" --name-b u1749 --log-games --out $out
    if ($LASTEXITCODE -ne 0) { Write-Host "ABBRUCH u$u (Exit $LASTEXITCODE)"; exit 1 }
    python -X utf8 tools/ppo/nosearch_standard_metrics.py $out --out "$d/measure_u${u}_vs_u1749_metrics.json"
    if ($LASTEXITCODE -ne 0) { Write-Host "ABBRUCH Kennzahlen u$u"; exit 1 }
}
Write-Host "=== fertig $(Get-Date -Format s) ==="
