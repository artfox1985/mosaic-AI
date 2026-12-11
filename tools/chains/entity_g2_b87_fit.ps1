# Fit-Partien der Erzeuger g2-b87s1 und g2-b87s2 (evaluations/PREREG_entity_g3_experiment_plan.md par.9 Schritt 1,
# Fit-Regel par.8): je Netz Arena-Form mit zwei Paessen und mit Einpass, je Klasse 300 Partien.
# Rezept models/entity_g2_b87_fit.recipe.json. Klassen nacheinander; bricht eine ab, startet die naechste NICHT.
# Aufruf aus dem Projektordner, im Terminal-Tab, ohne Pipe und ohne Umleitung:
#   & .\tools\chains\entity_g2_b87_fit.ps1
#   & .\tools\chains\entity_g2_b87_fit.ps1 -Classes s2-2pass,s2-1pass
param(
    [string[]]$Classes = @("s1-2pass", "s1-1pass", "s2-2pass", "s2-1pass")
)
$ErrorActionPreference = "Stop"
$root = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
Set-Location $root
$recipe = "models/entity_g2_b87_fit.recipe.json"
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
