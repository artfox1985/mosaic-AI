# Rueckblick zur g3-Vorbereitung (PREREG_entity_g3_window.md par.13.4, Sims-Messung Teil c):
# Nachrechnung je Policy-Epoche (Nutzer 2026-12-11: "Ja, nachrechnen"): nimmt ein spaeter Policy-Stand mehr auf?
# Staende g2-b25sN_p_ep2 / ep7 / ep8 aus restic 85c73559 zurueckgeholt. Sonst wie die Aufnahme-Pruefung: KL(Suchpolicy || Prior) auf dem g2-Val-Satz
# (40 Dateien g1-b58-policy), Prior je Epochenstand von g2-b25sN_p (Rumpf von g2-b87 = ep2).
# Netz-Herkunft: g1-b58 = A1 auf g1-b56 (docs/generation_naming.md), g2-b87sN = Bloecke auf g2-b25sN_p_ep2
# (PREREG_entity_round_result_heads.md par.11); das Trainings-Manifest liefert Umgebung und Rezept des Val-Caches.
# Laeuft auf cuda; neben einem CPU-Lauf zulaessig (CLAUDE.md, GPU und CPU parallel), Laufzeiten dann GEBREMST.
# Aufruf aus dem Projektordner: pwsh -NoProfile -File tools/chains/entity_g3_absorption_epochs.ps1
$ErrorActionPreference = "Stop"
$runs = @(
    @("g2-b25s1_p_ep2", "models/alphazero_g2-b25s1_p_ep2.pth", "models/manifest_train_g2-b25s1_p_20261203_163844.json"),
    @("g2-b25s1_p_ep7", "models/alphazero_g2-b25s1_p_ep7.pth", "models/manifest_train_g2-b25s1_p_20261203_163844.json"),
    @("g2-b25s1_p_ep8", "models/alphazero_g2-b25s1_p_ep8.pth", "models/manifest_train_g2-b25s1_p_20261203_163844.json"),
    @("g2-b25s2_p_ep2", "models/alphazero_g2-b25s2_p_ep2.pth", "models/manifest_train_g2-b25s2_p_20261203_172323.json"),
    @("g2-b25s2_p_ep7", "models/alphazero_g2-b25s2_p_ep7.pth", "models/manifest_train_g2-b25s2_p_20261203_172323.json"),
    @("g2-b25s2_p_ep8", "models/alphazero_g2-b25s2_p_ep8.pth", "models/manifest_train_g2-b25s2_p_20261203_172323.json")
)
foreach ($r in $runs) {
    $name = $r[0]
    Write-Host "=== $(Get-Date -Format 'HH:mm:ss') Start $name ==="
    python -X utf8 -u tools/probes/net_search_divergence.py --checkpoint $r[1] --train-manifest $r[2] --val-list data/window_entity_g2_val.txt --classes g1-b58-policy --class-prefix selfplay_ --margin-leaf-mode eu --device cuda --allow-build --out "evaluations/artifacts/g3_absorption_$name.json"
    if ($LASTEXITCODE -ne 0) { Write-Host "$name endete mit Code $LASTEXITCODE"; exit $LASTEXITCODE }
    Write-Host "=== $(Get-Date -Format 'HH:mm:ss') Ende $name ==="
}
Write-Host "=== Aufnahme-Pruefung fertig ==="
