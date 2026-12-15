# g3-b10 (Stufe 2 des Asts par.15, evaluations/PREREG_entity_g3_window.md par.15.2, par.15.3, par.15.5 Nr. 5/6, par.15.6):
# je Seed vom Brier-besten Stand K von g3-b09 weiter bis zum Ende des Lernraten-Plans (Plan-Epoche 4), Policy normal,
# parametrischer Wert-Hauptkopf gegen K als Lehrer (mu 0,0, Quelle same, Ausgang main, Geltungsbereich full).
# Rezept: models/entity_g3_train.recipe.json, Klasse b10 (bzw. b10smoke mit -Smoke). Je Seed kommen aus der KETTE:
#   --load K, --margin-form-teacher K, --lr-schedule-start-epoch, --seed, --name g3-b10sN_p
# K und der Start der Lernrate werden aus dem Artefakt der Regel gelesen (evaluations/artifacts/g3_b09_stage2_rule.json,
# seeds.seedN.K): "eXpYY" (Zwischenstand, X 1-basiert) -> Datei g3-b09sN_p_eXpYY und --lr-schedule-start-epoch (X-1)+0,YY;
# "epN" (Epochenstand) -> Datei g3-b09sN_p_epN und --lr-schedule-start-epoch N. Es bricht ab, wenn das Verdikt je Seed
# nicht "Verfall" lautet (par.15.3: dann entfaellt Stufe 2).
# Dateinamen des Laufs: _epN = Ende der Plan-Epoche N+1 (der Lauf beginnt in Plan-Epoche floor(K)+1), also _ep1 bis _ep3.
# Keine Zwischenstaende (mit Bruchteil gesperrt, par.15.5 Nr. 6); g3-b11 waehlt die Epoche mit der kleinsten policy_val_loss
# aus epoch_history im Manifest. Export und Paritaet laufen NICHT hier (train.py exportiert _p selbst; Paritaet am Ende von
# g3-b11, par.15.2).
# Seeds nacheinander. Abbruch bei: MOSAIC_*-Variablen in der Shell, belegter GPU (train.py, round_block_probe, export_onnx,
# checkpoint_val_eval), vorhandenen Zieldateien, fehlenden Eingaengen. Ohne Pipe, ohne Umleitung. Laufzeit: je Lauf im
# Manifest (`laufzeit`), die Kette zusaetzlich in evaluations/artifacts/g3_b10_chain_laufzeit.json (nicht im Smoke).
# Ende-Signal: logs/g3_b10.status (Smoke: logs/g3_b10_smoke.status): "laeuft seed N seit <Zeit>", "fertig <Zeit> wanduhr_s ..."
# oder "FEHLER seed N <Code> <Zeit>".
# Start im Terminal-Tab aus dem Projektordner, NUR auf Wort des Nutzers:
#   pwsh -NoProfile -File tools/chains/entity_g3_b10.ps1
# -SourceCell b16: dieselbe Stufe fuer den Kopf-Ast auf 52.000 mit Chip-Gedaechtnis (PREREG_entity_g4_experiment_plan.md par.9):
# Quelle g3-b16sN (Regel-Artefakt evaluations/artifacts/g3_b16_stage2_rule.json), Rezeptklasse b17, Name g3-b17sN_p, Status
# logs/g3_b17.status, Laufzeit evaluations/artifacts/g3_b17_chain_laufzeit.json (kein -Smoke); Fenster, Cache und Chip-Faktor
# kommen aus der Klasse (eine Quelle). Ohne -SourceCell (Default b09) unveraendert g3-b09 -> g3-b10.
# -DryRun: Vorbedingungen melden (als Warnung) und nur die Befehle drucken. -Smoke: winzige Teilmenge (12 Trainings- plus
# 4 Val-Dateien), Klasse b10smoke, Namen g3-b10sN_smoke_p, 2 Epochen; Zwischenstaende dort loeschen die Aufrufer selbst.
param(
    [ValidateSet(1, 2)][int[]]$Seed = @(1, 2),
    [ValidateSet("b09", "b16")][string]$SourceCell = "b09",
    [switch]$Smoke,
    [switch]$DryRun
)
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
$t0 = Get-Date
$inv = [System.Globalization.CultureInfo]::InvariantCulture
# Stufe 2 je Quellzelle: b09 -> g3-b10 (Klasse b10), b16 -> g3-b17 (Klasse b17)
$stageCell = if ($SourceCell -eq "b16") { "b17" } else { "b10" }
if ($Smoke -and $SourceCell -ne "b09") { Write-Host "ABBRUCH: -Smoke gibt es nur fuer -SourceCell b09"; exit 2 }
$srcArm = "g3-$SourceCell"
$outArm = "g3-$stageCell"
$status = if ($Smoke) { "logs/g3_b10_smoke.status" } else { "logs/g3_$stageCell.status" }
New-Item -ItemType Directory -Force logs | Out-Null
$script:step = "start"
function Set-Step([string]$s) { $script:step = $s; "laeuft $s seit $(Get-Date -Format s)" | Set-Content $status; Write-Host "=== $(Get-Date -Format s) $s" }
function Fail([string]$why, [int]$code = 1) {
    "FEHLER $($script:step) $code $(Get-Date -Format s)" | Set-Content $status
    Write-Host "FEHLER im Schritt $($script:step): $why"
    exit $code
}

