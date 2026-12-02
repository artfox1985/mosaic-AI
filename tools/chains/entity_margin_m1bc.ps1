# Ast M, Kombination M1b x M1c (PREREG_entity_value_target.md par.10.29): zwei Kaltstart-Trainings
# nacheinander auf der GPU, Rezept models/entity_margin_m1bc.recipe.json (4 Epochen, Epochen-Checkpoints).
# Arm mixsub4 (lambda 0,5 plus q = 1/4), Seed 1 und 2.
# Bricht ein Lauf ab, stoppt die Kette.
$ErrorActionPreference = 'Stop'
$runs = @(
    @{ cls = 'mixsub4'; seed = 1 },
    @{ cls = 'mixsub4'; seed = 2 }
)
foreach ($r in $runs) {
    $name = "entity-margin$($r.cls)-s$($r.seed)"
    Write-Host "=== $(Get-Date -Format 'HH:mm:ss') Start $name"
    python -X utf8 -u train.py --recipe models/entity_margin_m1bc.recipe.json --class $r.cls --name $name --seed $r.seed
    if ($LASTEXITCODE -ne 0) { Write-Host "=== Abbruch: $name Exit $LASTEXITCODE"; exit $LASTEXITCODE }
    Write-Host "=== $(Get-Date -Format 'HH:mm:ss') Ende $name"
}
Write-Host "=== Kette M1b x M1c fertig"
