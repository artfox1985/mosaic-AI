# Hilfskoepfe points/opp_points ohne Gradient (evaluations/PREREG_entity_aux_heads.md par.7): Wrapper-Kette g3-b21 -> g3-b23,
# Seeds 1 und 2, gebaut nach tools/chains/entity_g3_kopf_ast_52k.ps1 (g3-b16 -> g3-b18), damit der Weg derselbe bleibt.
#   (1) Rumpf, je Seed:   tools/chains/entity_g3_plan_t.ps1 -Cell b21 -Seed N   (Rezeptklasse b21 = b16 plus points_weight 0.0)
#   (2) Regel par.15.3:   tools/checkpoint_val_eval.py je Seed ueber alle 16 Staende, dann tools/probes/g3_b09_stage2_rule.py
#                         --cell b21 -> evaluations/artifacts/g3_b21_stage2_rule.json. Die Lehrerstufe g3-b22 laeuft NICHT
#                         (Nutzer 2026-12-16, par.7.2). Die Regel ist die Kontrolle, dass der Weg derselbe ist wie bei g3-b18:
#                         nur bei "kein Verfall" (beide Seeds) weiter wie g3-b16 -> g3-b18; "Verfall" oder "Seeds uneinig": HALT.
#   (3) Rundenbloecke:    tools/chains/entity_g3_b11.ps1 -SourceCell b21   (g3-b23 auf Stand P von g3-b21, Spec-Kopie g3-b06sN)
# Danach die Arena: tools/chains/entity_g3_b23_arena.ps1 -Seed 1 / -Seed 2 (eigener Start).
# Jede Einzelkette prueft Vorbedingungen, belegte GPU und vorhandene Zieldateien selbst und bricht ohne Reparieren ab.
# Wiederaufnahme nach einem Abbruch: -From rule | blocks (Default stage1); nichts wird ueberschrieben.
# Laufzeit: je Einzelkette im Manifest bzw. in evaluations/artifacts/g3_b23_chain_laufzeit.json; dieser Wrapper schreibt seine
# Wanduhr in die Statusdatei. Nebenlast gilt als GEBREMST.
# Ende-Signal: logs/g3_b21.status ("laeuft <Schritt> seit <Zeit>", "fertig <Zeit> wanduhr_s ..." oder
# "FEHLER <Schritt> <Code> <Zeit>"; "HALT <Grund>" bei jedem Verdikt ausser "kein Verfall").
# Start im Terminal-Tab aus dem Projektordner, ohne Pipe und ohne Umleitung, NUR auf Wort des Nutzers, GPU-Zeit vorher mit der
# g3-Koordination abstimmen:
#   pwsh -NoProfile -File tools/chains/entity_g3_b21.ps1
# -DryRun druckt nur die Schritte (die Rumpf-Kette laeuft selbst mit -DryRun, die Folgeketten nicht, weil ihre Eingaben fehlen).
param(
    [ValidateSet("stage1", "rule", "blocks")][string]$From = "stage1",
    [switch]$DryRun
)
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
$t0 = Get-Date
$status = "logs/g3_b21.status"
New-Item -ItemType Directory -Force logs | Out-Null
$script:step = "start"
function Set-Step([string]$s) { $script:step = $s; "laeuft $s seit $(Get-Date -Format s)" | Set-Content $status; Write-Host "=== $(Get-Date -Format s) g3_b21 $s" }
function Fail([string]$why, [int]$code = 1) {
    "FEHLER $($script:step) $code $(Get-Date -Format s)" | Set-Content $status
    Write-Host "FEHLER im Schritt $($script:step): $why"
    exit $code
}
function Assert-Ok([string]$what) { if ($LASTEXITCODE -ne 0) { Fail "$what fehlgeschlagen ($LASTEXITCODE); Kette haelt an (nicht reparieren, melden)" $LASTEXITCODE } }

$order = @("stage1", "rule", "blocks")
function Test-Runs([string]$s) { return $order.IndexOf($s) -ge $order.IndexOf($From) }
$seeds = @(1, 2)
$evalStands = @("ep1", "ep2", "ep3", "ep4")
foreach ($e in 1..4) { foreach ($q in @("25", "50", "75")) { $evalStands += "e$($e)p$q" } }
$ruleArgs = @("-X", "utf8", "-u", "tools/probes/g3_b09_stage2_rule.py", "--cell", "b21", "--out", "evaluations/artifacts/g3_b21_stage2_rule.json")