$recipePath = "models/entity_g3_train.recipe.json"
$ruleArtifact = "evaluations/artifacts/g3_$($SourceCell)_stage2_rule.json"
$cls = if ($Smoke) { "b10smoke" } else { $stageCell }
$problems = @()
if (-not (Test-Path $recipePath)) { Fail "fehlt: $recipePath" }
$recipe = Get-Content $recipePath -Raw -Encoding utf8 | ConvertFrom-Json
if ($null -eq $recipe.classes.$cls) { Fail "Klasse $cls fehlt im Rezept $recipePath" }
# Fenster-Listen aus der Klasse (b10: 26k, b17: 52k); der Smoke liest die 26k-Listen
$fileList = if ($Smoke) { "data/window_entity_g3_26k.txt" } else { [string]$recipe.classes.$cls.file_list }
if ($fileList -notmatch 'window_entity_g3_(26k|52k)\.txt$') { Fail "file_list der Klasse $cls ist keine g3-Fensterliste: $fileList" }
$trainList = "data/window_entity_g3_$($Matches[1])_train.txt"
foreach ($f in @($recipePath, $ruleArtifact, $fileList, $trainList, "data/window_entity_g3_val.txt")) {
    if (-not (Test-Path $f)) { $problems += "fehlt: $f" }
}
if ($problems.Count -gt 0) { foreach ($p in $problems) { Write-Host "ABBRUCH: $p" }; Fail ($problems -join "; ") 2 }
$rule = Get-Content $ruleArtifact -Raw -Encoding utf8 | ConvertFrom-Json
if (-not $Smoke -and -not (Test-Path ([string]$recipe.classes.$cls.cache_file))) { $problems += "fehlt: $($recipe.classes.$cls.cache_file)" }

# je Seed: K, Datei, Start der Lernrate aus dem Artefakt der Regel
$plan = @()
foreach ($s in $Seed) {
    $r = $rule.seeds."seed$s"
    if ($null -eq $r) { Fail "$($ruleArtifact): seeds.seed$s fehlt" }
    if (-not ([string]$r.verdict_seed).StartsWith("Verfall")) { Fail "Seed ${s}: Verdikt '$($r.verdict_seed)' ist kein Verfall; Stufe 2 entfaellt (par.15.3)" }
    $k = [string]$r.K
    if ($k -match '^e(\d+)p(\d{2})$') { $startEpoch = ([int]$Matches[1] - 1) + [double]$Matches[2] / 100.0 }
    elseif ($k -match '^ep(\d+)$') { $startEpoch = [double][int]$Matches[1] }
    else { Fail "Seed ${s}: K '$k' hat keine bekannte Namensform (eXpYY oder epN)" }
    $kName = "$($srcArm)s$($s)_p_$k"
    $name = if ($Smoke) { "g3-b10s$($s)_smoke_p" } else { "$($outArm)s$($s)_p" }
    if (-not (Test-Path "models/alphazero_$kName.pth")) { $problems += "fehlt: models/alphazero_$kName.pth" }
    if (@(Get-ChildItem "models/alphazero_$($name)*.pth" -ErrorAction SilentlyContinue).Count -gt 0) {
        $problems += "liegt schon: models/alphazero_$($name)*.pth (nicht ueberschreiben, melden)"
    }
    $plan += [pscustomobject]@{ Seed = $s; K = $k; KName = $kName; Name = $name; Start = $startEpoch.ToString("0.##", $inv) }
}
# MOSAIC_*-Variablen in der Shell veraendern Cache-Schluessel (das Rezept setzt seine eigenen)
$shellEnv = @(Get-ChildItem Env: | Where-Object { $_.Name -like "MOSAIC_*" } | ForEach-Object { $_.Name })
if ($shellEnv.Count -gt 0) { $problems += "MOSAIC_*-Variablen in der Shell: $($shellEnv -join ', ') (entfernen)" }
# Belegt-Pruefung: nur Python-Prozesse zaehlen; nur GPU-Laeufe sperren (die CPU-Arena-Kette darf daneben laufen)
$busy = @(Get-CimInstance Win32_Process | Where-Object { $_.Name -match 'python' -and $_.CommandLine -match 'train\.py|round_block_probe|export_onnx|checkpoint_val_eval' })
if ($busy.Count -gt 0) { $problems += "GPU belegt (PID $(($busy | ForEach-Object { $_.ProcessId }) -join ', '))" }
if ($problems.Count -gt 0) {
    foreach ($p in $problems) { Write-Host ($(if ($DryRun) { "WARNUNG: " } else { "ABBRUCH: " }) + $p) }
    if (-not $DryRun) { Fail ($problems -join "; ") 2 }
}
# Nebenlast fuer die Laufzeit-Markierung (GEBREMST), nur Namen der Python-Prozesse mit bekannten Mess-Skripten
$sideLoad = @(Get-CimInstance Win32_Process | Where-Object { $_.Name -match 'python' -and $_.CommandLine -match 'paired_gating|arena|self_play|probe' } |
    ForEach-Object { ($_.CommandLine -replace '\s+', ' ').Substring(0, [math]::Min(120, ($_.CommandLine -replace '\s+', ' ').Length)) })

