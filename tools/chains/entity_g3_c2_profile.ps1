# Nach den Lehrerlaeufen und der Epochen-Nachrechnung (PREREG_entity_g3_window.md par.13.4):
# Nachstellschritt Arm C (Einpass, main 2344) und Kostenprofil Einpass / zwei Paesse (je 20 Partien,
# tools/probes/selfplay_cost_profile.py, MOSAIC_PROFILE_SELFPLAY). Beides misst Wanduhr: wartet, bis die
# Maschine frei ist, und laeuft exklusiv.
# Aufruf aus dem Projektordner: pwsh -NoProfile -File tools/chains/entity_g3_c2_profile.ps1
$ErrorActionPreference = "Stop"
$pattern = 'train.py|self_play|paired_|cargo|maturin|net_search_divergence|checkpoint_val_eval|entity_g3_sims_runs|entity_g3_absorption'
while ($true) {
    $busy = Get-CimInstance Win32_Process | Where-Object { $_.CommandLine -match $pattern -and $_.ProcessId -ne $PID -and $_.CommandLine -notmatch 'entity_g3_c2_profile|Get-CimInstance' }
    if (-not $busy) { break }
    Write-Host "$(Get-Date -Format 'HH:mm:ss') Maschine belegt ($(@($busy).Count) Prozesse), warte 60 s"
    Start-Sleep -Seconds 60
}
Write-Host "=== $(Get-Date -Format 'HH:mm:ss') Start c2-1pass-main2344 ==="
python -X utf8 -u self_play.py --recipe models/entity_g3_einpass_smoke.recipe.json --class c2-1pass-main2344
if ($LASTEXITCODE -ne 0) { Write-Host "c2 endete mit Code $LASTEXITCODE"; exit $LASTEXITCODE }
foreach ($p in @(@("g3_profile_1pass", "MOSAIC_SINGLE_PASS_OTHER_VAL=1"), @("g3_profile_2pass", "MOSAIC_SINGLE_PASS_OTHER_VAL=0"))) {
    Write-Host "=== $(Get-Date -Format 'HH:mm:ss') Start Profil $($p[0]) ==="
    python -X utf8 -u tools/probes/selfplay_cost_profile.py --model models/alphazero_g2-b87s1_leafeu.onnx --spec models/g2-b90s1.spec.json --label $p[0] --games 20 --seed 20295000 --native --env $p[1]
    if ($LASTEXITCODE -ne 0) { Write-Host "Profil $($p[0]) endete mit Code $LASTEXITCODE"; exit $LASTEXITCODE }
}
Write-Host "=== C2 und Profil fertig ==="
