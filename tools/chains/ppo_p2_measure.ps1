# PPO-P2 Messpunkte (evaluations/PREREG_ppo_entity_training.md par.5, P2 "Messpunkte").
# Je Stand u00249..u00949 drei Matches (argmax, 1.000 Paare, Blockgroesse 5, Seed 20265401):
# gegen den P1-Endstand, gegen den vorigen Messpunkt, gegen das Startnetz. An u00549 und u00949
# zusaetzlich Logs + Standard-Kennzahlen und eigenes Tiling gegen den Loeser (wie par.9.4).
# Aufruf aus dem Repo-Wurzelverzeichnis, NACH dem Ende von P2:
#   powershell -ExecutionPolicy Bypass -File tools/chains/ppo_p2_measure.ps1
$d = "evaluations/artifacts/ppo_p2"
$p1end = "evaluations/artifacts/ppo_p1_run1/ppo_u00299.pth"
$start = "models/alphazero_entity-g1-pv.pth"
$prev = "evaluations/artifacts/ppo_p1_run2/ppo_u00149.pth"
$common = @("--pairs", "1000", "--block-size", "5", "--seed", "20265401")
function Invoke-Match([string[]]$a) {
    python -X utf8 -u tools/ppo/nosearch_match.py @a @common
    if ($LASTEXITCODE -ne 0) { Write-Host "ABBRUCH Match (Exit $LASTEXITCODE): $a"; exit 1 }
}
foreach ($u in 249, 349, 449, 549, 649, 749, 849, 949) {
    $tag = "u{0:D5}" -f $u
    $ck = "$d/ppo_$tag.pth"
    Write-Host "=== $tag $(Get-Date -Format s) ==="
    Invoke-Match @("--a", $ck, "--b", $p1end, "--out", "$d/match_${tag}_vs_p1end.json")
    Invoke-Match @("--a", $ck, "--b", $prev, "--out", "$d/match_${tag}_vs_prev.json")
    Invoke-Match @("--a", $ck, "--b", $start, "--out", "$d/match_${tag}_vs_start.json")
    if ($u -eq 549 -or $u -eq 949) {
        Invoke-Match @("--a", $ck, "--b", $start, "--name-a", "ppo_$tag", "--name-b", "start", "--log-games", "--out", "$d/accept_${tag}_vs_start_logs.json")
        python -X utf8 tools/ppo/nosearch_standard_metrics.py "$d/accept_${tag}_vs_start_logs.json" --out "$d/accept_${tag}_vs_start_metrics.json"
        if ($LASTEXITCODE -ne 0) { Write-Host "ABBRUCH Kennzahlen $tag"; exit 1 }
        Invoke-Match @("--a", $ck, "--b", $ck, "--tiling-b", "solver", "--name-a", "ppo_${tag}_own_tiling", "--name-b", "ppo_${tag}_solver_tiling", "--log-games", "--out", "$d/accept_${tag}_own_vs_solver_tiling.json")
        python -X utf8 tools/ppo/nosearch_standard_metrics.py "$d/accept_${tag}_own_vs_solver_tiling.json" --out "$d/accept_${tag}_own_vs_solver_metrics.json"
        if ($LASTEXITCODE -ne 0) { Write-Host "ABBRUCH Kennzahlen Loeser $tag"; exit 1 }
    }
    $prev = $ck
}
Write-Host "=== fertig $(Get-Date -Format s) ==="
