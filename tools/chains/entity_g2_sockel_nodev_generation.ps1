# Vergleichsklassen ohne Weg C zum g2-Sockel: policy-nodev und policy-dice-v2-r1-nodev, je 2.000 Partien
# (models/entity_g2_generation_no_deviate.recipe.json; ENTSCHIEDEN Nutzer 2026-12-02, PREREG_entity_g2_window.md
# par.8 Nr. 6). Start-Freigabe Nutzer 2026-12-02: "takte das ein" -- nach dem Ende des laufenden Sockels.
#
# Wartet, bis die Kette tools/chains/entity_g2_sockel_generation.ps1 fertig ist: alle 200 Dateien der Klasse
# policy-dice-v2-r1 liegen UND kein python-Prozess mit dem Ausgangsrezept laeuft. Eine fehlgeschlagene Abfrage
# gilt als "belegt". Bricht die Sockel-Kette vorher ab, wartet diese Kette weiter (Abbruch von Hand).
# Ohne Pipe und ohne Umleitung; Fortsetzung nach Abbruch nur den Rest (--games <Rest> --seed <Basis + fertige Chunks>).

$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")

Write-Host "=== $(Get-Date -Format s) warte auf das Ende des Sockels ==="
while ($true) {
    $files = @(Get-ChildItem -Path data -Filter "selfplay_g1-b58-policy-dice-v2-r1_*_g*.pkl" -ErrorAction SilentlyContinue).Count
    $busy = $true
    try {
        $n = @(Get-CimInstance Win32_Process -Filter "Name='python.exe'" -ErrorAction Stop |
               Where-Object { $_.CommandLine -match 'entity_g2_generation\.recipe\.json' }).Count
        $busy = ($n -ne 0)
    } catch { $busy = $true }
    if ($files -ge 200 -and -not $busy) { break }
    Start-Sleep -Seconds 60
}

foreach ($class in @("policy-nodev", "policy-dice-v2-r1-nodev")) {
    Write-Host "=== $(Get-Date -Format s) Start Klasse $class ==="
    python -X utf8 -u self_play.py --recipe models/entity_g2_generation_no_deviate.recipe.json --class $class
    if ($LASTEXITCODE -ne 0) {
        Write-Host "=== $(Get-Date -Format s) Klasse $class ABGEBROCHEN (Exit $LASTEXITCODE), Kette haelt an ==="
        exit $LASTEXITCODE
    }
    Write-Host "=== $(Get-Date -Format s) Ende Klasse $class ==="
}
Write-Host "=== $(Get-Date -Format s) Vergleichsklassen ohne Weg C fertig ==="
