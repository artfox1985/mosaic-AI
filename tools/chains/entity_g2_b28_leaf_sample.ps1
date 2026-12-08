# Fit-Basis der Blattwert-Skala je Runde (evaluations/PREREG_entity_value_metric_validation.md par.7f):
# Self-Play von g2-b28s1 und g2-b28s2 in Arena-Form, beide Stufen in EINEM Lauf je Seed:
#   Stufe 1  die gespielten Partien (data/selfplay_g2-b28sN-arenaform_*)
#   Stufe 2  die Blatt-Stichprobe der Suche (data/leafsample/leafsample_g2-b28sN-arenaform_*)
# Umfang, Seeds und Knoepfe stehen im Rezept models/entity_g2_b28_calibration.recipe.json.
# Seeds nacheinander; bricht einer ab, startet der naechste NICHT.
# Aufruf aus dem Projektordner, im Terminal-Tab, ohne Pipe und ohne Umleitung:
#   & .\tools\chains\entity_g2_b28_leaf_sample.ps1
#   & .\tools\chains\entity_g2_b28_leaf_sample.ps1 -Classes s2
param(
    [string[]]$Classes = @("s1", "s2")
)
$ErrorActionPreference = "Stop"
$root = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
Set-Location $root
$recipe = "models/entity_g2_b28_calibration.recipe.json"
$chainStart = Get-Date
foreach ($class in $Classes) {
    $start = Get-Date
    Write-Host "=== [$($start.ToString('HH:mm:ss'))] Klasse $class startet ==="
    python -X utf8 -u self_play.py --recipe $recipe --class $class
    if ($LASTEXITCODE -ne 0) {
        Write-Host "=== ABBRUCH: Klasse $class endete mit Exit $LASTEXITCODE ==="
        exit $LASTEXITCODE
    }
    $minutes = [math]::Round(((Get-Date) - $start).TotalMinutes, 1)
    Write-Host "=== Klasse $class fertig nach $minutes min ==="
}
$total = [math]::Round(((Get-Date) - $chainStart).TotalMinutes, 1)
Write-Host "=== KETTE FERTIG nach $total min ==="
