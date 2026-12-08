# Wert-Tausch-Arena (PREREG_entity_value_metric_validation.md par.2): zwei Tuerme-Staende, die sich NUR im Wert-Turm
# unterscheiden, gegeneinander. A = Stand mit dem besseren Brier, B = der schlechtere; Margin B minus A.
# Schritte: (1) tools/probes/towers_value_swap_check.py (ausserhalb S3 bitgleich, sonst Abbruch), (2) Export beider
# Staende mit Blatt eu OHNE A1 (tools/export_towers_onnx.py; die Suche liest damit in allen Runden den Hauptkopf, also
# die Groesse, auf der die Offline-Kennzahlen gerechnet sind), (3) Paritaet (tools/probes/towers_parity.py --leaf eu),
# (4) Arena: feste 200 Paare, @400, c_puct 1,5, Blockgroesse 5, h1 0,65, Basis-Seed 20263101, Inferenz nach -Inference,
# Spec beider Seiten = models/g2-b28sN.spec.json (wie g2-b41), (5) Runden-, Spalten- und Platten-Auswertung.
# Vorhandene Exporte und Paritaeten werden wiederverwendet; ein vorhandenes Arena-Artefakt haelt die Kette an.
# Laeuft auf der CPU; neben einem Training ist die Laufzeit GEBREMST. Start im Terminal-Tab, ohne Pipe:
#   & .\tools\chains\entity_g2_value_swap_arena.ps1 -Tag w1 -A g2-b35s1_p2row_ep1 -B g2-b35s1_p2row_ep8 -Seed 1
# -BoardCalls: Standard sequential. Mit nativer Inferenz ist parallel LANGSAMER (gemessen 2026-12-06, je 10 Partien,
# neben einem GPU-Training: Einzelnetze 12,2 gegen 10,2 s je Partie, Tuerme 20,6 gegen 15,2 s, bei mehr als doppelter
# CPU-Zeit; evaluations/artifacts/board_calls_native_*.json). parallel lohnt nur mit tract (-24 % Wanduhr beim Bau).
# -ModelB / -SpecB (Kalibrierungs-Arena w7, PREREG_entity_value_metric_validation.md par.7c): Seite B spielt den
# Checkpoint -ModelB unter dem Namen -B mit der Spec -SpecB. Ohne die beiden Schalter Bestand (Checkpoint = -B, Spec
# beider Seiten gleich). Ist -ModelB derselbe Stand wie -A, entfaellt die Wert-Tausch-Pruefung (nichts zu vergleichen).
#   & .\tools\chains\entity_g2_value_swap_arena.ps1 -Tag w7 -A g2-b35s1_p2row_ep8 -B g2-b66s1 -ModelB g2-b35s1_p2row_ep8 -SpecB models/g2-b66s1.spec.json -Seed 1
# -ModelA / -SpecA (Zusatz-Arena w8 ohne Huelle, PREREG_entity_value_metric_validation.md par.7c), symmetrisch zu B:
# Seite A spielt den Checkpoint -ModelA unter dem Namen -A mit der Spec -SpecA. Ohne die beiden Schalter Bestand
# (Checkpoint = -A, Spec = models/g2-b28sN.spec.json). -A bleibt der Name (--name-a, Artefaktname).
#   & .\tools\chains\entity_g2_value_swap_arena.ps1 -Tag w8 -A g2-b69s1 -ModelA g2-b35s1_p2row_ep8 -SpecA models/g2-b69s1.spec.json -B g2-b70s1 -ModelB g2-b35s1_p2row_ep8 -SpecB models/g2-b70s1.spec.json -Seed 1
# Arena w9 (par.7e) am gemeinsamen Netz mit Rundenbloecken: -A g2-b28sN -B g2-b78sN -ModelB g2-b28sN -SpecB models/g2-b78sN.spec.json
# -MaxPairs: Standard 200 (registrierter Aufbau). Kleiner nur fuer einen Kurzbeleg, dann mit eigenem -Tag.
param(
    [Parameter(Mandatory = $true)][ValidatePattern('^w[0-9]+$')][string]$Tag,
    [Parameter(Mandatory = $true)][string]$A,
    [Parameter(Mandatory = $true)][string]$B,
    [Parameter(Mandatory = $true)][ValidateSet(1, 2)][int]$Seed,
    [ValidateSet("native", "tract")][string]$Inference = "native",
    [int]$Threads = 14,
    [ValidateSet("sequential", "parallel")][string]$BoardCalls = "sequential",
    [string]$ModelB = "",
    [string]$SpecB = "",
    [string]$ModelA = "",
    [string]$SpecA = "",
    [ValidateRange(1, 200)][int]$MaxPairs = 200
)
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
# Export und Paritaet laufen ohne den Schalter (towers_parity.py verlangt das und prueft tract UND nativ selbst);
# der Schalter fuer die Arena wird erst unmittelbar vor ihr gesetzt.
$env:MOSAIC_ENTITY_NATIVE = "0"
$seedArena = 20263101
$spec = "models/g2-b28s$Seed.spec.json"
$modelA = $(if ($ModelA) { $ModelA } else { $A })
$specA = $(if ($SpecA) { $SpecA } else { $spec })
$modelB = $(if ($ModelB) { $ModelB } else { $B })
$specB = $(if ($SpecB) { $SpecB } else { $spec })
$t0 = Get-Date

