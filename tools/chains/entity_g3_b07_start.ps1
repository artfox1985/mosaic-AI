# g3 Plan T, Zelle b07 (beide Seeds) auf der Hauptmaschine im Anschluss an g3-b01
# (evaluations/PREREG_entity_g3_experiment_plan.md par.3, Phase 3; beide Seeds einer Zelle auf derselben Maschine).
# b07 = Fenster 26.000, C an (mu 0,3), D an (Chip-Gedaechtnis, Cache data/.cache_g3_26k_chip1.h5), E aus.
# Ablauf:
#   (1) warten, bis logs/g3_plan_t_g3-b01s2.status "fertig" meldet (FEHLER dort: abbrechen, nichts starten)
#   (2) tools/chains/entity_g3_plan_t.ps1 -Cell b07 -Seed 1 (fuegt den Chip-Cache aus den liegenden Bloecken,
#       geprueft 2026-12-12: 2.500 von 2.500 Bloecken chip=1 ok), danach -Seed 2
# Status: logs/g3_b07_start.status ("wartet ...", "laeuft g3-b07sN ...", "fertig ...", "FEHLER ...").
# Start im Terminal-Tab aus dem Projektordner, ohne Pipe und ohne Umleitung, NUR auf Wort des Nutzers:
#   pwsh -NoProfile -File tools/chains/entity_g3_b07_start.ps1
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
$status = "logs/g3_b07_start.status"
$prev = "logs/g3_plan_t_g3-b01s2.status"
"wartet auf g3-b01s2 $(Get-Date -Format s)" | Set-Content $status
while ($true) {
    $s = if (Test-Path $prev) { (Get-Content $prev -Raw).Trim() } else { "" }
    if ($s -like "fertig*") { break }
    if ($s -like "FEHLER*") {
        "FEHLER g3-b01s2 meldet: $s $(Get-Date -Format s)" | Set-Content $status
        Write-Host "g3-b01s2 meldet FEHLER, b07 startet nicht: $s"
        exit 3
    }
    Write-Host "$(Get-Date -Format HH:mm:ss) g3-b01s2: $s; naechster Blick in 5 min"
    Start-Sleep -Seconds 300
}
foreach ($seed in 1, 2) {
    "laeuft g3-b07s$seed $(Get-Date -Format s)" | Set-Content $status
    & pwsh -NoProfile -File tools/chains/entity_g3_plan_t.ps1 -Cell b07 -Seed $seed
    if ($LASTEXITCODE -ne 0) {
        "FEHLER g3-b07s$seed $LASTEXITCODE $(Get-Date -Format s)" | Set-Content $status
        exit $LASTEXITCODE
    }
}
"fertig $(Get-Date -Format s)" | Set-Content $status
