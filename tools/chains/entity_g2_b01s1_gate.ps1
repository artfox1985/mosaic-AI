# Tor von g2-b01s1 gegen den Erzeuger g1-b58 (PREREG_entity_g2_window.md par.9: gepaart @400, Blockgroesse 5, SPRT;
# Deckel 200 Paare, p1 0,65 wie die Buchungs-Arena entity_margin_booked_arena.ps1). Nutzer 2026-12-03: "Ja, anhaengen".
# Wartet, bis die Kette entity_g2_b01s1_a1_tessa.ps1 fertig ist (Plattenartefakt der Tessa-Arena liegt UND kein
# Python-Schritt laeuft); bricht ab, wenn die Kette ohne Artefakt endet.
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
$v = "g2-b01s1"
$done = "evaluations/artifacts/plate_points_$($v)_vs_tessa_s20262001.json"
$rx = 'build_cache_incremental|round_block_probe|export_onnx|entity_native_margin_parity|paired_gating|arena_column_probe|plate_points_from_arena'
$idle = 0
while ($true) {
    $busy = @(Get-CimInstance Win32_Process | Where-Object { $_.Name -match 'python' -and $_.CommandLine -match $rx }).Count
    if ($busy -eq 0) { $idle++ } else { $idle = 0 }
    if ($idle -ge 3) {
        if (Test-Path $done) { break }
        throw "Kette $v ruht ohne $done (fehlgeschlagen?)"
    }
    Start-Sleep 60
}
$env:MOSAIC_ENTITY_NATIVE = "1"
$seed = 20262002
$out = "evaluations/artifacts/paired_gate_g1-b58_vs_$($v)_s$seed.json"
Write-Host "=== $(Get-Date -Format s) Start Tor g1-b58 gegen $v, Seed $seed"
python -X utf8 -u tools/paired_gating.py --model-a models/alphazero_g1-b58_leafeu.onnx --model-b "models/alphazero_$($v)_leafeu.onnx" --name-a g1-b58 --name-b $v --spec-a models/g1-b58.spec.json --spec-b "models/$v.spec.json" --sims 400 --c-puct 1.5 --block-size 5 --max-pairs 200 --h1 0.65 --seed $seed --threads 10 --log-games --out $out
if ($LASTEXITCODE -ne 0) { throw "Tor fehlgeschlagen ($LASTEXITCODE)" }
python -X utf8 -u tools/probes/arena_column_probe.py --artifact $out --out "evaluations/artifacts/arena_columns_gate_$($v)_s$seed.json"
python -X utf8 -u tools/plate_points_from_arena.py $out --block 5 --out "evaluations/artifacts/plate_points_gate_$($v)_s$seed.json"
Write-Host "=== $(Get-Date -Format s) Tor $v fertig"