function Assert-Ok([string]$what) {
    if ($LASTEXITCODE -ne 0) { throw "$what fehlgeschlagen ($LASTEXITCODE); Kette haelt an (nicht reparieren, melden)" }
}

foreach ($f in @("models/alphazero_$modelA.pth", "models/alphazero_$modelB.pth", $specA, $specB)) {
    if (-not (Test-Path $f)) { throw "fehlt: $f" }
}
$out = "evaluations/artifacts/value_swap_$($Tag)_s$($Seed)_$($A)_vs_$($B)_s$($seedArena)_fixed$($MaxPairs).json"
if (Test-Path $out) { throw "Artefakt liegt schon: $out (nicht ueberschreiben, melden)" }

if ($modelB -ne $modelA) {
    python -X utf8 tools/probes/towers_value_swap_check.py --a $modelA --b $modelB --out "evaluations/artifacts/value_swap_$($Tag)_s$($Seed)_check.json"
    Assert-Ok "Wert-Tausch-Pruefung"
} else {
    Write-Host "=== Seite B spielt denselben Checkpoint wie A ($modelA); Wert-Tausch-Pruefung entfaellt, Unterschied nur in der Spec ($specA gegen $specB)"
}
foreach ($v in @($modelA, $modelB) | Select-Object -Unique) {
    # Gemeinsames Netz (Arena w9, g2-b28sN: kein Tuerme-Export, also keine Quellen-Datei): Export liegt vor, die native
    # Paritaet als entity_native_margin_parity_<Version>.json (wie tools/chains/entity_g2_towers_a1_arena.ps1).
    $onnxV = "models/alphazero_$($v)_leafeu.onnx"
    $singleParity = "evaluations/artifacts/entity_native_margin_parity_$($v).json"
    if ((Test-Path $onnxV) -and -not (Test-Path "$onnxV.sources.json") -and (Test-Path $singleParity)) {
        $parSingle = Get-Content $singleParity -Raw -Encoding utf8 | ConvertFrom-Json
        if (-not $parSingle.bestanden) { throw "$($singleParity): Paritaet nicht bestanden" }
        if ((Get-Item $singleParity).LastWriteTime -lt (Get-Item $onnxV).LastWriteTime) { throw "$singleParity aelter als $onnxV" }
        Write-Host "=== $v ist ein gemeinsames Netz (keine Tuerme-Quellen): Paritaet aus $singleParity"
        continue
    }
    if (-not (Test-Path "models/alphazero_$($v)_leafeu.onnx")) {
        Write-Host "=== $(Get-Date -Format s) Export $v (Blatt eu, ohne A1)"
        python -X utf8 tools/export_towers_onnx.py --version $v --margin-leaf-mode eu
        Assert-Ok "Export $v"
    }
    $parity = "evaluations/artifacts/towers_parity_$($v)_leafeu.json"
    if (-not (Test-Path $parity)) {
        Write-Host "=== $(Get-Date -Format s) Paritaet $v"
        python -X utf8 -u tools/probes/towers_parity.py --version $v --leaf eu --out $parity
        Assert-Ok "Paritaet $v"
    }
}
# Inferenz der Arena, auf beiden Seiten gleich: native = eigene Tuerme-Inferenz (Default), tract = wie W1 Seed 1.
$env:MOSAIC_ENTITY_NATIVE = $(if ($Inference -eq "native") { "1" } else { "0" })
Write-Host "=== $(Get-Date -Format s) Arena $Tag Seed $($Seed): A = $A (Checkpoint $modelA, $specA) gegen B = $B (Checkpoint $modelB, $specB), Seed $seedArena, $MaxPairs Paare ($Inference, $Threads Threads, $BoardCalls)"
python -X utf8 -u tools/paired_gating.py --model-a "models/alphazero_$($modelA)_leafeu.onnx" --model-b "models/alphazero_$($modelB)_leafeu.onnx" --name-a $A --name-b $B --spec-a $specA --spec-b $specB --max-pairs $MaxPairs --fixed-length --sims 400 --c-puct 1.5 --block-size 5 --h1 0.65 --seed $seedArena --threads $Threads --board-calls $BoardCalls --log-games --no-promote-winner --out $out
Assert-Ok "Arena $A gegen $B"
python -X utf8 tools/probes/arena_round_breakdown.py $out --out "evaluations/artifacts/value_swap_$($Tag)_s$($Seed)_rounds.json"
Assert-Ok "Runden-Auswertung"
python -X utf8 -u tools/probes/arena_column_probe.py --artifact $out --out "evaluations/artifacts/value_swap_$($Tag)_s$($Seed)_columns.json"
Assert-Ok "Spalten-Sonde"
python -X utf8 -u tools/plate_points_from_arena.py $out --block 5 --out "evaluations/artifacts/value_swap_$($Tag)_s$($Seed)_plate_points.json"
Assert-Ok "Plattenpunkte"
Write-Host ("=== {0} Wert-Tausch-Arena {1} Seed {2} fertig, {3:N0} s" -f (Get-Date -Format s), $Tag, $Seed, ((Get-Date) - $t0).TotalSeconds)
