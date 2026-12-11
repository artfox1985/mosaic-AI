# Vorab-Messungen g3 nach dem Einpass-Smoke (PREREG_entity_g3_window.md par.13.4):
# Arm C (Einpass, main 1138) und die Lehrerlaeufe N / 2N der Sims-Messung, nacheinander, exklusiv.
# Aufruf aus dem Projektordner: pwsh -NoProfile -File tools/chains/entity_g3_sims_runs.ps1
$ErrorActionPreference = "Stop"
$busy = Get-CimInstance Win32_Process | Where-Object { $_.CommandLine -match 'train.py|self_play|paired_|cargo|maturin' -and $_.ProcessId -ne $PID }
if ($busy) { Write-Host "Maschine belegt, Abbruch:"; $busy | Select-Object ProcessId, Name | Format-Table | Out-String | Write-Host; exit 2 }
$runs = @(
    @("models/entity_g3_einpass_smoke.recipe.json", "c-1pass-main1138"),
    @("models/entity_g3_sims_information.recipe.json", "t-n"),
    @("models/entity_g3_sims_information.recipe.json", "t-2n")
)
foreach ($r in $runs) {
    $recipe = $r[0]; $cls = $r[1]
    Write-Host "=== $(Get-Date -Format 'HH:mm:ss') Start Klasse $cls ==="
    python -X utf8 -u self_play.py --recipe $recipe --class $cls
    if ($LASTEXITCODE -ne 0) { Write-Host "Klasse $cls endete mit Code $LASTEXITCODE"; exit $LASTEXITCODE }
    Write-Host "=== $(Get-Date -Format 'HH:mm:ss') Ende Klasse $cls ==="
}
Write-Host "=== Laeufe fertig ==="
