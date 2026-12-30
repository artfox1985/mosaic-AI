# Abnahme-Arena einer g4-Zelle gegen ihren Bezug (evaluations/PREREG_entity_g4_experiment_plan.md par.12, Tabelle und
# "Leseregel der Arenen"): Seite A = g4-<Cell>sN, Seite B = Bezug, beide mit derselben Spec (Form S ohne ST), @400,
# 200 Paare je Seed, Block 5. Leseregel: Margin A minus B, gepoolt 80 Bloecke, |z| >= 2. Darf neben einem GPU-Training laufen.
# Zellen, Tags und Arena-Seeds stehen in $cells (gegreppt frei 2026-12-23; t116/t117 mit 20261474/75 gehoeren Ast W).
# Start im Terminal-Tab, ohne Pipe und ohne Umleitung:
#   pwsh -NoProfile -File tools/chains/entity_g4_cell_arena.ps1 -Cell b01 -Seed 1 [-WaitFor <status>] [-Threads 14] [-Resume] [-DryRun]
# Zellen b10 bis b13 und b21: lambda-Sweep gegen g4-b19 (PREREG_entity_g4_lambda_sweep.md par.7, par.9), Seeds gegreppt frei 2026-12-27.
# Zelle s4 (par.12k Nr. 3, Huellen-Abbau): beide Seiten Netz g4-b19sN, Seite A mit envelope_search_c 0,5 statt 1,0.
# Zelle s5 (par.12m, Folgetest): Netz g4-b19sN, Seite A ohne Huelle (0), Seite B mit halber (0,5).
# Zelle s6 (par.12s): wie s5, Netz g4-b20sN.
# Zelle early4 (PREREG_entity_early_round_depth.md): Netz g4-b20sN gegen sich selbst, Seite A mit vierfacher Suche in Runde 1 und 2;
# braucht -EngineDir mit einem Wheel, das `round_sims_factor` kennt.
# Zelle b22 (par.12v): Bootstrap-Ziel im Hauptkopf gegen g4-b19, beide Seiten ohne Huelle (Form des Champions).
# Zelle b05 (par.12t): 4 gegen 2 Schichten, beide kalt gestartet, beide Seiten ohne Huelle (Form des Champions).
# Zelle b05ch (par.12w): g4-b05 (4 Schichten) gegen den Champion g4-b20, beide Seiten ohne Huelle; Anweisung in der Git-Historie.
# Zelle b04ch (par.12y): g4-b04 (2 Schichten, kalt, 8 Epochen) gegen den Champion g4-b20 (2 Schichten, warm, 4 Epochen), beide ohne Huelle.
# Zelle b24 (PREREG_factory_permutation_augmentation.md par.5a): vertauschte kleine Fabriken im Training gegen g4-b20, ohne Huelle.
# Zelle b25 (PREREG_shared_factory_weights.md par.6): Fabriken und Kuppelplatten als Tokens, gegen g4-b20sN; braucht -EngineDir
# mit einem Wheel, das `mosaic.shared_items` kennt, bis das installierte es tut.
# Zelle chip (PREREG_bonus_chip_chance_node.md par.4b): Netz g4-b20sN gegen sich selbst, Seite A mit Zufallsknoten (`chip_chance` 1); braucht
# -EngineDir mit einem Wheel, das `chip_chance` kennt.
# Zelle chipdepth (ebd. par.5): wie chip, aber Seite A sucht mehrfach, bis sie gleich tief kommt; ihre Spec schreibt vorher
# tools/probes/chip_chance_depth_probe.py --spec-out.
# Zelle chipprob (PREREG_bonus_chip_luck_correction.md par.4, par.6): wie chip, aber Seite A mit Wahrscheinlichkeiten statt geratener Plaettchenfarbe (`chip_probabilities` 1).
# Zelle stackgrow (PREREG_stack_outcome_growth.md par.4): Seite A laesst die Ziehungen am Kuppelstapel mit den Besuchen wachsen (`stack_outcome_growth` 1).
# Zelle st (PREREG_tiling_leaf_g4.md par.3): g4-b20sN gegen sich selbst, Seite A mit ST in allen Runden, Seite B ohne (Form des Champions).
# Zelle chipavg (PREREG_bonus_chip_luck_correction.md par.6c): wie chipprob, aber beide Seiten ohne ST; braucht -EngineDir mit dem Wheel aus par.6c.
# Zelle r5exact (PREREG_round5_leaf_exactness.md par.6): Netz g4-b20sN gegen sich selbst, Seite A mit ausgerechnetem Endstand am
# Draftingende der Runde 5 (`round5_exact_leaf` 1); braucht -EngineDir mit einem Wheel, das das Feld kennt.
# Mit -WaitFor wartet der Lauf danach auch, bis keine andere Arena oder Erzeugung laeuft; ohne -WaitFor bricht er dann ab.
# -Resume: am Zwischenstand <out>.partial.json weiterspielen (paired_gating --resume); fehlt er, bricht die Kette ab.
param(
    [Parameter(Mandatory = $true)][ValidateSet("b01", "b02", "b04ch", "b05", "b05ch", "b08", "b10", "b11", "b12", "b13", "b15", "b18", "b19", "b20", "b21", "b22", "b24", "b25", "s4", "s5", "s6", "early4", "chip", "chipdepth", "chipprob", "stackgrow", "st", "chipavg", "r5exact")][string]$Cell,
    [Parameter(Mandatory = $true)][ValidateSet(1, 2)][int]$Seed,
    [int]$Threads = 14,
    [string]$WaitFor = "",
    [string]$EngineDir = "",
    [switch]$Resume,
    [switch]$DryRun
)
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
New-Item -ItemType Directory -Force logs | Out-Null
$prefix = "g4_$Cell"
$status = "logs/$($prefix)_arena_s$Seed.status"
function Fail([string]$why, [int]$code = 1) {
    if (-not $DryRun) { "FEHLER $code $(Get-Date -Format s) $why" | Set-Content $status }
    Write-Host "FEHLER: $why"
    exit $code
}
$cells = @{
    b01 = @{ Ref = "g3-b31s{0}"; RefModel = "models/alphazero_g3-b31s{0}_moments_leafeu.onnx"; Tags = @{ 1 = "t120"; 2 = "t121" }; Seeds = @{ 1 = 20261476; 2 = 20261477 } }
    b02 = @{ Ref = "g4-b01s{0}"; RefModel = "models/alphazero_g4-b01s{0}_leafeu.onnx"; Tags = @{ 1 = "t122"; 2 = "t123" }; Seeds = @{ 1 = 20261478; 2 = 20261479 } }
    b05 = @{ Ref = "g4-b04s{0}-env00"; RefModel = "models/alphazero_g4-b04s{0}_leafeu.onnx"; Tags = @{ 1 = "t142"; 2 = "t143" }; Seeds = @{ 1 = 20261494; 2 = 20261495 }
           NameA = "g4-b05s{0}-env00"; ModelA = "models/alphazero_g4-b05s{0}_leafeu.onnx"; SpecA = "evaluations/artifacts/g4_s4_specs/S_envelope00.spec.json"
           SpecB = "evaluations/artifacts/g4_s4_specs/S_envelope00.spec.json" }
    b04ch = @{ Ref = "g4-b20s{0}-env00"; RefModel = "models/alphazero_g4-b20s{0}_leafeu.onnx"; Tags = @{ 1 = "t178"; 2 = "t179" }; Seeds = @{ 1 = 20261522; 2 = 20261523 }
           NameA = "g4-b04s{0}-env00"; ModelA = "models/alphazero_g4-b04s{0}_leafeu.onnx"; SpecA = "evaluations/artifacts/g4_s4_specs/S_envelope00.spec.json"
           SpecB = "evaluations/artifacts/g4_s4_specs/S_envelope00.spec.json" }
    b05ch = @{ Ref = "g4-b20s{0}-env00"; RefModel = "models/alphazero_g4-b20s{0}_leafeu.onnx"; Tags = @{ 1 = "t176"; 2 = "t177" }; Seeds = @{ 1 = 20261520; 2 = 20261521 }
           NameA = "g4-b05s{0}-env00"; ModelA = "models/alphazero_g4-b05s{0}_leafeu.onnx"; SpecA = "evaluations/artifacts/g4_s4_specs/S_envelope00.spec.json"
           SpecB = "evaluations/artifacts/g4_s4_specs/S_envelope00.spec.json" }
    b08 = @{ Ref = "g4-b01s{0}"; RefModel = "models/alphazero_g4-b01s{0}_leafeu.onnx"; Tags = @{ 1 = "t128"; 2 = "t129" }; Seeds = @{ 1 = 20261484; 2 = 20261485 } }
    b10 = @{ Ref = "g4-b19s{0}"; RefModel = "models/alphazero_g4-b19s{0}_leafeu.onnx"; Tags = @{ 1 = "t155"; 2 = "t156" }; Seeds = @{ 1 = 20261502; 2 = 20261503 } }
    b11 = @{ Ref = "g4-b19s{0}"; RefModel = "models/alphazero_g4-b19s{0}_leafeu.onnx"; Tags = @{ 1 = "t157"; 2 = "t158" }; Seeds = @{ 1 = 20261504; 2 = 20261505 } }
    b12 = @{ Ref = "g4-b19s{0}"; RefModel = "models/alphazero_g4-b19s{0}_leafeu.onnx"; Tags = @{ 1 = "t159"; 2 = "t160" }; Seeds = @{ 1 = 20261506; 2 = 20261507 } }
    b13 = @{ Ref = "g4-b19s{0}"; RefModel = "models/alphazero_g4-b19s{0}_leafeu.onnx"; Tags = @{ 1 = "t161"; 2 = "t162" }; Seeds = @{ 1 = 20261508; 2 = 20261509 } }
    b15 = @{ Ref = "g4-b16s{0}"; RefModel = "models/alphazero_g4-b16s{0}_leafeu.onnx"; Tags = @{ 1 = "t124"; 2 = "t125" }; Seeds = @{ 1 = 20261480; 2 = 20261481 } }
    b18 = @{ Ref = "g4-b08s{0}"; RefModel = "models/alphazero_g4-b08s{0}_leafeu.onnx"; Tags = @{ 1 = "t136"; 2 = "t137" }; Seeds = @{ 1 = 20261486; 2 = 20261487 } }
    b19 = @{ Ref = "g4-b01s{0}"; RefModel = "models/alphazero_g4-b01s{0}_leafeu.onnx"; Tags = @{ 1 = "t126"; 2 = "t127" }; Seeds = @{ 1 = 20261482; 2 = 20261483 } }
    b20 = @{ Ref = "g4-b19s{0}"; RefModel = "models/alphazero_g4-b19s{0}_leafeu.onnx"; Tags = @{ 1 = "t138"; 2 = "t139" }; Seeds = @{ 1 = 20261488; 2 = 20261489 } }
    b21 = @{ Ref = "g4-b19s{0}"; RefModel = "models/alphazero_g4-b19s{0}_leafeu.onnx"; Tags = @{ 1 = "t172"; 2 = "t173" }; Seeds = @{ 1 = 20261516; 2 = 20261517 } }
    b22 = @{ Ref = "g4-b19s{0}-env00"; RefModel = "models/alphazero_g4-b19s{0}_leafeu.onnx"; Tags = @{ 1 = "t174"; 2 = "t175" }; Seeds = @{ 1 = 20261518; 2 = 20261519 }
           NameA = "g4-b22s{0}-env00"; ModelA = "models/alphazero_g4-b22s{0}_leafeu.onnx"; SpecA = "evaluations/artifacts/g4_s4_specs/S_envelope00.spec.json"
           SpecB = "evaluations/artifacts/g4_s4_specs/S_envelope00.spec.json" }
    b24 = @{ Ref = "g4-b20s{0}-env00"; RefModel = "models/alphazero_g4-b20s{0}_leafeu.onnx"; Tags = @{ 1 = "t184"; 2 = "t185" }; Seeds = @{ 1 = 20261528; 2 = 20261529 }
           NameA = "g4-b24s{0}-env00"; ModelA = "models/alphazero_g4-b24s{0}_leafeu.onnx"; SpecA = "evaluations/artifacts/g4_s4_specs/S_envelope00.spec.json"
           SpecB = "evaluations/artifacts/g4_s4_specs/S_envelope00.spec.json" }
    b25 = @{ Ref = "g4-b20s{0}-env00"; RefModel = "models/alphazero_g4-b20s{0}_leafeu.onnx"; Tags = @{ 1 = "t188"; 2 = "t189" }; Seeds = @{ 1 = 20261532; 2 = 20261533 }
           NameA = "g4-b25s{0}-env00"; ModelA = "models/alphazero_g4-b25s{0}_leafeu.onnx"; SpecA = "evaluations/artifacts/g4_s4_specs/S_envelope00.spec.json"
           SpecB = "evaluations/artifacts/g4_s4_specs/S_envelope00.spec.json" }
    s4 = @{ Ref = "g4-b19s{0}"; RefModel = "models/alphazero_g4-b19s{0}_leafeu.onnx"; Tags = @{ 1 = "t140"; 2 = "t141" }; Seeds = @{ 1 = 20261492; 2 = 20261493 }
           NameA = "g4-b19s{0}-env05"; ModelA = "models/alphazero_g4-b19s{0}_leafeu.onnx"; SpecA = "evaluations/artifacts/g4_s4_specs/S_envelope05.spec.json" }
    s5 = @{ Ref = "g4-b19s{0}-env05"; RefModel = "models/alphazero_g4-b19s{0}_leafeu.onnx"; Tags = @{ 1 = "t144"; 2 = "t145" }; Seeds = @{ 1 = 20261496; 2 = 20261497 }
           NameA = "g4-b19s{0}-env00"; ModelA = "models/alphazero_g4-b19s{0}_leafeu.onnx"; SpecA = "evaluations/artifacts/g4_s4_specs/S_envelope00.spec.json"
           SpecB = "evaluations/artifacts/g4_s4_specs/S_envelope05.spec.json" }
    s6 = @{ Ref = "g4-b20s{0}-env05"; RefModel = "models/alphazero_g4-b20s{0}_leafeu.onnx"; Tags = @{ 1 = "t167"; 2 = "t168" }; Seeds = @{ 1 = 20261511; 2 = 20261512 }
           NameA = "g4-b20s{0}-env00"; ModelA = "models/alphazero_g4-b20s{0}_leafeu.onnx"; SpecA = "evaluations/artifacts/g4_s4_specs/S_envelope00.spec.json"
           SpecB = "evaluations/artifacts/g4_s4_specs/S_envelope05.spec.json" }
    early4 = @{ Ref = "g4-b20s{0}-env00"; RefModel = "models/alphazero_g4-b20s{0}_leafeu.onnx"; Tags = @{ 1 = "t170"; 2 = "t171" }; Seeds = @{ 1 = 20261514; 2 = 20261515 }
           NameA = "g4-b20s{0}-early4"; ModelA = "models/alphazero_g4-b20s{0}_leafeu.onnx"; SpecA = "evaluations/artifacts/g4_s4_specs/S_envelope00_early4.spec.json"
           SpecB = "evaluations/artifacts/g4_s4_specs/S_envelope00.spec.json" }
    chip = @{ Ref = "g4-b20s{0}-env00"; RefModel = "models/alphazero_g4-b20s{0}_leafeu.onnx"; Tags = @{ 1 = "t182"; 2 = "t183" }; Seeds = @{ 1 = 20261526; 2 = 20261527 }
           NameA = "g4-b20s{0}-chip1"; ModelA = "models/alphazero_g4-b20s{0}_leafeu.onnx"; SpecA = "models/g4-b20_chip1.spec.json"
           SpecB = "models/g4-b20_r5exact0.spec.json" }
    chipdepth = @{ Ref = "g4-b20s{0}-env00"; RefModel = "models/alphazero_g4-b20s{0}_leafeu.onnx"; Tags = @{ 1 = "t192"; 2 = "t193" }; Seeds = @{ 1 = 20261536; 2 = 20261537 }
           NameA = "g4-b20s{0}-chipdepth"; ModelA = "models/alphazero_g4-b20s{0}_leafeu.onnx"; SpecA = "evaluations/artifacts/chip_depth_specs/g4-b20_chip1_depth.spec.json"
           SpecB = "models/g4-b20_r5exact0.spec.json" }
    chipprob = @{ Ref = "g4-b20s{0}-env00"; RefModel = "models/alphazero_g4-b20s{0}_leafeu.onnx"; Tags = @{ 1 = "t194"; 2 = "t195" }; Seeds = @{ 1 = 20261538; 2 = 20261539 }
           NameA = "g4-b20s{0}-chipprob1"; ModelA = "models/alphazero_g4-b20s{0}_leafeu.onnx"; SpecA = "models/g4-b20_chipprob1.spec.json"
           SpecB = "models/g4-b20_r5exact0.spec.json" }
    stackgrow = @{ Ref = "g4-b20s{0}-env00"; RefModel = "models/alphazero_g4-b20s{0}_leafeu.onnx"; Tags = @{ 1 = "t196"; 2 = "t197" }; Seeds = @{ 1 = 20261540; 2 = 20261541 }
           NameA = "g4-b20s{0}-stackgrow1"; ModelA = "models/alphazero_g4-b20s{0}_leafeu.onnx"; SpecA = "models/g4-b20_stackgrow1.spec.json"
           SpecB = "evaluations/artifacts/g4_s4_specs/S_envelope00.spec.json" }
    st = @{ Ref = "g4-b20s{0}-env00"; RefModel = "models/alphazero_g4-b20s{0}_leafeu.onnx"; Tags = @{ 1 = "t198"; 2 = "t199" }; Seeds = @{ 1 = 20261542; 2 = 20261543 }
           NameA = "g4-b20s{0}-st1"; ModelA = "models/alphazero_g4-b20s{0}_leafeu.onnx"; SpecA = "models/g4-b20_st1.spec.json"
           SpecB = "evaluations/artifacts/g4_s4_specs/S_envelope00.spec.json" }
    chipavg = @{ Ref = "g4-b20s{0}-env00"; RefModel = "models/alphazero_g4-b20s{0}_leafeu.onnx"; Tags = @{ 1 = "t200"; 2 = "t201" }; Seeds = @{ 1 = 20261544; 2 = 20261545 }
           NameA = "g4-b20s{0}-chipavg1"; ModelA = "models/alphazero_g4-b20s{0}_leafeu.onnx"; SpecA = "models/g4-b20_chipavg1.spec.json"
           SpecB = "evaluations/artifacts/g4_s4_specs/S_envelope00.spec.json" }
    r5exact = @{ Ref = "g4-b20s{0}-env00"; RefModel = "models/alphazero_g4-b20s{0}_leafeu.onnx"; Tags = @{ 1 = "t186"; 2 = "t187" }; Seeds = @{ 1 = 20261530; 2 = 20261531 }
           NameA = "g4-b20s{0}-r5exact1"; ModelA = "models/alphazero_g4-b20s{0}_leafeu.onnx"; SpecA = "models/g4-b20_r5exact1.spec.json"
           SpecB = "models/g4-b20_r5exact0.spec.json" }
}
$c = $cells[$Cell]
$tag = $c.Tags[$Seed]
$arenaSeed = $c.Seeds[$Seed]
$nameA = "g4-$($Cell)s$Seed"
$nameB = $c.Ref -f $Seed
$modelA = "models/alphazero_$($nameA)_leafeu.onnx"
$modelB = $c.RefModel -f $Seed
$specA = "models/$nameA.spec.json"
$specB = "evaluations/artifacts/g3_b31st_specs/p2_g3-b31s$($Seed)_S.spec.json"
if ($c.SpecA) { $nameA = $c.NameA -f $Seed; $modelA = $c.ModelA -f $Seed; $specA = $c.SpecA }
if ($c.SpecB) { $specB = $c.SpecB }

