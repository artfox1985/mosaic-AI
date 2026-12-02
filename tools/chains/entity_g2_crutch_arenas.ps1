# Abbau der Blattwert-Kruecken mit dem g2-Erzeuger (PREREG_entity_search_knobs.md par.4f, Fassung 2026-12-02).
# Gespiegelt nach Stammdatei par.7a: Seite A = mit Kruecke, Seite B = ohne. Erst H2 (Strafleiste 0,3 gegen 0),
# dann Huelle (envelope_search_c 1,0 gegen 0). Je zwei Seeds, Deckel 200 Paare, SPRT p0 0,50 gegen p1 0,65.
# Wartet nicht selbst auf die Sims-Vorstufe: erst starten, wenn sie fertig ist (Exklusivitaet).
$ErrorActionPreference = "Stop"
$env:MOSAIC_ENTITY_NATIVE = "1"
$net = "models/alphazero_entity-marginlam03a1-s2_leafeu.onnx"
$runs = @(
    @{ tag = "h2_floor"; a = "models/entity_g2_generation_floor03.spec.json"; b = "models/entity_g2_generation.spec.json"; na = "lam03a1_floor03"; nb = "lam03a1_floor0"; seeds = @(20261881, 20261882) },
    @{ tag = "hull"; a = "models/entity_g2_generation.spec.json"; b = "models/entity_g2_generation_nohull.spec.json"; na = "lam03a1_hull1"; nb = "lam03a1_hull0"; seeds = @(20261891, 20261892) }
)
foreach ($r in $runs) {
    foreach ($seed in $r.seeds) {
        $out = "evaluations/artifacts/paired_crutch_$($r.tag)_s$seed.json"
        Write-Host "=== $(Get-Date -Format 'HH:mm:ss') Start $($r.tag) Seed $seed"
        python -X utf8 -u tools/paired_gating.py --model-a $net --model-b $net --name-a $r.na --name-b $r.nb --spec-a $r.a --spec-b $r.b --sims 400 --c-puct 1.5 --block-size 5 --max-pairs 200 --h1 0.65 --seed $seed --threads 10 --log-games --out $out
        if ($LASTEXITCODE -ne 0) { throw "$($r.tag) Seed $seed fehlgeschlagen ($LASTEXITCODE)" }
        python -X utf8 -u tools/probes/arena_column_probe.py --artifact $out --out "evaluations/artifacts/arena_columns_crutch_$($r.tag)_s$seed.json"
        if ($LASTEXITCODE -ne 0) { throw "Spalten $($r.tag) Seed $seed fehlgeschlagen" }
        python -X utf8 -u tools/plate_points_from_arena.py $out --block 5 --out "evaluations/artifacts/plate_points_crutch_$($r.tag)_s$seed.json"
        if ($LASTEXITCODE -ne 0) { throw "Platten $($r.tag) Seed $seed fehlgeschlagen" }
    }
}
Write-Host "Kruecken-Arenen fertig"
