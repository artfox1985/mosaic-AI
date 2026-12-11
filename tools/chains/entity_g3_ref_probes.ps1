# Referenz-Proben der g3-Erzeugung fuer die Reproduktionspruefung der zweiten Maschine
# (tools/chains/entity_g3_generation_remote.md Abschnitt 3): je 10 Partien der s2-Klassen, Basis-Seed der Klasse.
$ErrorActionPreference = "Stop"
foreach ($c in @("s2-policy", "s2-dice", "s2-excursion")) {
    Write-Host "=== $(Get-Date -Format 'HH:mm:ss') Referenz $c ==="
    python -X utf8 -u self_play.py --recipe models/entity_g3_generation.recipe.json --class $c --games 10 --chunk 10 --version "g3ref-$c"
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
}
Write-Host "=== Referenz-Proben fertig ==="
