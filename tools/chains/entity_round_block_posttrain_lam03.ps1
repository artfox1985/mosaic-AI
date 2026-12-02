# A1 nachtrainiert auf lam03 ep2 (PREREG_entity_value_target.md par.10.36)
# Seeds 1 und 2 nacheinander, GPU; speichert je Seed das Netz im Stand des Fruehstopps je Block.
$ErrorActionPreference = "Stop"
foreach ($s in 1, 2) {
    python -X utf8 -u tools/probes/round_block_probe.py --checkpoint "models/alphazero_entity-marginlam03-s$($s)_ep2.pth" --recipe models/entity_margin_lamvar.recipe.json --recipe-class lam03 --out "evaluations/artifacts/round_block_posttrain_lam03_s$s.json" --dump-dir evaluations/artifacts/round_block_probe_dumps --save-checkpoint "models/alphazero_entity-marginlam03a1-s$s.pth" --save-version "entity-marginlam03a1-s$s" --device cuda
    if ($LASTEXITCODE -ne 0) { throw "Nachtraining s$s fehlgeschlagen ($LASTEXITCODE)" }
}
Write-Host "Nachtraining fertig"
