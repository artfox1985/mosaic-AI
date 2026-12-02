# Ast M, offene Rundenabrechnung im verbuchten Stand (PREREG_entity_search_generations.md par.6c, Bau vor dem
# g2-Training), Teil 1: Training lam03 mit Buchung (2 Seeds; der erste Lauf baut den neuen Cache), A1-Bloecke
# nachtrainiert wie lam03a1 (Wertziel par.10.36), Export mit Blattwert E[u], Paritaet nativ gegen PyTorch.
# Namen (docs/generation_naming.md): Basis s1/s2 = g1-b55/g1-b56, deren A1-Nachtraining = g1-b57/g1-b58.
# Ein schon vorhandenes Basis-Training wird nicht neu gerechnet.
$ErrorActionPreference = "Stop"
$base = @{ 1 = "g1-b55"; 2 = "g1-b56" }
$a1 = @{ 1 = "g1-b57"; 2 = "g1-b58" }
foreach ($s in 1, 2) {
    $name = $base[$s]
    if (Test-Path "models/alphazero_$($name)_ep2.pth") { Write-Host "=== $name liegt schon vor"; continue }
    Write-Host "=== $(Get-Date -Format 'HH:mm:ss') Start Training $name"
    python -X utf8 -u train.py --recipe models/entity_margin_booked.recipe.json --class lam03booked --name $name --seed $s
    if ($LASTEXITCODE -ne 0) { throw "Training $name fehlgeschlagen ($LASTEXITCODE)" }
}
foreach ($s in 1, 2) {
    Write-Host "=== $(Get-Date -Format 'HH:mm:ss') Start A1-Nachtraining $($base[$s]) -> $($a1[$s])"
    python -X utf8 -u tools/probes/round_block_probe.py --checkpoint "models/alphazero_$($base[$s])_ep2.pth" --recipe models/entity_margin_booked.recipe.json --recipe-class lam03booked --out "evaluations/artifacts/round_block_posttrain_$($a1[$s]).json" --save-checkpoint "models/alphazero_$($a1[$s]).pth" --save-version $a1[$s] --device cuda
    if ($LASTEXITCODE -ne 0) { throw "A1 $($a1[$s]) fehlgeschlagen ($LASTEXITCODE)" }
    python -X utf8 export_onnx.py --version $a1[$s] --margin-leaf-mode eu
    if ($LASTEXITCODE -ne 0) { throw "Export $($a1[$s]) fehlgeschlagen ($LASTEXITCODE)" }
}
python -X utf8 -u tools/probes/entity_native_margin_parity.py --checkpoints "models/alphazero_$($a1[1]).pth" "models/alphazero_$($a1[2]).pth" --out evaluations/artifacts/entity_native_margin_parity_g1-b57_b58.json
if ($LASTEXITCODE -ne 0) { throw "Paritaet fehlgeschlagen ($LASTEXITCODE)" }
Write-Host "Buchung Teil 1 fertig"