# Smoke: Dateiliste aus den echten Listen (12 Trainings-, 4 Val-Dateien)
$smokeList = "data/window_entity_g3_b10_smoke.txt"
function Get-ListEntries([string]$p, [int]$n) { return @(Get-Content $p -Encoding utf8 | Where-Object { $_ -and -not $_.StartsWith("#") } | Select-Object -First $n) }

$runs = @()
foreach ($p in $plan) {
    $a = @("-X", "utf8", "-u", "train.py", "--recipe", $recipePath, "--class", $cls, "--load", $p.KName,
           "--name", $p.Name, "--seed", "$($p.Seed)", "--margin-form-teacher", $p.KName,
           "--lr-schedule-start-epoch", $p.Start)
    $runs += ,@{ Plan = $p; Args = $a }
}
Write-Host "=== $(Get-Date -Format s) $outArm (Quelle $srcArm, Klasse $cls, Seeds $($Seed -join ','), Smoke $($Smoke.IsPresent)); Nebenlast: $($sideLoad.Count) Prozess(e)"
foreach ($p in $plan) { Write-Host "    Seed $($p.Seed): K $($p.K) -> Datei $($p.KName), --lr-schedule-start-epoch $($p.Start), Name $($p.Name)" }
if ($DryRun) {
    if ($Smoke) { Write-Host "[DryRun] schreibt $smokeList (12 Zeilen aus $trainList, 4 aus data/window_entity_g3_val.txt)" }
    foreach ($r in $runs) { Write-Host "[DryRun] python $($r.Args -join ' ')" }
    exit 0
}

if ($Smoke) {
    $lines = @("# Smoke-Liste fuer entity_g3_b10.ps1 -Smoke (12 Trainings- plus 4 Val-Dateien aus den g3-Listen); kein Messwert.")
    $lines += Get-ListEntries $trainList 12
    $lines += Get-ListEntries "data/window_entity_g3_val.txt" 4
    $lines | Set-Content $smokeList -Encoding utf8
}
Remove-Item Env:MOSAIC_ENTITY_NATIVE -ErrorAction SilentlyContinue
$secs = [ordered]@{}
foreach ($r in $runs) {
    $p = $r.Plan
    Set-Step "seed $($p.Seed)"
    $ts = Get-Date
    & python @($r.Args)
    if ($LASTEXITCODE -ne 0) { Fail "Training $($p.Name) fehlgeschlagen ($LASTEXITCODE); Kette haelt an (nicht reparieren, melden)" $LASTEXITCODE }
    if (-not (Test-Path "models/alphazero_$($p.Name).pth")) { Fail "Training $($p.Name) ohne models/alphazero_$($p.Name).pth" }
    $secs["seed$($p.Seed)"] = [math]::Round(((Get-Date) - $ts).TotalSeconds, 1)
}
$wall = [math]::Round(((Get-Date) - $t0).TotalSeconds, 1)
if (-not $Smoke) {
    $art = [ordered]@{
        tool = "tools/chains/entity_g3_b10.ps1"; prereg = "evaluations/PREREG_entity_g3_window.md par.15.2"
        quelle = $srcArm; klasse = $cls
        wanduhr_s = $wall; wanduhr_s_je_seed = $secs
        nebenlast_prozesse_beim_start = $sideLoad; gebremst = ($sideLoad.Count -gt 0)
        hinweis = "threads und Epochenlaufzeiten je Lauf: laufzeit-Block im Manifest models/manifest_train_$($outArm)sN_p_*.json"
        k = [ordered]@{ }
    }
    foreach ($p in $plan) { $art.k["seed$($p.Seed)"] = [ordered]@{ K = $p.K; datei = $p.KName; lr_schedule_start_epoch = $p.Start } }
    $art | ConvertTo-Json -Depth 5 | Set-Content "evaluations/artifacts/g3_$($stageCell)_chain_laufzeit.json" -Encoding utf8
}
"fertig $(Get-Date -Format s) wanduhr_s $wall" | Set-Content $status
Write-Host "=== $(Get-Date -Format s) $outArm fertig, Wanduhr $wall s (je Lauf: laufzeit-Block im Manifest)"
