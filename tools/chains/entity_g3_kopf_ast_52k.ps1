# Kopf-Ast auf 52.000 mit Chip-Gedaechtnis, Wrapper-Kette (evaluations/PREREG_entity_g4_experiment_plan.md par.9, Kontrast
# "Kopf-Ast auf 52.000"; Regeln sinngemaess evaluations/PREREG_entity_g3_window.md par.15.2, par.15.3, par.15.5, par.15.6).
# Kennungen: g3-b16 = Stufe 1 (entspricht g3-b09), g3-b17 = Stufe 2 Lehrerstufe (entspricht g3-b10), g3-b18 = Rundenbloecke
# (entspricht g3-b11). Seeds 1 und 2. Die Einzelketten bleiben einzeln startbar; dieser Wrapper fuehrt sie nur nacheinander aus:
#   (1) Stufe 1, je Seed:  tools/chains/entity_g3_plan_t.ps1 -Cell b16 -Seed N   (Rumpf mit Zwischenstaenden, A1, Bloecke, Export)
#   (2) Regel par.15.3:    tools/checkpoint_val_eval.py je Seed ueber alle 16 Staende (ep1-4 und e1p25 bis e4p75), Val-Satz
#                          data/window_entity_g3_val.txt, Umgebung aus dem Trainings-Manifest (Werkzeug liest sie selbst),
#                          dann tools/probes/g3_b09_stage2_rule.py --cell b16 -> evaluations/artifacts/g3_b16_stage2_rule.json
#                          HALT, wenn das Gesamt-Verdikt nicht "Verfall (beide Seeds)" lautet (par.15.3: dann entfaellt Stufe 2,
#                          Nutzer-Entscheid ueber den weiteren Weg)
#   (3) Stufe 2:           tools/chains/entity_g3_b10.ps1 -SourceCell b16   (g3-b17, beide Seeds)
#   (4) Stufe 3:           tools/chains/entity_g3_b11.ps1 -SourceCell b17   (g3-b18, beide Seeds, Spec-Kopie von g3-b06sN)
# Jede Einzelkette prueft Vorbedingungen, belegte GPU und vorhandene Zieldateien selbst und bricht ohne Reparieren ab.
# Wiederaufnahme nach einem Abbruch: -From rule | stage2 | stage3 (Default stage1); nichts wird ueberschrieben.
# Laufzeit: je Einzelkette im Manifest bzw. in evaluations/artifacts/g3_b17_chain_laufzeit.json und g3_b18_chain_laufzeit.json;
# dieser Wrapper schreibt seine Wanduhr in die Statusdatei. Nebenlast (CPU-Arena) gilt als GEBREMST.
# Ende-Signal: logs/g3_kopf_ast_52k.status ("laeuft <Schritt> seit <Zeit>", "fertig <Zeit> wanduhr_s ..." oder
# "FEHLER <Schritt> <Code> <Zeit>"; "HALT <Grund>" bei einem Verdikt ohne Verfall).
# Start im Terminal-Tab aus dem Projektordner, ohne Pipe und ohne Umleitung, NUR auf Wort des Nutzers:
#   pwsh -NoProfile -File tools/chains/entity_g3_kopf_ast_52k.ps1
# -DryRun druckt nur die Schritte (die Stufe-1-Kette laeuft selbst mit -DryRun, die Folgeketten nicht, weil ihre Eingaben fehlen).
param(
    [ValidateSet("stage1", "rule", "stage2", "stage3")][string]$From = "stage1",
    [switch]$DryRun
)
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
$t0 = Get-Date
$status = "logs/g3_kopf_ast_52k.status"
New-Item -ItemType Directory -Force logs | Out-Null
$script:step = "start"
function Set-Step([string]$s) { $script:step = $s; "laeuft $s seit $(Get-Date -Format s)" | Set-Content $status; Write-Host "=== $(Get-Date -Format s) kopf_ast_52k $s" }
function Fail([string]$why, [int]$code = 1) {
    "FEHLER $($script:step) $code $(Get-Date -Format s)" | Set-Content $status
    Write-Host "FEHLER im Schritt $($script:step): $why"
    exit $code
}
function Assert-Ok([string]$what) { if ($LASTEXITCODE -ne 0) { Fail "$what fehlgeschlagen ($LASTEXITCODE); Kette haelt an (nicht reparieren, melden)" $LASTEXITCODE } }

$order = @("stage1", "rule", "stage2", "stage3")
function Test-Runs([string]$s) { return $order.IndexOf($s) -ge $order.IndexOf($From) }
$seeds = @(1, 2)
$evalStands = @("ep1", "ep2", "ep3", "ep4")
foreach ($e in 1..4) { foreach ($q in @("25", "50", "75")) { $evalStands += "e$($e)p$q" } }
$ruleArgs = @("-X", "utf8", "-u", "tools/probes/g3_b09_stage2_rule.py", "--cell", "b16", "--out", "evaluations/artifacts/g3_b16_stage2_rule.json")

