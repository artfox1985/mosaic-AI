# g2-b30: Akteur und Kritiker aus zwei fertigen Netzen (PREREG_entity_g2_window.md par.5b, Absatz
# "g2-b30: Akteur und Kritiker aus zwei fertigen Netzen"). Kein Training.
# Netz g2-b30sN = policy von g2-b25sN (Policy-Epoche 7 mit A1), alle anderen Ausgaenge von g2-b28sN (Epoche 2 mit A1),
# Export tools/export_actor_critic_onnx.py, Paritaet tools/probes/actor_critic_parity.py.
# Danach zwei gespiegelte Arenen je Seed, feste 200 Paare mit mitgeschriebenem SPRT (--fixed-length), @400, c_puct 1,5,
# Blockgroesse 5, Basis-Seed 20263101:  A = g2-b28sN, B = g2-b30sN (nur die Policy verschieden), dann
# A = g2-b25sN, B = g2-b30sN (nur Wert, points und opp_points verschieden).
# INFERENZPFAD: tract auf BEIDEN Seiten, wie registriert und wie Seed 1 gelaufen ist. Seit dem Wheel vom 2026-12-04
# laedt die native Entity-Inferenz das zusammengesetzte ONNX; damit beide Seeds denselben Pfad haben, bleibt hier
# ausdruecklich "0" (net.rs entity_native_enabled schaltet nur bei exakt "1").
# -BoardCalls parallel: beide Brett-Aufrufe eines Blocks gleichzeitig (Records gleich, Byte-Vergleich 2026-12-04,
# evaluations/paired_gating_board_calls_bytecheck.json); Seed 1 lief sequential.
# Start im Terminal-Tab, ohne Pipe und ohne Umleitung:  & .\tools\chains\entity_g2_b30.ps1 -Seed 1
param([Parameter(Mandatory = $true)][ValidateSet(1, 2)][int]$Seed, [int]$Threads = 14, [switch]$SkipArena,
      [ValidateSet("sequential", "parallel")][string]$BoardCalls = "sequential")
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
function Assert-Ok($what) { if ($LASTEXITCODE -ne 0) { throw "$what fehlgeschlagen ($LASTEXITCODE)" } }
$env:MOSAIC_ENTITY_NATIVE = "0"

$actor = "g2-b25s$Seed"; $critic = "g2-b28s$Seed"; $comb = "g2-b30s$Seed"
foreach ($v in @($actor, $critic)) {
    foreach ($f in @("models/alphazero_$v.pth", "models/alphazero_$($v)_leafeu.onnx", "models/$v.spec.json")) {
        if (-not (Test-Path $f)) { throw "fehlt: $f (Arena-Stand des Arms; nicht selbst nachbauen, melden)" }
    }
}
$hA = (Get-FileHash "models/$actor.spec.json" -Algorithm SHA256).Hash
$hC = (Get-FileHash "models/$critic.spec.json" -Algorithm SHA256).Hash
if ($hA -ne $hC) { throw "Specs von $actor und $critic verschieden; Bauform setzt gleiche Spec voraus" }
if (-not (Test-Path "models/$comb.spec.json")) { Copy-Item "models/$critic.spec.json" "models/$comb.spec.json" }
if ((Get-FileHash "models/$comb.spec.json" -Algorithm SHA256).Hash -ne $hC) { throw "models/$comb.spec.json weicht von $critic ab" }

Write-Host "=== $(Get-Date -Format s) Export $comb (policy $actor, Wert $critic)"
python -X utf8 tools/export_actor_critic_onnx.py --actor $actor --critic $critic --version $comb --margin-leaf-mode eu
Assert-Ok "Export $comb"
Write-Host "=== $(Get-Date -Format s) Paritaet $comb (tract)"
python -X utf8 -u tools/probes/actor_critic_parity.py --actor $actor --critic $critic --combined $comb
Assert-Ok "Paritaet $comb (bei Abbruch NICHT reparieren, Log melden)"
if ($SkipArena) { Write-Host "=== Arena uebersprungen (-SkipArena)"; exit 0 }

$seedArena = 20263101
foreach ($a in @($critic, $actor)) {
    $outA = "evaluations/artifacts/paired_$($a)_vs_$($comb)_s$($seedArena)_fixed200.json"
    if (Test-Path $outA) { throw "Artefakt liegt schon: $outA (nicht ueberschreiben, melden)" }
    Write-Host "=== $(Get-Date -Format s) Arena $a gegen $comb Seed $seedArena (tract beide Seiten)"
    python -X utf8 -u tools/paired_gating.py --model-a "models/alphazero_$($a)_leafeu.onnx" --model-b "models/alphazero_$($comb)_leafeu.onnx" --name-a $a --name-b $comb --spec-a "models/$a.spec.json" --spec-b "models/$comb.spec.json" --max-pairs 200 --fixed-length --sims 400 --c-puct 1.5 --block-size 5 --h1 0.65 --seed $seedArena --threads $Threads --board-calls $BoardCalls --log-games --no-promote-winner --out $outA
    Assert-Ok "Arena $a gegen $comb"
    python -X utf8 -u tools/probes/arena_column_probe.py --artifact $outA --out "evaluations/artifacts/arena_columns_b30_$($a)_s$seedArena.json"
    Assert-Ok "Spalten-Sonde $a"
    python -X utf8 -u tools/plate_points_from_arena.py $outA --block 5 --out "evaluations/artifacts/plate_points_b30_$($a)_s$seedArena.json"
    Assert-Ok "Plattenpunkte $a"
}
Write-Host "=== $(Get-Date -Format s) Kette g2-b30 Seed $Seed fertig"
