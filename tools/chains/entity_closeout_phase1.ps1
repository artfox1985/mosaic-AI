# Abschluss der Entity-Linie, Phase 1 (PREREG_entity_closeout_arms.md par.3/par.6).
# Je Arm: Training ab u04374 mit dem Arm-Knopf (Budget = gleiche Wanduhr, par.6), danach der Endstand
# ohne Suche gegen Tessa @400, 100 Paare, fester Umfang, Seed 20266910 fuer alle Arme, Kennzahlen.
# Exklusiv, Start im Terminal-Tab. Aufruf aus dem Repo-Wurzelverzeichnis:
#   powershell -ExecutionPolicy Bypass -File tools/chains/entity_closeout_phase1.ps1
$start = "evaluations/artifacts/ppo_k2_cont/ppo_u04374.pth"
$recipe = "models/ppo_entity.recipe.json"
$root = "evaluations/artifacts/closeout"
# Arm, Ende-Update (letzter Index + 1), Zusatz-Schalter
$arms = @(
    @("C", 4875, @()),
    @("L", 4875, @("--gae-lambda", "0.8")),
    @("T", 4475, @("--tessa-games", "26")),
    @("D", 4875, @("--lr-schedule", "cosine")),
    @("S", 4875, @("--style-opponent-frac", "0.5")),
    @("O", 4750, @("--learn-opponent-moves"))
)
foreach ($a in $arms) {
    $name = $a[0]; $end = $a[1]; $extra = $a[2]
    $dir = "$root/$name"
    $last = "{0:D5}" -f ($end - 1)
    $ckpt = "$dir/ppo_u$last.pth"
    if (-not (Test-Path $ckpt)) {
        Write-Host "=== Arm $name Training bis $end $(Get-Date -Format s) ==="
        python -X utf8 -u tools/ppo/ppo_train.py --recipe $recipe --resume $start --out-dir $dir --updates $end @extra
        if ($LASTEXITCODE -ne 0) { Write-Host "ABBRUCH Training $name (Exit $LASTEXITCODE)"; exit 1 }
    }
    $out = "$dir/vs_tessa_seed20266910.json"
    if (-not (Test-Path $out)) {
        Write-Host "=== Arm $name gegen Tessa $(Get-Date -Format s) ==="
        python -X utf8 -u tools/ppo/nosearch_match.py --a $ckpt --b models/alphazero_v35-b16_brierbest.onnx --b-tessa `
            --b-spec models/v35-b16_brierbest.spec.json --b-sims 400 --b-c-puct 1.5 --pairs 100 --block-size 5 `
            --n-envs 40 --seed 20266910 --name-a "arm_$name" --name-b tessa --log-games --out $out
        if ($LASTEXITCODE -ne 0) { Write-Host "ABBRUCH Tessa-Messung $name (Exit $LASTEXITCODE)"; exit 1 }
        python -X utf8 tools/ppo/nosearch_standard_metrics.py $out --out "$dir/vs_tessa_seed20266910_metrics.json"
        if ($LASTEXITCODE -ne 0) { Write-Host "ABBRUCH Kennzahlen $name"; exit 1 }
    }
}
Write-Host "=== fertig $(Get-Date -Format s) ==="
