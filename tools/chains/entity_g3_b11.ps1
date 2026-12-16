# g3-b11 (Ast par.15, evaluations/PREREG_entity_g3_window.md par.15.2, par.15.3, par.15.5 Nr. 3/4, par.15.6): Rundenbloecke der
# Zielquelle `d` in der Bauform von g2-b87 (zwei Stufen, mu 0,0) auf dem Rumpf von g3-b10, je Seed. Der Rumpf ist die Epoche von
# g3-b10sN_p mit der kleinsten `policy_val_loss` (par.15.6, OHNE Brier-Schranke), gelesen aus `epoch_history` des NEUESTEN
# Manifests models/manifest_train_g3-b10sN_p_*.json; Checkpoint models/alphazero_g3-b10sN_p_epK.pth (`train.py`, save_epoch_models:
# _ep{epoch+1}, K = `epoch` in epoch_history). Gleichstand: die fruehere Epoche. Die Wahl steht im Artefakt
# evaluations/artifacts/g3_b11_epoch_choice.json (Tabelle je Epoche, Wahl, SHA-256 des Checkpoints).
# Lehrer der d-Bloecke wie Plan T (par.15.5 Nr. 4): eigene A1-Bloecke auf dem eigenen Rumpf, Stufe 1, Stufe 2, Export (leaf eu) und
# native Paritaet (Nr. 3) wie je Plan-T-Zelle. KEIN Training des Rumpfs hier. Die Stufen liegen in tools/chains/g3_block_stages.ps1
# (gemeinsam mit tools/chains/entity_g3_plan_t.ps1, nicht kopiert).
# Rezeptklasse der Sonde: die des Rumpfs (b10), weil die Sonde Rezept und Trainings-Manifest des Checkpoints abgleicht
# (round_block_probe.py, recipe_settings); g3-b11 hat keine eigene Klasse. Ausgabe: g3-b11sN (models/alphazero_g3-b11sN.pth,
# _leafeu.onnx, models/g3-b11sN.spec.json als Kopie von models/g2-b87sN.spec.json wie in Plan T).
# Val-Satz der Bloecke: data/window_entity_g3_val.txt (wie Plan T), Trainingsliste aus der Klasse.
# Seeds nacheinander. Abbruch bei: MOSAIC_*-Variablen in der Shell (ausser MOSAIC_ENTITY_NATIVE), belegter GPU (train.py,
# round_block_probe, export_onnx, checkpoint_val_eval), vorhandenen Zieldateien, fehlenden Eingaengen, unvollstaendigem
# Manifest von g3-b10 (Epochenzahl der Klasse). Mit -DryRun bleibt das bei Warnungen, es werden nur die Befehle gedruckt
# (und nichts geschrieben).
# -SourceCell b17: dieselbe Stufe fuer den Kopf-Ast auf 52.000 mit Chip-Gedaechtnis (PREREG_entity_g4_experiment_plan.md par.9):
# Rumpf = Epoche von g3-b17sN_p mit der kleinsten policy_val_loss, Klasse b17 (Fenster 52.000, Chip-Eingang 920, aus der Klasse),
# Ausgabe g3-b18sN, Spec als Kopie von models/g3-b06sN.spec.json (b06 = Chip-Gedaechtnis-Zelle; Inhalt gleich g2-b87sN.spec.json,
# gepruefte Tatsache beim Bau), Status logs/g3_b18.status, Artefakte g3_b18_epoch_choice.json und g3_b18_chain_laufzeit.json.
# -SourceCell b16: g3-b18 direkt auf Stand P von g3-b16 (kleinste policy_val_loss), wenn die Regel par.15.3 KEINEN Verfall
#   nachweist (Stufe 2 g3-b17 entfaellt; Verdikt in evaluations/artifacts/g3_b16_stage2_rule.json).
# -SourceCell b21: g3-b23 auf Stand P von g3-b21 (Hilfskoepfe ohne Gradient, PREREG_entity_aux_heads.md par.7), sonst wie
#   b16 -> g3-b18 (Spec als Kopie von models/g3-b06sN.spec.json, Status logs/g3_b23.status); Lehrerstufe g3-b22 entfaellt.
# -SourceCell b09: Test der Epochenwahl und der Befehle gegen das fertige g3-b09 (Pruefung, kein Lauf des Asts).
# Ende-Signal: logs/g3_b11.status: "laeuft g3-b11sN <Schritt> seit <Zeit>", "fertig <Zeit> wanduhr_s ..." oder "FEHLER <Schritt> <Code> <Zeit>".
# Laufzeit: evaluations/artifacts/g3_b11_chain_laufzeit.json (nicht im DryRun), je Sonde zusaetzlich im Artefakt der Sonde.
# Start im Terminal-Tab aus dem Projektordner, ohne Pipe und ohne Umleitung, NUR auf Wort des Nutzers (erst nach g3-b10):
#   pwsh -NoProfile -File tools/chains/entity_g3_b11.ps1
param(
    [ValidateSet(1, 2)][int[]]$Seed = @(1, 2),
    [ValidateSet("b10", "b09", "b17", "b16", "b21")][string]$SourceCell = "b10",
    [ValidateRange(1, 55)][int]$Bound = 30,
    [ValidateSet("cuda", "cpu")][string]$Device = "cuda",
    [switch]$DryRun
)
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
$t0 = Get-Date
# Ausgabekennung je Quellzelle: b10 (und der Test b09) -> g3-b11, b17 -> g3-b18
$outCell = if ($SourceCell -in @("b17", "b16")) { "b18" } elseif ($SourceCell -eq "b21") { "b23" } else { "b11" }
$outArm = "g3-$outCell"
$status = "logs/g3_$outCell.status"
New-Item -ItemType Directory -Force logs | Out-Null
$script:step = "start"
$script:cur = $outArm
function Set-Step([string]$s) { $script:step = "$($script:cur) $s"; "laeuft $($script:cur) $s seit $(Get-Date -Format s)" | Set-Content $status; Write-Host "=== $(Get-Date -Format s) $($script:cur) $s" }
function Fail([string]$why, [int]$code = 1) {
    "FEHLER $($script:step) $code $(Get-Date -Format s)" | Set-Content $status
    Write-Host "FEHLER im Schritt $($script:step): $why"
    exit $code
}
function Assert-Ok([string]$what) { if ($LASTEXITCODE -ne 0) { Fail "$what fehlgeschlagen ($LASTEXITCODE); Kette haelt an (nicht reparieren, melden)" $LASTEXITCODE } }
function Format-Cmd([string[]]$pyArgs) { return "python " + ($pyArgs -join " ") }
. (Join-Path $PSScriptRoot "g3_block_stages.ps1")

