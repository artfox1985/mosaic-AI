# A1-Sonde auf eingefrorenem mixsub4-Rumpf (PREREG_entity_value_target.md par.4k, Ergaenzung 2)
# Seeds 1 und 2 nacheinander, GPU.
$ErrorActionPreference = "Stop"
foreach ($s in 1, 2) {
    python -X utf8 -u tools/probes/round_block_probe.py --checkpoint "models/alphazero_entity-marginmixsub4-s$($s)_ep2.pth" --out "evaluations/artifacts/round_block_probe_mixsub4_s$s.json" --dump-dir evaluations/artifacts/round_block_probe_dumps --device cuda
    if ($LASTEXITCODE -ne 0) { throw "Sonde s$s fehlgeschlagen ($LASTEXITCODE)" }
}
Write-Host "Sonde fertig"