if ($WaitFor -and -not $DryRun) {
    "wartet auf $WaitFor seit $(Get-Date -Format s)" | Set-Content $status
    Write-Host "=== $(Get-Date -Format s) wartet auf $WaitFor"
    while ($true) {
        $s = if (Test-Path $WaitFor) { (Get-Content $WaitFor -Raw).Trim() } else { "" }
        if ($s -like "fertig*") { break }
        if ($s -like "FEHLER*") { Fail "Vorlauf $WaitFor endete mit Fehler: $s" 2 }
        Start-Sleep -Seconds 60
    }
}

$shellEnv = @(Get-ChildItem Env: | Where-Object { $_.Name -like "MOSAIC_*" -and $_.Name -ne "MOSAIC_ENTITY_NATIVE" } | ForEach-Object { $_.Name })
if ($shellEnv.Count -gt 0) { Fail "MOSAIC_*-Variablen in der Shell: $($shellEnv -join ', ') (entfernen)" 2 }
foreach ($f in @($modelA, $modelB, $specA, $specB)) { if (-not (Test-Path $f)) { Fail "fehlt: $f" 2 } }
if (-not $c.SpecA -and (Get-FileHash $specA).Hash -ne (Get-FileHash $specB).Hash) { Fail "Specs der Seiten verschieden: $specA, $specB" 2 }
$out = "evaluations/artifacts/$($prefix)_$($tag)_p2_$($nameA)_vs_$($nameB)_s$($arenaSeed)_fixed200.json"
if (Test-Path $out) { Fail "liegt schon: $out" 2 }
$hasPartial = Test-Path "$out.partial.json"
if ($Resume -and -not $hasPartial) { Fail "-Resume, aber kein Zwischenstand: $out.partial.json" 2 }
if ($hasPartial -and -not $Resume) { Fail "Zwischenstand liegt, ohne -Resume wuerde er ueberschrieben: $out.partial.json" 2 }
if (-not $DryRun) {
    function Get-BusyArena { @(Get-CimInstance Win32_Process | Where-Object { $_.Name -match 'python' -and $_.CommandLine -match 'paired_gating|self_play\.py' }) }
    $busy = @(Get-BusyArena)
    if ($WaitFor -and $busy.Count -gt 0) {
        "wartet auf freie Maschine seit $(Get-Date -Format s)" | Set-Content $status
        # zwei freie Blicke hintereinander: die Auswertungen der Vorgaengerin sollen durch sein
        $free = 0
        while ($free -lt 2) { Start-Sleep -Seconds 30; if (@(Get-BusyArena).Count -eq 0) { $free++ } else { $free = 0 } }
        $busy = @(Get-BusyArena)
    }
    if ($busy.Count -gt 0) { Fail "andere Arena oder Erzeugung laeuft (PID $(($busy | ForEach-Object { $_.ProcessId }) -join ', '))" 2 }
}
$env:MOSAIC_ENTITY_NATIVE = "1"
if ($EngineDir) {
    # Wheel aus einem eigenen Ordner statt des installierten (GUI-Server haelt das installierte offen).
    $env:PYTHONPATH = (Resolve-Path $EngineDir).Path
    $loaded = & python -c "import mosaic_rust; print(mosaic_rust.__file__)"
    if ($LASTEXITCODE -ne 0 -or -not $loaded.StartsWith($env:PYTHONPATH)) { Fail "Engine nicht aus ${EngineDir}: $loaded" 2 }
    Write-Host "Engine: $loaded"
}