# ---- (0) Vorbedingungen und Epochenwahl ----
$problems = @()
$recipePath = "models/entity_g3_train.recipe.json"
if (-not (Test-Path $recipePath)) { Fail "fehlt: $recipePath" }
$recipe = Get-Content $recipePath -Raw -Encoding utf8 | ConvertFrom-Json
$cls = $recipe.classes.$SourceCell
if ($null -eq $cls) { Fail "Klasse $SourceCell fehlt im Rezept $recipePath" }
$fileList = [string]$cls.file_list
if ($fileList -notmatch 'window_entity_g3_(26k|52k)\.txt$') { Fail "file_list der Klasse $SourceCell ist keine g3-Fensterliste: $fileList" }
$trainList = "data/window_entity_g3_$($Matches[1])_train.txt"
$valList = "data/window_entity_g3_val.txt"
$chip = ($null -ne $cls.env) -and ($cls.env.PSObject.Properties.Name -contains "MOSAIC_CHIP_MEMORY_FEATURES")
# Epochenzahl: Klasse vor common (wie die Aufloesung in recipe_config)
$expectEpochs = [int]$(if ($null -ne $cls.epochs) { $cls.epochs } else { $recipe.common.epochs })
foreach ($f in @($fileList, $trainList, $valList)) { if (-not (Test-Path $f)) { $problems += "fehlt: $f" } }

