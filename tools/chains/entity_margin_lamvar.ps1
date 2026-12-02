# Ast M, lambda-Variation auf mixsub4 (PREREG_entity_value_target.md par.4j): vier Kaltstart-Trainings,
# Rezept models/entity_margin_lamvar.recipe.json, lambda 0,3 und 0,7 je Seed 1 und 2.
# Bricht ein Lauf ab, stoppt die Kette.
$ErrorActionPreference = 'Stop'
$runs = @(
    @{ cls = 'lam03'; seed = 1 },
    @{ cls = 'lam03'; seed = 2 },
    @{ cls = 'lam07'; seed = 1 },
    @{ cls = 'lam07'; seed = 2 }
)
foreach ($r in $runs) {
    $name = "entity-margin$($r.cls)-s$($r.seed)"
    Write-Host "=== $(Get-Date -Format 'HH:mm:ss') Start $name"
    python -X utf8 -u train.py --recipe models/entity_margin_lamvar.recipe.json --class $r.cls --name $name --seed $r.seed
    if ($LASTEXITCODE -ne 0) { Write-Host "=== Abbruch: $name Exit $LASTEXITCODE"; exit $LASTEXITCODE }
    Write-Host "=== $(Get-Date -Format 'HH:mm:ss') Ende $name"
}
Write-Host "=== Kette lambda-Variation fertig"
