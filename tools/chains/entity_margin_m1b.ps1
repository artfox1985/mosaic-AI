# Ast M, Form M1b (PREREG_entity_value_target.md par.4j, "M1b: Suchwert-Beimischung"): vier Kaltstart-Trainings
# nacheinander auf der GPU, Rezept models/entity_margin_m1b.recipe.json (2 Epochen, Epochen-Checkpoints).
# Reihenfolge: mixflat Seed 1 und 2 (generelle Frage), dann mixE Seed 1 und 2 (Profil E).
# Bricht ein Lauf ab, stoppt die Kette.
$ErrorActionPreference = 'Stop'
$runs = @(
    @{ cls = 'mixflat'; seed = 1 },
    @{ cls = 'mixflat'; seed = 2 },
    @{ cls = 'mixE';    seed = 1 },
    @{ cls = 'mixE';    seed = 2 }
)
foreach ($r in $runs) {
    $name = "entity-margin$($r.cls)-s$($r.seed)"
    Write-Host "=== $(Get-Date -Format 'HH:mm:ss') Start $name"
    python -X utf8 -u train.py --recipe models/entity_margin_m1b.recipe.json --class $r.cls --name $name --seed $r.seed
    if ($LASTEXITCODE -ne 0) { Write-Host "=== Abbruch: $name Exit $LASTEXITCODE"; exit $LASTEXITCODE }
    Write-Host "=== $(Get-Date -Format 'HH:mm:ss') Ende $name"
}
Write-Host "=== Kette M1b fertig"
