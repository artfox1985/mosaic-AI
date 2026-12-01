# Ast M, Form M1c (PREREG_entity_value_target.md par.4j, "M1c: Wertverlust auf einer Stichprobe der Zustaende je Partie"): vier Kaltstart-Trainings
# nacheinander auf der GPU, Rezept models/entity_margin_m1c.recipe.json (4 Epochen, Epochen-Checkpoints).
# Reihenfolge: sub4 (q = 1/4) Seed 1 und 2, dann sub16 (q = 1/16) Seed 1 und 2.
# Bricht ein Lauf ab, stoppt die Kette.
$ErrorActionPreference = 'Stop'
$runs = @(
    @{ cls = 'sub4';  seed = 1 },
    @{ cls = 'sub4';  seed = 2 },
    @{ cls = 'sub16'; seed = 1 },
    @{ cls = 'sub16'; seed = 2 }
)
foreach ($r in $runs) {
    $name = "entity-margin$($r.cls)-s$($r.seed)"
    Write-Host "=== $(Get-Date -Format 'HH:mm:ss') Start $name"
    python -X utf8 -u train.py --recipe models/entity_margin_m1c.recipe.json --class $r.cls --name $name --seed $r.seed
    if ($LASTEXITCODE -ne 0) { Write-Host "=== Abbruch: $name Exit $LASTEXITCODE"; exit $LASTEXITCODE }
    Write-Host "=== $(Get-Date -Format 'HH:mm:ss') Ende $name"
}
Write-Host "=== Kette M1c fertig"
