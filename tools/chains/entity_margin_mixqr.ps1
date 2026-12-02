# Ast M, q je Runde (PREREG_entity_value_target.md par.4j): zwei Kaltstart-Trainings nacheinander auf der
# GPU, Rezept models/entity_margin_mixqr.recipe.json (4 Epochen, Epochen-Checkpoints).
# Arm mixqr (lambda 0,5 plus q je Runde 0,25/0,25/0,5/1/1), Seed 1 und 2.
# Bricht ein Lauf ab, stoppt die Kette.
$ErrorActionPreference = 'Stop'
$runs = @(
    @{ cls = 'mixqr'; seed = 1 },
    @{ cls = 'mixqr'; seed = 2 }
)
foreach ($r in $runs) {
    $name = "entity-margin$($r.cls)-s$($r.seed)"
    Write-Host "=== $(Get-Date -Format 'HH:mm:ss') Start $name"
    python -X utf8 -u train.py --recipe models/entity_margin_mixqr.recipe.json --class $r.cls --name $name --seed $r.seed
    if ($LASTEXITCODE -ne 0) { Write-Host "=== Abbruch: $name Exit $LASTEXITCODE"; exit $LASTEXITCODE }
    Write-Host "=== $(Get-Date -Format 'HH:mm:ss') Ende $name"
}
Write-Host "=== Kette mixqr fertig"
