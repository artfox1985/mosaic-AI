# Vorab-Messung g3, Teil (b) (PREREG_entity_g3_window.md par.13.4, Sims-Messung): Divergenz Netz gegen Suche je
# Sims-Stufe, aus denselben Lehrer-Records wie Teil (a) (Klassen g2-b90s1-sims-tN und g2-b90s1-sims-t2N, je 100
# Partien, Netz g2-b87s1). Rohes Netz = Hauptkopf des Checkpoints; in R1-R4 spielt die Suche mit den Rundenbloecken,
# der Wert-Vergleich dort misst also Hauptkopf gegen Blocksuche (Lesart im Bericht).
# Laeuft auf cuda. Aufruf aus dem Projektordner: pwsh -NoProfile -File tools/chains/entity_g3_divergence_sims.ps1
$ErrorActionPreference = "Stop"
$files = @(Get-ChildItem data -Filter "selfplay_g2-b90s1-sims-t*N_*.pkl" | ForEach-Object { $_.Name })
Write-Host "Dateien: $($files.Count)"
python -X utf8 -u tools/probes/net_search_divergence.py --checkpoint models/alphazero_g2-b87s1.pth --train-manifest models/manifest_train_g2-b25s1_p_20261203_163844.json --files $files --classes g2-b90s1-sims-tN g2-b90s1-sims-t2N --class-prefix selfplay_ --margin-leaf-mode eu --u-brier --device cuda --allow-build --out evaluations/artifacts/g3_sims_divergence_N_vs_2N.json
if ($LASTEXITCODE -ne 0) { Write-Host "Divergenz endete mit Code $LASTEXITCODE"; exit $LASTEXITCODE }
Write-Host "=== Divergenz fertig ==="
