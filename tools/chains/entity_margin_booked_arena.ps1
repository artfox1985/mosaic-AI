# Ast M, offene Rundenabrechnung, Teil 2 (PREREG_entity_search_generations.md par.6c, Fassung 2026-12-02):
# gespiegelte Arena nach Stammdatei par.7a. Seite A = heutiger g2-Erzeuger (g1-b54, Strafleiste 0,3),
# Seite B = gebuchtes Netz g1-b57 (s1) bzw. g1-b58 (s2) OHNE Strafleiste; je Netz ein Arena-Seed.
# -Stage h2 ist der Rueckfall (nur wenn Stufe main die Uebernahmeregel verfehlt): gebuchtes Netz mit 0,3 (A) gegen 0 (B).
# Erst starten, wenn Teil 1 fertig ist (entity_margin_booked.ps1, Paritaet bestanden) und die Maschine frei ist.
param([ValidateSet("main", "h2")][string]$Stage = "main")
$ErrorActionPreference = "Stop"
$env:MOSAIC_ENTITY_NATIVE = "1"
$ref = "models/alphazero_g1-b54_leafeu.onnx"
$floor03 = "models/entity_g2_generation.spec.json"
# Spec von Seite B heisst nach dem Modell (models/g1-b57.spec.json, g1-b58.spec.json; Strafleiste 0)
if ($Stage -eq "main") {
    $runs = @(
        @{ seed = 20261883; s = 1; a = $ref; na = "g1-b54" },
        @{ seed = 20261884; s = 2; a = $ref; na = "g1-b54" }
    )
} else {
    $runs = @(
        @{ seed = 20261885; s = 1; a = $null; na = $null },
        @{ seed = 20261886; s = 2; a = $null; na = $null }
    )
}
foreach ($r in $runs) {
    $booked = "models/alphazero_g1-b5$($r.s + 6)_leafeu.onnx"
    if (-not (Test-Path $booked)) { throw "fehlt: $booked (Teil 1 fertig?)" }
    $a = if ($r.a) { $r.a } else { $booked }
    $na = if ($r.na) { $r.na } else { "g1-b5$($r.s + 6)_floor03" }
    $nb = "g1-b5$($r.s + 6)"
    $tag = "booked_$Stage"
    $out = "evaluations/artifacts/paired_$($tag)_s$($r.seed).json"
    Write-Host "=== $(Get-Date -Format 'HH:mm:ss') Start $tag Seed $($r.seed): $na gegen $nb"
    python -X utf8 -u tools/paired_gating.py --model-a $a --model-b $booked --name-a $na --name-b $nb --spec-a $floor03 --spec-b "models/g1-b5$($r.s + 6).spec.json" --sims 400 --c-puct 1.5 --block-size 5 --max-pairs 200 --h1 0.65 --seed $r.seed --threads 10 --log-games --out $out
    if ($LASTEXITCODE -ne 0) { throw "$tag Seed $($r.seed) fehlgeschlagen ($LASTEXITCODE)" }
    python -X utf8 -u tools/probes/arena_column_probe.py --artifact $out --out "evaluations/artifacts/arena_columns_$($tag)_s$($r.seed).json"
    if ($LASTEXITCODE -ne 0) { throw "Spalten $tag Seed $($r.seed) fehlgeschlagen" }
    python -X utf8 -u tools/plate_points_from_arena.py $out --block 5 --out "evaluations/artifacts/plate_points_$($tag)_s$($r.seed).json"
    if ($LASTEXITCODE -ne 0) { throw "Platten $tag Seed $($r.seed) fehlgeschlagen" }
}
Write-Host "Buchung Teil 2 ($Stage) fertig"
