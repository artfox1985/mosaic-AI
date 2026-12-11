# Wiederholung Arm C nach dem Neustart (Nutzer 2026-12-11: "ja, haeng arm c dran"), gepaart zur Wiederholung von
# Arm B (Version g2-b90s1-speedprobe-b100): Einpass, Spec g2-b91s1 (main 1138), 100 Partien, gleiche Seeds.
# Wartet, bis kein Self-Play mehr laeuft, dann exklusiv.
# Aufruf aus dem Projektordner: pwsh -NoProfile -File tools/chains/entity_g3_speed_probe_c.ps1
$ErrorActionPreference = "Stop"
$pattern = 'train.py|self_play|paired_|cargo|maturin|net_search_divergence|selfplay_cost'
while ($true) {
    $busy = Get-CimInstance Win32_Process | Where-Object { $_.CommandLine -match $pattern -and $_.ProcessId -ne $PID -and $_.CommandLine -notmatch 'entity_g3_speed_probe_c|Get-CimInstance' }
    if (-not $busy) { break }
    Write-Host "$(Get-Date -Format 'HH:mm:ss') Maschine belegt ($(@($busy).Count) Prozesse), warte 30 s"
    Start-Sleep -Seconds 30
}
Write-Host "=== $(Get-Date -Format 'HH:mm:ss') Start Arm C wiederholt ==="
python -X utf8 -u self_play.py --recipe models/entity_g3_einpass_smoke.recipe.json --class c-1pass-main1138 --version g2-b91s1-speedprobe-c100
Write-Host "=== Arm C wiederholt fertig (Code $LASTEXITCODE) ==="
