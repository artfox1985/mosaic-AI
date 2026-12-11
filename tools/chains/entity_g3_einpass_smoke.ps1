# Einpass-Smoke vor der g3-Erzeugung (PREREG_entity_g3_window.md par.13.4).
# Arm A (zwei Paesse) und Arm B (Einpass) nacheinander, gleiche Seeds, exklusiv.
# Aufruf aus dem Projektordner: pwsh -NoProfile -File tools/chains/entity_g3_einpass_smoke.ps1
$ErrorActionPreference = "Stop"
$busy = Get-CimInstance Win32_Process | Where-Object { $_.CommandLine -match 'train.py|self_play|paired_|cargo|maturin' -and $_.ProcessId -ne $PID }
if ($busy) { Write-Host "Maschine belegt, Abbruch:"; $busy | Select-Object ProcessId, Name | Format-Table | Out-String | Write-Host; exit 2 }
foreach ($cls in @("a-2pass", "b-1pass")) {
    Write-Host "=== $(Get-Date -Format 'HH:mm:ss') Start Klasse $cls ==="
    python -X utf8 -u self_play.py --recipe models/entity_g3_einpass_smoke.recipe.json --class $cls
    if ($LASTEXITCODE -ne 0) { Write-Host "Klasse $cls endete mit Code $LASTEXITCODE"; exit $LASTEXITCODE }
    Write-Host "=== $(Get-Date -Format 'HH:mm:ss') Ende Klasse $cls ==="
}
Write-Host "=== Smoke fertig ==="
