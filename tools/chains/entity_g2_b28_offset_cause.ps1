# Ursachenpruefung des Blattwert-Versatzes (evaluations/PREREG_entity_leaf_value_calibration.md par.8):
# g2-b28s1 gegen sich selbst, Klasse all = volle Erzeugungs-Einstellung, jede andere Klasse = Arena-Form mit
# genau einem Erzeugungs-Unterschied. Je Klasse 300 Partien, Rezept models/entity_g2_b28_offset_cause.recipe.json.
# Klassen nacheinander; bricht eine ab, startet die naechste NICHT.
# Aufruf aus dem Projektordner, im Terminal-Tab, ohne Pipe und ohne Umleitung:
#   & .\tools\chains\entity_g2_b28_offset_cause.ps1
param(
    [string[]]$Classes = @("all", "gumbel", "tau", "return", "start", "mirror", "single", "valueonly")
)
$ErrorActionPreference = "Stop"
$root = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
Set-Location $root
$recipe = "models/entity_g2_b28_offset_cause.recipe.json"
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