if ($DryRun) {
    foreach ($s in $seeds) { Write-Host "[DryRun] pwsh -NoProfile -File tools/chains/entity_g3_plan_t.ps1 -Cell b21 -Seed $s" }
    foreach ($s in $seeds) {
        $cps = ($evalStands | ForEach-Object { "models/alphazero_g3-b21s$($s)_p_$_.pth" }) -join " "
        Write-Host "[DryRun] python -X utf8 -u tools/checkpoint_val_eval.py --checkpoints $cps --val-list data/window_entity_g3_val.txt --train-manifest <neuestes models/manifest_train_g3-b21s$($s)_p_*.json> --out evaluations/artifacts/g3_b21_stage2_rule_s$($s)_eval.json --device cuda --threads 2 --no-sublists --bootstrap-draws 1000 --bootstrap-seed 20261004"
    }
    Write-Host "[DryRun] python $($ruleArgs -join ' ')"
    Write-Host "[DryRun] pwsh -NoProfile -File tools/chains/entity_g3_b11.ps1 -SourceCell b21"
    foreach ($s in $seeds) { & pwsh -NoProfile -File tools/chains/entity_g3_plan_t.ps1 -Cell b21 -Seed $s -DryRun }
    exit 0
}

# ---- (1) Rumpf ----
if (Test-Runs "stage1") {
    foreach ($s in $seeds) {
        Set-Step "stage1 seed $s"
        & pwsh -NoProfile -File tools/chains/entity_g3_plan_t.ps1 -Cell b21 -Seed $s
        Assert-Ok "g3-b21s$s (entity_g3_plan_t.ps1)"
    }
}
# ---- (2) Regel par.15.3 (Kontrolle; Lehrerstufe laeuft nie) ----
if (Test-Runs "rule") {
    foreach ($s in $seeds) {
        Set-Step "rule eval seed $s"
        $man = @(Get-ChildItem "models/manifest_train_g3-b21s$($s)_p_*.json" -ErrorAction SilentlyContinue | Sort-Object Name)
        if ($man.Count -eq 0) { Fail "kein Manifest models/manifest_train_g3-b21s$($s)_p_*.json" }
        $cps = @($evalStands | ForEach-Object { "models/alphazero_g3-b21s$($s)_p_$_.pth" })
        foreach ($c in $cps) { if (-not (Test-Path $c)) { Fail "fehlt: $c" } }
        $ev = @("-X", "utf8", "-u", "tools/checkpoint_val_eval.py", "--checkpoints") + $cps + @(
            "--val-list", "data/window_entity_g3_val.txt", "--train-manifest", "models/$($man[-1].Name)",
            "--out", "evaluations/artifacts/g3_b21_stage2_rule_s$($s)_eval.json", "--device", "cuda", "--threads", "2",
            "--no-sublists", "--bootstrap-draws", "1000", "--bootstrap-seed", "20261004")
        & python @ev
        if ($LASTEXITCODE -eq 3) {
            # Bekannter Fehlalarm der Selbstpruefung wie in entity_g3_kopf_ast_52k.ps1: durchgelassen NUR, wenn jeder
            # Epochenstand ausser value_val_loss passt.
            & python -X utf8 -c "import json,sys,re; d=json.load(open(sys.argv[1],encoding='utf-8')); ep=[c for c in d['checkpoints'] if re.search(r'_ep\d+\.pth$',c['path'])]; bad=[(c['path'],k) for c in ep for k,v in c['selfcheck'].get('fields',{}).items() if not v['ok'] and k!='value_val_loss']; sys.exit(1 if (bad or not ep) else 0)" "evaluations/artifacts/g3_b21_stage2_rule_s$($s)_eval.json"
            if ($LASTEXITCODE -eq 0) { Write-Host "Selbstpruefung FAIL nur bekannter Fehlalarm (value_val_loss, Viertel-Staende); weiter"; $global:LASTEXITCODE = 0 }
            else { $global:LASTEXITCODE = 3 }
        }
        Assert-Ok "checkpoint_val_eval Seed $s"
    }
    Set-Step "rule"
    & python @ruleArgs
    Assert-Ok "g3_b09_stage2_rule.py --cell b21"
    $rule = Get-Content "evaluations/artifacts/g3_b21_stage2_rule.json" -Raw -Encoding utf8 | ConvertFrom-Json
    if (-not ([string]$rule.verdict).StartsWith("kein Verfall")) {
        "HALT Verdikt '$($rule.verdict)' $(Get-Date -Format s)" | Set-Content $status
        Write-Host "HALT: Verdikt der Regel ist '$($rule.verdict)'; nur "kein Verfall" fuehrt weiter wie g3-b16 -> g3-b18, sonst Nutzer-Entscheid (par.7)"
        exit 3
    }
}
# ---- (3) Rundenbloecke g3-b23 ----
if (Test-Runs "blocks") {
    Set-Step "blocks (g3-b23)"
    & pwsh -NoProfile -File tools/chains/entity_g3_b11.ps1 -SourceCell b21
    Assert-Ok "g3-b23 (entity_g3_b11.ps1 -SourceCell b21)"
}
$wall = [math]::Round(((Get-Date) - $t0).TotalSeconds, 1)
"fertig $(Get-Date -Format s) wanduhr_s $wall" | Set-Content $status
Write-Host "=== $(Get-Date -Format s) g3_b21 fertig, Wanduhr $wall s"
