# DAgger-Schueler g3-b20 (evaluations/PREREG_entity_net_tiling.md par.4i-h-3: g3-b20 trainiert, Offline-Abstand zu g3-b16):
# Arena g3-b20sN (Seite B, Netz OHNE die 92 Loeser-Eingaenge, Lehrer-Rumpf g3-b16) gegen g3-b18sN (Seite A, Bestand), Seed gegen Seed.
# Zweck laut par.4i-h-4 (DAgger-Schueler spielt S0 und ST):
#   Arm S0 (Standard): beide Seiten S0 aus der Spec (tiling_value_select 1); g3-b20sN ist eine Spec-Kopie von g3-b18sN.
#     Misst, was die fehlenden 92 Loeser-Eingaenge bei GLEICHEM Tiling kosten (reine Eingabefrage).
#   Arm ST (-ST): Seite B zusaetzlich mit ST (Spec-Feld tiling_leaf_enumeration 1), Seite A unveraendert. Misst den Schueler in
#     der Form, in der die Linie ihn einsetzen wuerde (S0 plus ST wie in par.4i-g). Vorbild: g3-b14, Arena t74-t77 (par.4i-f),
#     dort holte ST nur +0,46 zurueck.
# Aufbau 1:1 wie tools/chains/entity_g3_b23_arena.ps1 und entity_g3_b14_arena.ps1 (zwei Paesse roh ueber single_pass_other_val 0,
# 200 Paare @400, c_puct 1,5, Block 5, nativ, sequential, --log-games, --no-promote-winner, sechs Kennzahlen plus Runden und
# Chip-Nutzung). Spec-Kopien mit dem Pass-Feld (und bei -ST dem ST-Feld auf Seite B) unter evaluations/artifacts/<prefix>_specs/.
# Jede MOSAIC_*-Variable ausser MOSAIC_ENTITY_NATIVE ist verboten.
# Tags / Arena-Seeds (vor dem Bau gegreppt ueber alle Zweige, Arbeitsbaum, evaluations/artifacts-Dateinamen und logs/;
# Hoechstwerte vorher: Tag t88, Arena-Seed 20261417 in tools/chains/*arena*; die Seeds 20261431-20261434 haben nur Treffer
# in logs/seed_corpus_gen_20260822.log, einer Korpus-Seed-Liste, die den ganzen Bereich 2026xxxx durchzaehlt; sonst null Treffer):
#   Arm S0: Seed 1 -> t89 / 20261431, Seed 2 -> t90 / 20261432.
#   Arm ST: Seed 1 -> t91 / 20261433, Seed 2 -> t92 / 20261434.
# Leseregel: gepoolt 80 Bloecke ueber beide Seeds, B minus A (Margin); z <= -2 = g3-b20 schwaecher, z >= 2 staerker, sonst kein Nachweis.
# Status: logs/g3_b20_arena_s<N>.status (S0) bzw. logs/g3_b20st_arena_s<N>.status (ST), logs/g3_b20st2x_arena_s<N>.status
# (H1), logs/g3_b20str5_arena_s<N>.status (H2); Artefakte
# evaluations/artifacts/g3_b20[st]_<tag>_p2_g3-b20sN_vs_g3-b18sN_s<arenaSeed>_fixed200.json plus _{rounds,columns,plate_points,chips}.json.
# -DryRun: nur Vorpruefungen und Befehl. -Threads 16 ist der Standard der zweiten Maschine (Aufbau siehe entity_g3_b20_arena_remote.md).
# Start im Terminal-Tab, ohne Pipe und ohne Umleitung, NUR auf Wort des Nutzers:
#   pwsh -NoProfile -File tools/chains/entity_g3_b20_arena.ps1 -Seed 1 [-ST] [-DoubleSims] [-Threads 16] [-DryRun]
# Arm H1 (par.4i-h-5, "Die drei Hebel schon in g3", Nutzer 2026-12-17): -ST -DoubleSims. Seite B sucht mit doppeltem
#   Budget: die Spec setzt die Drafting-Sims R1-R4 ABSOLUT je Knotenart (`node_kind_net_sims`, Vorrang vor --sims, siehe
#   engine/src/net_mcts/sim_budget.rs round_adjusted_base_sims), darum verdoppelt die B-Spec node_kind_net_sims und
#   r5_net_sims; dazu --sims-b 800 (Rest-Basis). Seite A unveraendert @400. Tags t95/t96 (gegreppt frei 2026-12-17),
#   Arena-Seeds GLEICH t91/t92 (20261433/34), damit je Block gepaart gegen ST@400 gelesen werden kann.
# Arm H2 (par.4i-h-5, Hebel 2): -ST -R5. Seite B mit ST auch in Runde 5 (Spec-Feld tiling_leaf_round5 1, Wahl nach
#   eigenem Endstand, Netzwert), sonst wie t91/t92 @400. Tags t102/t103 (gegreppt frei 2026-12-18 ueber Arbeitsbaum,
#   alle Zweige, logs/ und Artefaktnamen), Arena-Seeds GLEICH t91/t92 (20261433/34), gepaart je Block gegen ST@400.
# Arm g3-b30 (par.4i-h-8 Schritt B): -ST -RowInfo. Seite B = g3-b30sN (Reihen-Info auf dem Zell-Token, sonst wie g3-b20sN)
#   mit ST, Seite A g3-b18sN, sonst wie t91/t92 @400. Tags t104/t105 (gegreppt frei 2026-12-18), Arena-Seeds GLEICH t91/t92
#   (20261433/34), gepaart je Block gegen t91/t92. Status logs/g3_b30st_arena_s<N>.status.
param(
    [Parameter(Mandatory = $true)][ValidateSet(1, 2)][int]$Seed,
    [int]$Threads = 16,
    [switch]$ST,
    [switch]$DoubleSims,
    [switch]$R5,
    [switch]$RowInfo,
    [switch]$DryRun
)
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
New-Item -ItemType Directory -Force logs | Out-Null
if ($DoubleSims -and -not $ST) { Write-Host "FEHLER: -DoubleSims nur zusammen mit -ST (Arm H1)"; exit 2 }
if ($R5 -and (-not $ST -or $DoubleSims)) { Write-Host "FEHLER: -R5 nur zusammen mit -ST und ohne -DoubleSims (Arm H2)"; exit 2 }
if ($RowInfo -and (-not $ST -or $DoubleSims -or $R5)) { Write-Host "FEHLER: -RowInfo nur zusammen mit -ST, ohne -DoubleSims und -R5 (Arm g3-b30)"; exit 2 }
$prefix = if ($RowInfo) { "g3_b30st" } elseif ($R5) { "g3_b20str5" } elseif ($DoubleSims) { "g3_b20st2x" } elseif ($ST) { "g3_b20st" } else { "g3_b20" }
$status = "logs/$($prefix)_arena_s$Seed.status"
function Fail([string]$why, [int]$code = 1) {
    if (-not $DryRun) { "FEHLER $code $(Get-Date -Format s) $why" | Set-Content $status }
    Write-Host "FEHLER: $why"
    exit $code
}
if ($RowInfo) {
    $tag = @{ 1 = "t104"; 2 = "t105" }[$Seed]
    $arenaSeed = @{ 1 = 20261433; 2 = 20261434 }[$Seed]
} elseif ($R5) {
    $tag = @{ 1 = "t102"; 2 = "t103" }[$Seed]
    $arenaSeed = @{ 1 = 20261433; 2 = 20261434 }[$Seed]
} elseif ($DoubleSims) {
    $tag = @{ 1 = "t95"; 2 = "t96" }[$Seed]
    $arenaSeed = @{ 1 = 20261433; 2 = 20261434 }[$Seed]
} elseif ($ST) {
    $tag = @{ 1 = "t91"; 2 = "t92" }[$Seed]
    $arenaSeed = @{ 1 = 20261433; 2 = 20261434 }[$Seed]
} else {
    $tag = @{ 1 = "t89"; 2 = "t90" }[$Seed]
    $arenaSeed = @{ 1 = 20261431; 2 = 20261432 }[$Seed]
}
$nameA = "g3-b18s$Seed"
$nameB = if ($RowInfo) { "g3-b30s$Seed" } else { "g3-b20s$Seed" }

