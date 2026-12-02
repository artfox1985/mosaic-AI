# Probe-Chunk vor der g2-Erzeugung (PREREG_entity_search_generations.md par.6c Nr. 5).
# (a) je Klasse des Erzeugungsrezepts 20 Partien nach data/probe_g2_chunk (Feldpruefung, Kosten);
# (b) Chunk-Groesse: Klasse policy je 100 Partien mit chunk 10 und chunk 50 (eigene Ordner, 10 Threads fest).
# Seeds mit eigener Basis 20274000 (Rezept-Seeds der Erzeugung bleiben unberuehrt).
$ErrorActionPreference = "Stop"
$recipe = "models/entity_g2_generation.recipe.json"
function Invoke-Step([string]$label, [string]$dir, [string[]]$extra) {
    $env:MOSAIC_DATA_DIR = $dir
    Write-Host "=== $(Get-Date -Format 'HH:mm:ss') Start $label"
    & python -X utf8 -u self_play.py --recipe $recipe @extra
    if ($LASTEXITCODE -ne 0) { throw "$label fehlgeschlagen ($LASTEXITCODE)" }
    Write-Host "=== $(Get-Date -Format 'HH:mm:ss') Ende $label"
}
foreach ($c in "policy", "policy-dice-v2-r1", "value-deviate", "value-excursion") {
    Invoke-Step "Probe $c" "data/probe_g2_chunk" @("--class", $c, "--games", "20", "--seed", "20274000")
}
Invoke-Step "Chunk 10" "data/probe_g2_chunk10" @("--class", "policy", "--games", "100", "--seed", "20274100", "--chunk", "10")
Invoke-Step "Chunk 50" "data/probe_g2_chunk50" @("--class", "policy", "--games", "100", "--seed", "20274100", "--chunk", "50")
Remove-Item Env:MOSAIC_DATA_DIR
python -X utf8 -u tools/probes/g2_probe_chunk_check.py --data-dir data/probe_g2_chunk --out evaluations/artifacts/g2_probe_chunk_check.json
if ($LASTEXITCODE -ne 0) { throw "Feldpruefung fehlgeschlagen" }
Write-Host "Probe-Chunk fertig"
