# Ast M, par.4k selbstregelnde Verlustgewichte (PREREG_entity_value_target.md par.4k): vier
# Kaltstart-Trainings nacheinander auf der GPU, Rezept models/entity_margin_selfreg.recipe.json
# (Basis mixsub4: lambda 0,5 plus q = 1/4, 4 Epochen, lr_t_max 12, Epochen-Checkpoints).
# Arme selfregheads (je Kopf ein s) und selfregrounds (zusaetzlich je Runde ein s_r), je Seed 1 und 2.
# Bricht ein Lauf ab, stoppt die Kette.
$ErrorActionPreference = 'Stop'
$runs = @(
    @{ cls = 'selfregheads'; seed = 1 },
    @{ cls = 'selfregheads'; seed = 2 },
    @{ cls = 'selfregrounds'; seed = 1 },
    @{ cls = 'selfregrounds'; seed = 2 }
)
foreach ($r in $runs) {
    $name = "entity-margin$($r.cls)-s$($r.seed)"
    Write-Host "=== $(Get-Date -Format 'HH:mm:ss') Start $name"
    python -X utf8 -u train.py --recipe models/entity_margin_selfreg.recipe.json --class $r.cls --name $name --seed $r.seed
    if ($LASTEXITCODE -ne 0) { Write-Host "=== Abbruch: $name Exit $LASTEXITCODE"; exit $LASTEXITCODE }
    Write-Host "=== $(Get-Date -Format 'HH:mm:ss') Ende $name"
}
Write-Host "=== Kette par.4k selbstregelnd fertig"