$arenaArgs = @("-X", "utf8", "-u", "tools/paired_gating.py",
    "--model-a", $modelA, "--model-b", $modelB,
    "--name-a", $nameA, "--name-b", $nameB, "--spec-a", $specA, "--spec-b", $specB,
    "--max-pairs", "200", "--fixed-length", "--sims", "400", "--c-puct", "1.5", "--block-size", "5",
    "--h1", "0.65", "--seed", "$arenaSeed", "--threads", "$Threads", "--board-calls", "sequential",
    "--log-games", "--no-promote-winner", "--out", $out) + $(if ($Resume) { @("--resume") } else { @() })
if ($DryRun) { Write-Host "DRY-RUN Tag ${tag}: python $($arenaArgs -join ' ')"; exit 0 }

$t0 = Get-Date
"laeuft $nameA gegen $nameB Tag $tag Arena-Seed $arenaSeed seit $(Get-Date -Format s)" | Set-Content $status
Write-Host "=== $(Get-Date -Format s) $nameA gegen $nameB (Tag $tag), Arena-Seed $arenaSeed"
& python @arenaArgs
if ($LASTEXITCODE -ne 0) { Fail "Arena endete mit Code $LASTEXITCODE" $LASTEXITCODE }
$base = "evaluations/artifacts/$($prefix)_$($tag)_p2_$($nameA)_s$($arenaSeed)"
& python -X utf8 tools/probes/arena_round_breakdown.py $out --out "$($base)_rounds.json"
if ($LASTEXITCODE -ne 0) { Fail "Rundenauswertung ($LASTEXITCODE)" $LASTEXITCODE }
& python -X utf8 -u tools/probes/arena_column_probe.py --artifact $out --out "$($base)_columns.json"
if ($LASTEXITCODE -ne 0) { Fail "Spaltensonde ($LASTEXITCODE)" $LASTEXITCODE }
& python -X utf8 -u tools/plate_points_from_arena.py $out --block 5 --out "$($base)_plate_points.json"
if ($LASTEXITCODE -ne 0) { Fail "Plattenpunkte ($LASTEXITCODE)" $LASTEXITCODE }
& python -X utf8 -u tools/probes/chip_usage_from_arena.py $out --block 5 --out "$($base)_chips.json"
if ($LASTEXITCODE -ne 0) { Fail "Chip-Nutzung ($LASTEXITCODE)" $LASTEXITCODE }
"fertig $(Get-Date -Format s) Tag $tag wanduhr_s $([int]((Get-Date) - $t0).TotalSeconds)" | Set-Content $status
Write-Host "=== $(Get-Date -Format s) Arena $nameA gegen $nameB fertig"
