# g2-b41: Arena der zwei Tuerme nach Stufe 2 (PREREG_entity_shared_base_towers.md par.5, Festlegung 2026-12-05).
# g2-b41sN = g2-b35sN Phase 2 Epoche 1 plus A1 (tools/probes/round_block_probe.py), Export mit Blatt eu
# (tools/export_towers_onnx.py), Paritaet (tools/probes/towers_parity.py --leaf eu). A1, Export und Paritaet sind NICHT
# Teil dieser Kette; sie prueft nur, dass ihre Ergebnisse liegen. Gegner A = g2-b28sN, B = g2-b41sN, feste 200 Paare,
# @400, c_puct 1,5, Blockgroesse 5, tract auf beiden Seiten. Laeuft auf der CPU; neben einem Training ist die Laufzeit
# GEBREMST (CLAUDE.md "Messungen laufen EXKLUSIV", Stand 2026-12-05). Start im Terminal-Tab, ohne Pipe:
#   & .\tools\chains\entity_g2_b41_arena.ps1 -Seed 1
param(
    [Parameter(Mandatory = $true)][ValidateSet(1, 2)][int]$Seed,
    [int]$Threads = 14,
    [ValidateSet("sequential", "parallel")][string]$BoardCalls = "parallel"
)
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
$env:MOSAIC_ENTITY_NATIVE = "0"
$a = "g2-b28s$Seed"
$b = "g2-b41s$Seed"
$seedArena = 20263101
$t0 = Get-Date

function Assert-Ok([string]$what) {
    if ($LASTEXITCODE -ne 0) { throw "$what fehlgeschlagen ($LASTEXITCODE); Kette haelt an (nicht reparieren, melden)" }
}

foreach ($f in @("models/alphazero_$($a)_leafeu.onnx", "models/alphazero_$($b)_leafeu.onnx", "models/$a.spec.json",
                 "models/$b.spec.json", "evaluations/artifacts/towers_parity_$($b)_leafeu.json")) {
    if (-not (Test-Path $f)) { throw "fehlt: $f" }
}
if ((Get-FileHash "models/$a.spec.json" -Algorithm SHA256).Hash -ne (Get-FileHash "models/$b.spec.json" -Algorithm SHA256).Hash) {
    throw "models/$b.spec.json weicht von $a ab"
}
$out = "evaluations/artifacts/paired_$($a)_vs_$($b)_s$($seedArena)_fixed200.json"
if (Test-Path $out) { throw "Artefakt liegt schon: $out (nicht ueberschreiben, melden)" }
Write-Host "=== $(Get-Date -Format s) Arena $a gegen $b Seed $seedArena (tract beide Seiten, $Threads Threads, $BoardCalls)"
python -X utf8 -u tools/paired_gating.py --model-a "models/alphazero_$($a)_leafeu.onnx" --model-b "models/alphazero_$($b)_leafeu.onnx" --name-a $a --name-b $b --spec-a "models/$a.spec.json" --spec-b "models/$b.spec.json" --max-pairs 200 --fixed-length --sims 400 --c-puct 1.5 --block-size 5 --h1 0.65 --seed $seedArena --threads $Threads --board-calls $BoardCalls --log-games --no-promote-winner --out $out
Assert-Ok "Arena $a gegen $b"
python -X utf8 -u tools/probes/arena_column_probe.py --artifact $out --out "evaluations/artifacts/arena_columns_b41_$($a)_s$seedArena.json"
Assert-Ok "Spalten-Sonde"
python -X utf8 -u tools/plate_points_from_arena.py $out --block 5 --out "evaluations/artifacts/plate_points_b41_$($a)_s$seedArena.json"
Assert-Ok "Plattenpunkte"
Write-Host ("=== {0} Arena g2-b41 Seed {1} fertig, {2:N0} s" -f (Get-Date -Format s), $Seed, ((Get-Date) - $t0).TotalSeconds)
