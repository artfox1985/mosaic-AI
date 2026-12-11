# g3-Erzeugung auf der Hauptmaschine (PREREG_entity_g3_experiment_plan.md par.10.3 Phase 1, Variante a):
# g1-b58 (Ausflug 4.000, Weg C 4.000) und g2-b87s1 / Spec g2-b90s1 (Wuerfel 2.000, Ausflug 7.000, Weg C 11.000),
# je Klasse ein Lauf in einem Stueck; Teilmenge 26.000 = erste games/2 Partien je Klasse (ebd. Phase 1).
# Ende-Signal fuer den Waechter: logs/g3_generation_main.status ("fertig <Zeit>" oder "FEHLER <Klasse> <Code>").
# Start im Terminal-Tab aus dem Projektordner: pwsh -NoProfile -File tools/chains/entity_g3_generation_main.ps1
$ErrorActionPreference = "Stop"
$status = "logs/g3_generation_main.status"
New-Item -ItemType Directory -Force logs | Out-Null
# Belegt-Pruefung: nur Python-Prozesse zaehlen (ein Wrapper traegt den Skripttext als Nutzlast).
$busy = Get-CimInstance Win32_Process | Where-Object { $_.Name -match 'python' -and $_.CommandLine -match 'train\.py|self_play|paired_|net_search_divergence' }
if ($busy) { Write-Host "Maschine belegt, Abbruch:"; $busy | Select-Object ProcessId, Name | Format-Table | Out-String | Write-Host; "FEHLER belegt" | Set-Content $status; exit 2 }
"laeuft $(Get-Date -Format s)" | Set-Content $status
$classes = @("g1-b58-excursion", "g1-b58-policy", "s1-dice", "s1-excursion", "s1-policy")
foreach ($cls in $classes) {
    Write-Host "=== $(Get-Date -Format 'yyyy-MM-dd HH:mm:ss') Start Klasse $cls ==="
    "laeuft $cls seit $(Get-Date -Format s)" | Set-Content $status
    python -X utf8 -u self_play.py --recipe models/entity_g3_generation.recipe.json --class $cls
    if ($LASTEXITCODE -ne 0) {
        Write-Host "Klasse $cls endete mit Code $LASTEXITCODE"
        "FEHLER $cls $LASTEXITCODE $(Get-Date -Format s)" | Set-Content $status
        exit $LASTEXITCODE
    }
    Write-Host "=== $(Get-Date -Format 'yyyy-MM-dd HH:mm:ss') Ende Klasse $cls ==="
}
"fertig $(Get-Date -Format s)" | Set-Content $status
Write-Host "=== g3-Erzeugung Hauptmaschine fertig ==="
