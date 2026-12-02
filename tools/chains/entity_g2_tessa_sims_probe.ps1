# Sims-Vorstufe der Tessa-Erzeugung (PREREG_entity_g2_window.md par.4b)
# Drei Stufen @100/@200/@400 je 200 Partien, gleiche Seeds, nach data/probe_tessa_sims.
$ErrorActionPreference = "Stop"
$env:MOSAIC_DATA_DIR = "data/probe_tessa_sims"
foreach ($c in "sims-probe-s100", "sims-probe-s200", "sims-probe-s400") {
    Write-Host "=== $(Get-Date -Format 'HH:mm:ss') Start $c"
    python -X utf8 -u self_play.py --recipe models/entity_g2_tessa.recipe.json --class $c
    if ($LASTEXITCODE -ne 0) { throw "Vorstufe $c fehlgeschlagen ($LASTEXITCODE)" }
    Write-Host "=== $(Get-Date -Format 'HH:mm:ss') Ende $c"
}
Write-Host "Vorstufe fertig"