$srcVersion = "g3-$SourceCell"
$plan = @()
foreach ($s in $Seed) {
    $bodyVersion = "$($srcVersion)s$($s)_p"
    $name = "$($outArm)s$s"
    $manifests = @(Get-ChildItem "models/manifest_train_$($bodyVersion)_*.json" -ErrorAction SilentlyContinue | Sort-Object Name)
    $row = [ordered]@{ Seed = $s; Name = $name; BodyVersion = $bodyVersion; Manifest = $null; Epoch = $null; Ckpt = $null; Table = @() }
    if ($manifests.Count -eq 0) { $problems += "fehlt: models/manifest_train_$($bodyVersion)_*.json" }
    else {
        $man = $manifests[-1]
        $row.Manifest = "models/$($man.Name)"
        $hist = @((Get-Content $man.FullName -Raw -Encoding utf8 | ConvertFrom-Json).epoch_history)
        if ($hist.Count -ne $expectEpochs) {
            $problems += "$($row.Manifest): epoch_history hat $($hist.Count) Epochen, Klasse $SourceCell erwartet $expectEpochs (Lauf unvollstaendig?)"
        }
        elseif ($hist.Count -gt 0) {
            $best = $null
            foreach ($h in $hist) {
                $row.Table += [ordered]@{ epoch = [int]$h.epoch; policy_val_loss = [double]$h.policy_val_loss; value_val_brier = [double]$h.value_val_brier }
                if ($null -eq $best -or [double]$h.policy_val_loss -lt [double]$best.policy_val_loss) { $best = $h }
            }
            $row.Epoch = [int]$best.epoch
            $row.Ckpt = "models/alphazero_$($bodyVersion)_ep$($row.Epoch).pth"
            if (-not (Test-Path $row.Ckpt)) { $problems += "fehlt: $($row.Ckpt)" }
        }
    }
    $spec = "models/$name.spec.json"
    # b17 (Chip-Gedaechtnis): Spec-Quelle ist die Spec der Chip-Zelle g3-b06sN (Inhalt gleich g2-b87sN.spec.json)
    $specSrc = if ($SourceCell -in @("b17", "b16", "b21")) { "models/g3-b06s$s.spec.json" } else { "models/g2-b87s$s.spec.json" }
    if (-not (Test-Path $specSrc)) { $problems += "fehlt: $specSrc" }
    if ($null -ne $row.Ckpt) {
        $row.Bp = Get-G3BlockPlan -Name $name -Ckpt $row.Ckpt -RecipePath $recipePath -RecipeClass $SourceCell -TrainList $trainList `
            -ValList $valList -Device $Device -Bound $Bound -Chip $chip
        foreach ($f in ((Get-G3BlockTargets $row.Bp) + @($spec))) {
            if (Test-Path $f) { $problems += "liegt schon: $f (nicht ueberschreiben, melden)" }
        }
    }
    $row.Spec = $spec; $row.SpecSrc = $specSrc
    $plan += [pscustomobject]$row
}
# MOSAIC_*-Variablen in der Shell veraendern Cache-Schluessel und kollidieren mit dem Manifest-Abgleich der Sonden
$shellEnv = @(Get-ChildItem Env: | Where-Object { $_.Name -like "MOSAIC_*" -and $_.Name -ne "MOSAIC_ENTITY_NATIVE" } | ForEach-Object { $_.Name })
if ($shellEnv.Count -gt 0) { $problems += "MOSAIC_*-Variablen in der Shell: $($shellEnv -join ', ') (entfernen)" }
# Belegt-Pruefung: nur Python-Prozesse zaehlen (ein Wrapper traegt den Skripttext als Nutzlast); nur GPU-Laeufe sperren
$busy = @(Get-CimInstance Win32_Process | Where-Object { $_.Name -match 'python' -and $_.CommandLine -match 'train\.py|round_block_probe|export_onnx|checkpoint_val_eval' })
if ($busy.Count -gt 0) { $problems += "GPU belegt (PID $(($busy | ForEach-Object { $_.ProcessId }) -join ', '))" }
if ($problems.Count -gt 0) {
    foreach ($p in $problems) { Write-Host ($(if ($DryRun) { "WARNUNG: " } else { "ABBRUCH: " }) + $p) }
    if (-not $DryRun) { Fail ($problems -join "; ") 2 }
}
# Nebenlast fuer die Laufzeit-Markierung (GEBREMST), nur Namen der Python-Prozesse mit bekannten Mess-Skripten
$sideLoad = @(Get-CimInstance Win32_Process | Where-Object { $_.Name -match 'python' -and $_.CommandLine -match 'paired_gating|arena|self_play|probe' } |
    ForEach-Object { ($_.CommandLine -replace '\s+', ' ').Substring(0, [math]::Min(120, ($_.CommandLine -replace '\s+', ' ').Length)) })

Write-Host "=== $(Get-Date -Format s) $outArm (Rumpf-Quelle $srcVersion, Klasse $SourceCell, Seeds $($Seed -join ','), Chip-Gedaechtnis $chip, Geraet $Device); Nebenlast: $($sideLoad.Count) Prozess(e)"
foreach ($p in $plan) {
    Write-Host "    Seed $($p.Seed): Manifest $($p.Manifest)"
    foreach ($t in $p.Table) { Write-Host ("      Epoche {0}: policy_val_loss {1:N6}, value_val_brier {2:N6}" -f $t.epoch, $t.policy_val_loss, $t.value_val_brier) }
    Write-Host "      Wahl: Epoche $($p.Epoch) (kleinste policy_val_loss) -> $($p.Ckpt)"
}
if ($DryRun) {
    foreach ($p in $plan) {
        if ($null -eq $p.Bp) { continue }
        Write-Host "[DryRun] $($p.Name):"
        Write-G3BlockDryRun $p.Bp
        Write-Host "[DryRun] Copy-Item $($p.SpecSrc) $($p.Spec)"
    }
    exit 0
}

# Wahl ins Artefakt, VOR dem ersten Schritt (Wahl und Quelle bleiben auch bei Abbruch nachlesbar)
$choice = [ordered]@{
    tool = "tools/chains/entity_g3_b11.ps1"; prereg = "evaluations/PREREG_entity_g3_window.md par.15.2, par.15.6"
    regel = "Epoche mit kleinster policy_val_loss aus epoch_history des neuesten Manifests, ohne Brier-Schranke; Gleichstand: fruehere Epoche"
    quelle = $srcVersion; rezeptklasse_der_sonde = $SourceCell; bound = $Bound; seeds = [ordered]@{ }
}
foreach ($p in $plan) {
    $choice.seeds["seed$($p.Seed)"] = [ordered]@{
        manifest = $p.Manifest; gewaehlte_epoche = $p.Epoch; checkpoint = $p.Ckpt
        checkpoint_sha256 = (Get-FileHash $p.Ckpt -Algorithm SHA256).Hash.ToLower(); epochen = $p.Table
    }
}
$choice | ConvertTo-Json -Depth 6 | Set-Content "evaluations/artifacts/g3_$($outCell)_epoch_choice.json" -Encoding utf8

Remove-Item Env:MOSAIC_ENTITY_NATIVE -ErrorAction SilentlyContinue
$secs = [ordered]@{}
foreach ($p in $plan) {
    $script:cur = $p.Name
    $ts = Get-Date
    Invoke-G3BlockStages $p.Bp
    Copy-Item $p.SpecSrc $p.Spec
    $secs["seed$($p.Seed)"] = [math]::Round(((Get-Date) - $ts).TotalSeconds, 1)
}
$wall = [math]::Round(((Get-Date) - $t0).TotalSeconds, 1)
$art = [ordered]@{
    tool = "tools/chains/entity_g3_b11.ps1"; prereg = "evaluations/PREREG_entity_g3_window.md par.15.2"
    wanduhr_s = $wall; wanduhr_s_je_seed = $secs; geraet = $Device
    nebenlast_prozesse_beim_start = $sideLoad; gebremst = ($sideLoad.Count -gt 0)
    hinweis = "threads und Laufzeit je Sonde: laufzeit-Block in evaluations/artifacts/round_block_posttrain_$($outArm)sN*.json"
}
$art | ConvertTo-Json -Depth 5 | Set-Content "evaluations/artifacts/g3_$($outCell)_chain_laufzeit.json" -Encoding utf8
"fertig $(Get-Date -Format s) wanduhr_s $wall" | Set-Content $status
Write-Host "=== $(Get-Date -Format s) $outArm fertig, Wanduhr $wall s"