$shellEnv = @(Get-ChildItem Env: | Where-Object { $_.Name -like "MOSAIC_*" -and $_.Name -ne "MOSAIC_ENTITY_NATIVE" } | ForEach-Object { $_.Name })
if ($shellEnv.Count -gt 0) { Fail "MOSAIC_*-Variablen in der Shell: $($shellEnv -join ', ') (entfernen)" 2 }
$missing = @()
foreach ($n in @($nameA, $nameB)) {
    foreach ($f in @("models/alphazero_$($n)_leafeu.onnx", "models/$n.spec.json")) { if (-not (Test-Path $f)) { $missing += $f } }
}
if ($missing.Count -gt 0) {
    if ($DryRun) { Write-Host "WARNUNG: fehlt: $($missing -join ', ')" } else { Fail "fehlt: $($missing -join ', ')" 2 }
}
$out = "evaluations/artifacts/$($prefix)_$($tag)_p2_$($nameB)_vs_$($nameA)_s$($arenaSeed)_fixed200.json"
if (Test-Path $out) { Fail "liegt schon: $out" 2 }
if (-not $DryRun) {
    $busy = @(Get-CimInstance Win32_Process | Where-Object { $_.Name -match 'python' -and $_.CommandLine -match 'paired_gating|self_play\.py' })
    if ($busy.Count -gt 0) { Fail "andere Arena oder Erzeugung laeuft (PID $(($busy | ForEach-Object { $_.ProcessId }) -join ', '))" 2 }
}
$env:MOSAIC_ENTITY_NATIVE = "1"

