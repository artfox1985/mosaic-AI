# Ast M, par.4k Sweep des Wertgewichts (PREREG_entity_value_target.md par.4k): Teil 2: vier Kaltstart-Trainings
# nacheinander auf der GPU, Rezept models/entity_margin_vwsweep.recipe.json (Basis mixsub4, 4 Epochen).
# Teil 2: Gewichte 0,05 und 1,0 je Seed 1 und 2 (Teil 1: entity_margin_vwsweep.ps1).
# Bricht ein Lauf ab, stoppt die Kette.
$ErrorActionPreference = 'Stop'
$runs = @(
    @{ cls = 'vw005'; seed = 1 },
    @{ cls = 'vw005'; seed = 2 },
    @{ cls = 'vw10';  seed = 1 },
    @{ cls = 'vw10';  seed = 2 }
)
foreach ($r in $runs) {
    $name = "entity-margin$($r.cls)-s$($r.seed)"
    Write-Host "=== $(Get-Date -Format 'HH:mm:ss') Start $name"
    python -X utf8 -u train.py --recipe models/entity_margin_vwsweep.recipe.json --class $r.cls --name $name --seed $r.seed
    if ($LASTEXITCODE -ne 0) { Write-Host "=== Abbruch: $name Exit $LASTEXITCODE"; exit $LASTEXITCODE }
    Write-Host "=== $(Get-Date -Format 'HH:mm:ss') Ende $name"
}
Write-Host "=== Kette Wertgewicht-Sweep Teil 2 fertig"
