# Start von g3-b01 (s1, dann s2) sobald die Teilmenge 26.000 vollstaendig ist (Nutzer 2026-12-12: "Starte g3-b01
# sobald möglich"). Wartet auf die ersten Haelften aller Klassen (tools/build_window_entity_g3.py --subset-only), dann
# auf die Datei-Bloecke (ohne Chip) der Trainingsliste UND auf den naechsten Durchgang der mitlaufenden Block-Kette
# (damit kein Block gleichzeitig von zwei Bauern geschrieben wird), dann tools/chains/entity_g3_plan_t.ps1.
# Ende-Signal logs/g3_b01_start.status. Start im Terminal-Tab aus dem Projektordner:
#   pwsh -NoProfile -File tools/chains/entity_g3_b01_start.ps1
$ErrorActionPreference = "Stop"
$status = "logs/g3_b01_start.status"
New-Item -ItemType Directory -Force logs | Out-Null
"wartet auf Teilmenge $(Get-Date -Format s)" | Set-Content $status
while ($true) {
    python -X utf8 -u tools/build_window_entity_g3.py --subset-only
    if ($LASTEXITCODE -eq 0) { break }
    Write-Host "$(Get-Date -Format 'HH:mm:ss') Teilmenge noch nicht vollstaendig, naechster Versuch in 10 min"
    Start-Sleep -Seconds 600
}
"wartet auf Bloecke $(Get-Date -Format s)" | Set-Content $status
# Das Pruefwerkzeug setzt die Bau-Umgebung selbst; die Shell bleibt ohne MOSAIC_* (Vorbedingung der Kette).
while ($true) {
    $passBefore = Get-Content logs/g3_cache_blocks_main.status -Raw
    python -X utf8 -u tools/check_g3_blocks.py data/window_entity_g3_26k_train.txt
    if ($LASTEXITCODE -eq 0) {
        # naechsten Durchgang der Block-Kette abwarten: der laufende koennte die zuletzt gezaehlten Bloecke noch schreiben
        Write-Host "$(Get-Date -Format 'HH:mm:ss') Bloecke da, warte auf den naechsten Durchgang der Block-Kette"
        while (((Get-Content logs/g3_cache_blocks_main.status -Raw) -eq $passBefore) -and -not ($passBefore -match '^fertig')) { Start-Sleep -Seconds 60 }
        break
    }
    Start-Sleep -Seconds 300
}
foreach ($seed in 1, 2) {
    "laeuft g3-b01s$seed $(Get-Date -Format s)" | Set-Content $status
    pwsh -NoProfile -File tools/chains/entity_g3_plan_t.ps1 -Cell b01 -Seed $seed
    if ($LASTEXITCODE -ne 0) { "FEHLER g3-b01s$seed Code $LASTEXITCODE $(Get-Date -Format s)" | Set-Content $status; exit $LASTEXITCODE }
}
"fertig $(Get-Date -Format s)" | Set-Content $status
Write-Host "=== g3-b01 s1 und s2 fertig ==="
