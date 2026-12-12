# Datei-Bloecke des g3-Fensters mitlaufend zur Erzeugung (Fahrplan PREREG_entity_g3_experiment_plan.md par.10.3
# Phase 1; Lastsonde dort: Nebenlast neben der Erzeugung kostet nur Wanduhr). Nutzer-Auftrag 2026-12-12.
# Baut je Durchgang die Bloecke aller FERTIGEN Dateien der Hauptmaschinen-Klassen, zweimal: ohne und mit
# Chip-Gedaechtnis (Faktor D von Plan T, aendert die Eingangsbreite und damit den Block-Schluessel). Liegt ein Block
# schon, ueberspringt das Werkzeug ihn. Die Traeger-Maske wirkt erst beim Zusammenfuegen (build_cache_incremental.py),
# die Bloecke sind traeger-agnostisch.
# Umgebung = die des g2-Rumpfs (models/manifest_train_g2-b25s1_p_20261203_163844.json, mosaic_env) plus
# MOSAIC_CACHE_ROOT_MARGIN_MOMENTS 1 (Faktor C; ein Cache bedient alle Arme). MOSAIC_VAL_POOL und das
# Traeger-Manifest stehen nicht im Block-Schluessel und fehlen hier bewusst.
# Die s2- und Tessa-Dateien der zweiten Maschine kommen NICHT hier hinein (Kopie und Hash-Abgleich stehen aus).
# Ende: nach dem Ende der Erzeugung (logs/g3_generation_main.status "fertig") ein letzter Durchgang.
# Ende-Signal: logs/g3_cache_blocks_main.status. Start im Terminal-Tab aus dem Projektordner:
#   pwsh -NoProfile -File tools/chains/entity_g3_cache_blocks_main.ps1
$ErrorActionPreference = "Stop"
$status = "logs/g3_cache_blocks_main.status"
$list = "logs/g3_cache_blocks_main_list.txt"
New-Item -ItemType Directory -Force logs | Out-Null
$env:MOSAIC_CACHE_MARGIN_DIST = "1"
$env:MOSAIC_FEATURES_FROM_RUST = "1"
$env:MOSAIC_IGNORE_POLICY_TARGET_VALID = "1"
$env:MOSAIC_MARGIN_NOW_BOOKED = "1"
$env:MOSAIC_MASK_DICE_PHASE_VALUE = "1"
$env:MOSAIC_MOON_TARGET_SOURCE = "label"
$env:MOSAIC_CACHE_ROOT_MARGIN_MOMENTS = "1"
# Klassen der Hauptmaschine; Zeitstempel ab Start der Erzeugung (2026-12-11 22:48), damit keine Probe-Dateien
# mit gleichem Praefix hineinrutschen.
$rx = '^selfplay_(g1-b58-g3-excursion|g1-b58-g3-policy|g2-b90s1-dice-v2-r1|g2-b90s1-excursion|g2-b90s1-policy)_(\d{8}_\d{4})_g\d+\.pkl$'
$minStamp = "20261211_2248"
$pass = 0
while ($true) {
    $pass++
    $genDone = (Test-Path logs/g3_generation_main.status) -and ((Get-Content logs/g3_generation_main.status -Raw) -match '^fertig')
    $cut = (Get-Date).AddMinutes(-3)
    $files = Get-ChildItem data -File | Where-Object {
        $_.Name -match $rx -and $Matches[2] -ge $minStamp -and $_.LastWriteTime -lt $cut
    } | ForEach-Object { $_.Name } | Sort-Object
    $files | Set-Content $list
    Write-Host "=== $(Get-Date -Format 'yyyy-MM-dd HH:mm:ss') Durchgang $pass, $($files.Count) Dateien, Erzeugung fertig: $genDone ==="
    "laeuft Durchgang $pass, $($files.Count) Dateien, $(Get-Date -Format s)" | Set-Content $status
    foreach ($chip in @("0", "1")) {
        if ($chip -eq "1") { $env:MOSAIC_CHIP_MEMORY_FEATURES = "1" } else { Remove-Item Env:MOSAIC_CHIP_MEMORY_FEATURES -ErrorAction SilentlyContinue }
        Write-Host "--- Chip-Gedaechtnis $chip ---"
        python -X utf8 -u tools/build_cache_incremental.py --data-dir data --encoder 2d --value-target-variant nortv --workers 4 --file-list $list
        if ($LASTEXITCODE -ne 0) {
            "FEHLER Durchgang $pass chip $chip Code $LASTEXITCODE $(Get-Date -Format s)" | Set-Content $status
            exit $LASTEXITCODE
        }
    }
    if ($genDone) { break }
    Start-Sleep -Seconds 600
}
"fertig $(Get-Date -Format s)" | Set-Content $status
Write-Host "=== Bloecke Hauptmaschine fertig ==="