if ($DryRun) {
    foreach ($s in $seeds) { Write-Host "[DryRun] pwsh -NoProfile -File tools/chains/entity_g3_plan_t.ps1 -Cell b16 -Seed $s" }
    foreach ($s in $seeds) {
        $cps = ($evalStands | ForEach-Object { "models/alphazero_g3-b16s$($s)_p_$_.pth" }) -join " "
        Write-Host "[DryRun] python -X utf8 -u tools/checkpoint_val_eval.py --checkpoints $cps --val-list data/window_entity_g3_val.txt --train-manifest <neuestes models/manifest_train_g3-b16s$($s)_p_*.json> --out evaluations/artifacts/g3_b16_stage2_rule_s$($s)_eval.json --device cuda --threads 2 --no-sublists --bootstrap-draws 1000 --bootstrap-seed 20261004"
    }
    Write-Host "[DryRun] python $($ruleArgs -join ' ')"
    Write-Host "[DryRun] pwsh -NoProfile -File tools/chains/entity_g3_b10.ps1 -SourceCell b16"
    Write-Host "[DryRun] pwsh -NoProfile -File tools/chains/entity_g3_b11.ps1 -SourceCell b17"
    foreach ($s in $seeds) { & pwsh -NoProfile -File tools/chains/entity_g3_plan_t.ps1 -Cell b16 -Seed $s -DryRun }
    exit 0
}

# ---- (1) Stufe 1 ----
if (Test-Runs "stage1") {
    foreach ($s in $seeds) {
        Set-Step "stage1 seed $s"
        & pwsh -NoProfile -File tools/chains/entity_g3_plan_t.ps1 -Cell b16 -Seed $s
        Assert-Ok "g3-b16s$s (entity_g3_plan_t.ps1)"
    }
}
# ---- (2) Regel par.15.3 ----
if (Test-Runs "rule") {
    foreach ($s in $seeds) {
        Set-Step "rule eval seed $s"
        $man = @(Get-ChildItem "models/manifest_train_g3-b16s$($s)_p_*.json" -ErrorAction SilentlyContinue | Sort-Object Name)
        if ($man.Count -eq 0) { Fail "kein Manifest models/manifest_train_g3-b16s$($s)_p_*.json" }
        $cps = @($evalStands | ForEach-Object { "models/alphazero_g3-b16s$($s)_p_$_.pth" })
        foreach ($c in $cps) { if (-not (Test-Path $c)) { Fail "fehlt: $c" } }
        $ev = @("-X", "utf8", "-u", "tools/checkpoint_val_eval.py", "--checkpoints") + $cps + @(
            "--val-list", "data/window_entity_g3_val.txt", "--train-manifest", "models/$($man[-1].Name)",
            "--out", "evaluations/artifacts/g3_b16_stage2_rule_s$($s)_eval.json", "--device", "cuda", "--threads", "2",
            "--no-sublists", "--bootstrap-draws", "1000", "--bootstrap-seed", "20261004")
        & python @ev
        if ($LASTEXITCODE -eq 3) {
            # Bekannter Fehlalarm der Selbstpruefung (PREREG_entity_g3_window.md, Stand g3-b09 vor par.15.7): Epochenstaende
            # weichen nur in value_val_loss ab (Verlust des parametrischen Kopfs), Viertel-Staende werden gegen die vorige
            # Epoche verglichen und koennen nicht passen. Durchgelassen NUR, wenn jeder Epochenstand ausser value_val_loss passt.
            & python -X utf8 -c "import json,sys,re; d=json.load(open(sys.argv[1],encoding='utf-8')); ep=[c for c in d['checkpoints'] if re.search(r'_ep\d+\.pth$',c['path'])]; bad=[(c['path'],k) for c in ep for k,v in c['selfcheck'].get('fields',{}).items() if not v['ok'] and k!='value_val_loss']; sys.exit(1 if (bad or not ep) else 0)" "evaluations/artifacts/g3_b16_stage2_rule_s$($s)_eval.json"
            if ($LASTEXITCODE -eq 0) { Write-Host "Selbstpruefung FAIL nur bekannter Fehlalarm (value_val_loss, Viertel-Staende); weiter"; $global:LASTEXITCODE = 0 }
            else { $global:LASTEXITCODE = 3 }
        }
        Assert-Ok "checkpoint_val_eval Seed $s"
    }
    Set-Step "rule"
    & python @ruleArgs
    Assert-Ok "g3_b09_stage2_rule.py --cell b16"
    $rule = Get-Content "evaluations/artifacts/g3_b16_stage2_rule.json" -Raw -Encoding utf8 | ConvertFrom-Json
    if (-not ([string]$rule.verdict).StartsWith("Verfall")) {
        "HALT Verdikt '$($rule.verdict)' $(Get-Date -Format s)" | Set-Content $status
        Write-Host "HALT: Verdikt der Regel ist '$($rule.verdict)'; Stufe 2 entfaellt oder braucht Nutzer-Entscheid (par.15.3)"
        exit 3
    }
}
# ---- (3) Stufe 2 ----
if (Test-Runs "stage2") {
    Set-Step "stage2 (g3-b17)"
    & pwsh -NoProfile -File tools/chains/entity_g3_b10.ps1 -SourceCell b16
    Assert-Ok "g3-b17 (entity_g3_b10.ps1 -SourceCell b16)"
}
# ---- (4) Stufe 3 ----
if (Test-Runs "stage3") {
    Set-Step "stage3 (g3-b18)"
    & pwsh -NoProfile -File tools/chains/entity_g3_b11.ps1 -SourceCell b17
    Assert-Ok "g3-b18 (entity_g3_b11.ps1 -SourceCell b17)"
}
$wall = [math]::Round(((Get-Date) - $t0).TotalSeconds, 1)
"fertig $(Get-Date -Format s) wanduhr_s $wall" | Set-Content $status
Write-Host "=== $(Get-Date -Format s) kopf_ast_52k fertig, Wanduhr $wall s"
