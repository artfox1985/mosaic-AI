# Diagnose-Arena der Entity-Prereg (evaluations/PREREG_entity_attention_architecture.md par.10):
# fs_entity (Seed 5, _best) gegen Tessa (v35-b16_brierbest), 400 Sims, Tessas Spec auf beiden Seiten,
# SPRT mit Fruehstopp (kein --fixed-length), Deckel 200 Paare je Arena-Seed, Blockgroesse 5.
# Wiederaufnehmbar ueber --resume (Zwischenstand <out>.partial.json nach jedem Block).
# Aufruf aus dem Repo-Wurzelverzeichnis:
#   powershell -ExecutionPolicy Bypass -File tools/chains/entity_vs_tessa_arena.ps1
foreach ($seed in 20265301, 20265302) {
    $out = "evaluations/artifacts/entity_vs_tessa_arena_seed$seed.json"
    if (Test-Path $out) { Write-Host "=== Seed $seed fertig, uebersprungen ==="; continue }
    Write-Host "=== Start Arena-Seed $seed $(Get-Date -Format s) ==="
    python -X utf8 -u tools/paired_gating.py `
        --model-a models/alphazero_entity-s1-fs_entity-seed5_best.onnx --name-a entity-s1-fs_entity-seed5_best `
        --model-b models/alphazero_v35-b16_brierbest.onnx --name-b v35-b16_brierbest `
        --spec-a models/v35-b16_brierbest.spec.json --spec-b models/v35-b16_brierbest.spec.json `
        --sims 400 --block-size 5 --max-pairs 200 --no-promote-winner --log-games `
        --seed $seed --out $out --resume
    if ($LASTEXITCODE -ne 0) { Write-Host "ABBRUCH bei Seed $seed (Exit $LASTEXITCODE)"; exit 1 }
}
Write-Host "=== Arena fertig $(Get-Date -Format s) ==="
