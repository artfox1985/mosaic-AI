# Ast M, par.4k feste Arme A1/A2 (PREREG_entity_value_target.md par.4k): vier Kaltstart-Trainings
# nacheinander auf der GPU, Rezept models/entity_margin_rblocks.recipe.json (Basis mixsub4,
# 4 Epochen, Epochen-Checkpoints). A1 rblocksleaf und A2 rblocksfeed, je Seed 1 und 2.
# Bricht ein Lauf ab, stoppt die Kette.
$ErrorActionPreference = 'Stop'
$runs = @(
    @{ cls = 'rblocksleaf'; seed = 1 },
    @{ cls = 'rblocksleaf'; seed = 2 },
    @{ cls = 'rblocksfeed'; seed = 1 },
    @{ cls = 'rblocksfeed'; seed = 2 }
)
foreach ($r in $runs) {
    $name = "entity-margin$($r.cls)-s$($r.seed)"
    Write-Host "=== $(Get-Date -Format 'HH:mm:ss') Start $name"
    python -X utf8 -u train.py --recipe models/entity_margin_rblocks.recipe.json --class $r.cls --name $name --seed $r.seed
    if ($LASTEXITCODE -ne 0) { Write-Host "=== Abbruch: $name Exit $LASTEXITCODE"; exit $LASTEXITCODE }
    Write-Host "=== $(Get-Date -Format 'HH:mm:ss') Ende $name"
}
Write-Host "=== Kette A1/A2 (Rundenbloecke) fertig"
