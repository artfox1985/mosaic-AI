# Ast M, par.4k Sweep des Wertgewichts (PREREG_entity_value_target.md par.4k): Teil 1: vier Kaltstart-Trainings
# nacheinander auf der GPU, Rezept models/entity_margin_vwsweep.recipe.json (Basis mixsub4, 4 Epochen).
# Teil 1: Gewichte 0,1 und 0,5 je Seed 1 und 2 (0,2 ist mixsub4 selbst); Teil 2 (0,05, 1,0) in
# tools/chains/entity_margin_vwsweep2.ps1, nach A1/A2.
# Bricht ein Lauf ab, stoppt die Kette.
$ErrorActionPreference = 'Stop'
$runs = @(
    @{ cls = 'vw01';  seed = 1 },
    @{ cls = 'vw01';  seed = 2 },
    @{ cls = 'vw05';  seed = 1 },
    @{ cls = 'vw05';  seed = 2 }
)
foreach ($r in $runs) {
    $name = "entity-margin$($r.cls)-s$($r.seed)"
    Write-Host "=== $(Get-Date -Format 'HH:mm:ss') Start $name"
    python -X utf8 -u train.py --recipe models/entity_margin_vwsweep.recipe.json --class $r.cls --name $name --seed $r.seed
    if ($LASTEXITCODE -ne 0) { Write-Host "=== Abbruch: $name Exit $LASTEXITCODE"; exit $LASTEXITCODE }
    Write-Host "=== $(Get-Date -Format 'HH:mm:ss') Ende $name"
}
Write-Host "=== Kette Wertgewicht-Sweep fertig"
