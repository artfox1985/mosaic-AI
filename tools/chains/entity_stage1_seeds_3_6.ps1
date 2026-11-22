# Stufe 1 der Entity-Prereg (evaluations/PREREG_entity_attention_architecture.md par.6.2):
# Seeds 3-6, je Seed erst fs_2d, dann fs_entity, nacheinander auf der GPU.
# Bricht beim ersten Fehler ab. Aufruf aus dem Repo-Wurzelverzeichnis:
#   powershell -ExecutionPolicy Bypass -File tools/chains/entity_stage1_seeds_3_6.ps1
foreach ($s in 3, 4, 5, 6) {
    foreach ($a in 'fs_2d', 'fs_entity') {
        Write-Host "=== Start $a seed $s $(Get-Date -Format s) ==="
        python -X utf8 -u train.py --recipe models/entity_stage1.recipe.json --class $a --name "entity-s1-$a-seed$s" --seed $s
        if ($LASTEXITCODE -ne 0) { Write-Host "ABBRUCH bei $a seed $s (Exit $LASTEXITCODE)"; exit 1 }
    }
}
Write-Host "=== Kette fertig $(Get-Date -Format s) ==="
