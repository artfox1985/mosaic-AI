# Ast M, Stufe M1 (PREREG_entity_value_target.md par.4j, M1-Regel): vier Kaltstart-Trainings nacheinander
# auf der GPU, Rezept models/entity_margin_m1.recipe.json (2 Epochen, Epochen-Checkpoints).
# Reihenfolge: Rest-Arm Seed 1 zuerst (erster end-to-end-Lauf des Margin-Pfads), dann Rest Seed 2,
# dann Kontrollarm End Seed 1 und 2. Bricht ein Lauf ab, stoppt die Kette.
$ErrorActionPreference = 'Stop'
$runs = @(
    @{ cls = 'rest'; seed = 1 },
    @{ cls = 'rest'; seed = 2 },
    @{ cls = 'end';  seed = 1 },
    @{ cls = 'end';  seed = 2 }
)
foreach ($r in $runs) {
    $name = "entity-margin$($r.cls)-s$($r.seed)"
    Write-Host "=== $(Get-Date -Format 'HH:mm:ss') Start $name"
    python -X utf8 -u train.py --recipe models/entity_margin_m1.recipe.json --class $r.cls --name $name --seed $r.seed
    if ($LASTEXITCODE -ne 0) { Write-Host "=== Abbruch: $name Exit $LASTEXITCODE"; exit $LASTEXITCODE }
    Write-Host "=== $(Get-Date -Format 'HH:mm:ss') Ende $name"
}
Write-Host "=== Kette M1 fertig"