function New-PassSpec([string]$name, [int]$st = 0, [int]$double = 0, [int]$r5 = 0) {
    $dir = "evaluations/artifacts/$($prefix)_specs"
    $dst = "$dir/p2_$name.spec.json"
    if ($DryRun) { return $dst }   # DryRun schreibt keine Dateien
    New-Item -ItemType Directory -Force $dir | Out-Null
    & python -X utf8 -c "import json,sys; d=json.load(open(sys.argv[1],encoding='utf-8')); d['single_pass_other_val']=0; d.update({'tiling_leaf_enumeration':1} if sys.argv[3]=='1' else {}); dbl=sys.argv[4]=='1'; (dbl and ('node_kind_net_sims' not in d or 'r5_net_sims' not in d)) and sys.exit('H1: Spec ohne node_kind_net_sims/r5_net_sims'); dbl and d.update({'node_kind_net_sims':{k:2*v for k,v in d['node_kind_net_sims'].items()},'r5_net_sims':2*d['r5_net_sims']}); d.update({'tiling_leaf_round5':1} if sys.argv[5]=='1' else {}); json.dump(d,open(sys.argv[2],'w',encoding='utf-8'),indent=2)" "models/$name.spec.json" $dst "$st" "$double" "$r5"
    if ($LASTEXITCODE -ne 0) { Fail "Spec-Variante $name ($LASTEXITCODE)" $LASTEXITCODE }
    return $dst
}
$specA = New-PassSpec $nameA
$specB = New-PassSpec $nameB $(if ($ST) { 1 } else { 0 }) $(if ($DoubleSims) { 1 } else { 0 }) $(if ($R5) { 1 } else { 0 })
$simsArgs = if ($DoubleSims) { @("--sims-a", "400", "--sims-b", "800") } else { @("--sims", "400") }
$arenaArgs = @("-X", "utf8", "-u", "tools/paired_gating.py",
    "--model-a", "models/alphazero_$($nameA)_leafeu.onnx", "--model-b", "models/alphazero_$($nameB)_leafeu.onnx",
    "--name-a", $nameA, "--name-b", $nameB, "--spec-a", $specA, "--spec-b", $specB,
    "--max-pairs", "200", "--fixed-length") + $simsArgs + @("--c-puct", "1.5", "--block-size", "5",
    "--h1", "0.65", "--seed", "$arenaSeed", "--threads", "$Threads", "--board-calls", "sequential",
    "--log-games", "--no-promote-winner", "--out", $out)
if ($DryRun) { Write-Host "DRY-RUN Tag ${tag}: python $($arenaArgs -join ' ')"; exit 0 }

$t0 = Get-Date
"laeuft $nameB gegen $nameA Tag $tag Arena-Seed $arenaSeed ST $([int][bool]$ST) seit $(Get-Date -Format s)" | Set-Content $status
Write-Host "=== $(Get-Date -Format s) $nameB gegen $nameA (Tag $tag), Arena-Seed $arenaSeed, ST $([int][bool]$ST), zwei Paesse, roh"
& python @arenaArgs
if ($LASTEXITCODE -ne 0) { Fail "Arena endete mit Code $LASTEXITCODE" $LASTEXITCODE }
$base = "evaluations/artifacts/$($prefix)_$($tag)_p2_$($nameB)_s$($arenaSeed)"
& python -X utf8 tools/probes/arena_round_breakdown.py $out --out "$($base)_rounds.json"
if ($LASTEXITCODE -ne 0) { Fail "Rundenauswertung ($LASTEXITCODE)" $LASTEXITCODE }
& python -X utf8 -u tools/probes/arena_column_probe.py --artifact $out --out "$($base)_columns.json"
if ($LASTEXITCODE -ne 0) { Fail "Spaltensonde ($LASTEXITCODE)" $LASTEXITCODE }
& python -X utf8 -u tools/plate_points_from_arena.py $out --block 5 --out "$($base)_plate_points.json"
if ($LASTEXITCODE -ne 0) { Fail "Plattenpunkte ($LASTEXITCODE)" $LASTEXITCODE }
& python -X utf8 -u tools/probes/chip_usage_from_arena.py $out --block 5 --out "$($base)_chips.json"
if ($LASTEXITCODE -ne 0) { Fail "Chip-Nutzung ($LASTEXITCODE)" $LASTEXITCODE }
"fertig $(Get-Date -Format s) Tag $tag wanduhr_s $([int]((Get-Date) - $t0).TotalSeconds)" | Set-Content $status
Write-Host "=== $(Get-Date -Format s) Arena $nameB gegen $nameA fertig"
