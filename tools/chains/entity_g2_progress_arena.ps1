# Fortschritts-Lauf gegen den Erzeuger g1-b58 (PREREG_entity_g2_window.md par.9, "Fortschritt": feste 200 Paare je
# Seed, sonst Bauform des Tors). Gespiegelt wie das Tor: Referenz g1-b58 auf Seite A, Kandidat auf Seite B, jede Seite
# mit ihrer eigenen Spec; @400, c_puct 1,5, Blockgroesse 5, h1 0,65, Basis-Seed 20263101, `--fixed-length`.
# Gelesen wird die gepoolte Margin Kandidat minus g1-b58 auf Block-Ebene ueber beide Seeds: Fortschritt, wenn die
# untere Grenze des 95-%-KI ueber 0 liegt.
# Die Kette baut nichts: Export (mit A1) und bei Tuerme-Netzen die Paritaet muessen liegen.
# Inferenz nach -Inference auf BEIDEN Seiten (native = Default, wie die Tore gegen g1-b58).
# Laeuft auf der CPU; neben einem Training oder einer Auswertung ist die Laufzeit GEBREMST. Start ohne Pipe:
# Mehrere Kandidaten laufen nacheinander.
#   & .\tools\chains\entity_g2_progress_arena.ps1 -Candidates g2-b28s1,g2-b28s2
# -BoardCalls: Standard sequential. Mit nativer Inferenz ist parallel LANGSAMER (gemessen 2026-12-06, je 10 Partien,
# neben einem GPU-Training: Einzelnetze 12,2 gegen 10,2 s je Partie, Tuerme 20,6 gegen 15,2 s, bei mehr als doppelter
# CPU-Zeit; evaluations/artifacts/board_calls_native_*.json). parallel lohnt nur mit tract (-24 % Wanduhr beim Bau).
param(
    [Parameter(Mandatory = $true)][ValidatePattern('^g2-b[0-9]+[a-d]?s[12]$')][string[]]$Candidates,
    [ValidateSet("native", "tract")][string]$Inference = "native",
    [int]$Threads = 14,
    [ValidateSet("sequential", "parallel")][string]$BoardCalls = "sequential"
)
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
$reference = "g1-b58"
$seedArena = 20263101

function Assert-Ok([string]$what) {
    if ($LASTEXITCODE -ne 0) { throw "$what fehlgeschlagen ($LASTEXITCODE); Kette haelt an (nicht reparieren, melden)" }
}

foreach ($Candidate in $Candidates) {
    $t0 = Get-Date
    foreach ($f in @("models/alphazero_$($reference)_leafeu.onnx", "models/alphazero_$($Candidate)_leafeu.onnx",
                     "models/$reference.spec.json", "models/$Candidate.spec.json")) {
        if (-not (Test-Path $f)) { throw "fehlt: $f" }
    }
    $out = "evaluations/artifacts/progress_$($reference)_vs_$($Candidate)_s$($seedArena)_fixed200.json"
    if (Test-Path $out) { throw "Artefakt liegt schon: $out (nicht ueberschreiben, melden)" }
    $env:MOSAIC_ENTITY_NATIVE = $(if ($Inference -eq "native") { "1" } else { "0" })
    Write-Host "=== $(Get-Date -Format s) Fortschritts-Lauf: A = $reference gegen B = $Candidate, Seed $seedArena ($Inference, $Threads Threads, $BoardCalls)"
    python -X utf8 -u tools/paired_gating.py --model-a "models/alphazero_$($reference)_leafeu.onnx" --model-b "models/alphazero_$($Candidate)_leafeu.onnx" --name-a $reference --name-b $Candidate --spec-a "models/$reference.spec.json" --spec-b "models/$Candidate.spec.json" --max-pairs 200 --fixed-length --sims 400 --c-puct 1.5 --block-size 5 --h1 0.65 --seed $seedArena --threads $Threads --board-calls $BoardCalls --log-games --no-promote-winner --out $out
    Assert-Ok "Arena $reference gegen $Candidate"
    python -X utf8 tools/probes/arena_round_breakdown.py $out --out "evaluations/artifacts/progress_$($Candidate)_rounds.json"
    Assert-Ok "Runden-Auswertung"
    python -X utf8 -u tools/probes/arena_column_probe.py --artifact $out --out "evaluations/artifacts/progress_$($Candidate)_columns.json"
    Assert-Ok "Spalten-Sonde"
    python -X utf8 -u tools/plate_points_from_arena.py $out --block 5 --out "evaluations/artifacts/progress_$($Candidate)_plate_points.json"
    Assert-Ok "Plattenpunkte"
    Write-Host ("=== {0} Fortschritts-Lauf {1} fertig, {2:N0} s" -f (Get-Date -Format s), $Candidate, ((Get-Date) - $t0).TotalSeconds)
}
