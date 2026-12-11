# Klaerung des Widerspruchs Kostenprofil 2,53 s gegen Smoke-Arm B 5,95 s je Partie (PREREG_entity_g3_window.md
# par.13.4, Nutzer 2026-12-11: "Ja, erst klaeren"). Exklusiv, nacheinander, gleiche Seeds 20295000, je 20 Partien:
#  1. self_play.py Klasse b-1pass mit chunk 10 (wie das Profil), Version g2-b90s1-speedprobe-c10
#  2. self_play.py Klasse b-1pass mit chunk 50 (wie der Smoke), Version g2-b90s1-speedprobe-c50
#  3. Profil-Sonde mit MOSAIC_RECORD_PLAYED_ACTION=1 (einziger Env-Unterschied zum Smoke)
# Aufruf aus dem Projektordner: pwsh -NoProfile -File tools/chains/entity_g3_speed_probe.ps1
$ErrorActionPreference = "Stop"
foreach ($c in @(10, 50)) {
    Write-Host "=== $(Get-Date -Format 'HH:mm:ss') self_play chunk $c ==="
    python -X utf8 -u self_play.py --recipe models/entity_g3_einpass_smoke.recipe.json --class b-1pass --games 20 --chunk $c --version "g2-b90s1-speedprobe-c$c"
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
}
Write-Host "=== $(Get-Date -Format 'HH:mm:ss') Profil mit played_action ==="
python -X utf8 -u tools/probes/selfplay_cost_profile.py --model models/alphazero_g2-b87s1_leafeu.onnx --spec models/g2-b90s1.spec.json --label g3_profile_1pass_played --games 20 --seed 20295000 --native --env MOSAIC_SINGLE_PASS_OTHER_VAL=1 --env MOSAIC_RECORD_PLAYED_ACTION=1
Write-Host "=== Speed-Probe fertig ==="
