# Auswertung der Fit-Partien von g2-b87 (evaluations/PREREG_entity_g3_experiment_plan.md par.9 Schritt 1, Fit-Regel
# par.8). Gleiche Bauform wie die Ursachen-Klassen an g2-b28s1 (PREREG_entity_leaf_value_calibration.md
# par.8.2): Dump je Klasse mit tools/checkpoint_val_eval.py, dann Partie-Bootstrap des Versatzes und der Steigung,
# dann der Faktor-Fit (ohne Spec-Schreiben).
$ErrorActionPreference = "Stop"
$valEnv = "tools/chains/entity_g2_tessa_val_eval_env.json"
$names = @()
foreach ($s in 1, 2) {
    foreach ($p in 2, 1) {
        $tag = "g2-b87s${s}_fit${p}pass"
        $dir = "data/value_dump_$tag"
        if (-not (Test-Path "$dir/alphazero_g2-b87s$s.npz")) {
            python -X utf8 -u tools/checkpoint_val_eval.py --checkpoints "models/alphazero_g2-b87s$s.pth" `
                --val-list "data/leafsample/window_${tag}_val.txt" --train-manifest $valEnv --device cuda --threads 2 `
                --allow-build --dump-predictions $dir `
                --out "evaluations/artifacts/leaf_value_round_scale_dump_eval_$tag.json"
            if ($LASTEXITCODE -ne 0) { throw "Dump $tag fehlgeschlagen" }
        }
        $names += "s${s}_${p}pass=$dir/alphazero_g2-b87s$s.npz"
    }
}
python -X utf8 -u tools/probes/value_offset_game_bootstrap.py --dumps @names --out evaluations/artifacts/value_offset_g2-b87_fit.json
if ($LASTEXITCODE -ne 0) { throw "Bootstrap fehlgeschlagen" }
python -X utf8 -u tools/probes/leaf_value_round_scale_fit.py --allow-round-blocks --dumps @names --out evaluations/artifacts/leaf_value_round_scale_fit_g2-b87_fit.json
if ($LASTEXITCODE -ne 0) { throw "Fit fehlgeschlagen" }
Write-Output "FERTIG"
