# Folgearme am Wert-Turm der Tuerme (evaluations/PREREG_entity_shared_base_towers.md par.5c, par.5d, par.5e; Grundform
# par.7 "Ja, auf 128.": Wert-Fusion 128 kalt wie g2-b38, Klasse phase2_w128; AUSNAHME g2-b44 und g2-b65: Urform, Wert-
# Fusion 512 warm wie g2-b35 _p2row, Klasse phase2_row, par.5c "GRUNDFORM UMGESTELLT"). Ein Arm je Aufruf (-Arm), beide Seeds
# nacheinander: erst die Trainings, dann die Val-Auswertung aller Epochen auf dem Tessa-Val-Satz wie bei g2-b38/g2-b47
# (tools/checkpoint_val_eval.py gegen g2-b25sN Epoche 2). Kein Export, keine Arena.
#   b42a / b42b  lr 1,5e-05 / 5e-06, Zwischenstaende in Epoche 1 (1/4, 1/2, 3/4)  Basis g2-b35sN_p1_ep8   models/entity_g2_b42.recipe.json
#   b43a / b43b  fruehere Basis g2-b35sN_p1_ep6 / _ep4, sonst phase2_w128                                  models/entity_g2_b43.recipe.json
#   b44a / b44b  Urform, lr 1,5e-05; Wert-Gradient ungedaempft, Basis-LR 0,1 / 0,01 mal Wert-LR   Basis g2-b35sN_p1_ep8   models/entity_g2_b44.recipe.json
#   b45          eigener Wert-Block (Kopie des letzten Entity-Blocks)              Basis g2-b35sN_p1_ep8   models/entity_g2_b45.recipe.json
#   b46a / b46b  Abschnitt A (3 Epochen gemeinsam ab g1-b58), E aus der Val-Auswertung, Abschnitt B mit festem S3
#                (Wert-Verlust an / aus), 8 - E Epochen                                                    models/entity_g2_b46.recipe.json
#   b49a / b49b  Form-Ziel mit Lehrer g2-b25sN_p_ep2 (selber Zustand / Folgerunde), -Mu Pflicht           models/entity_g2_b49.recipe.json
#   b51a / b51b  parametrischer Wertkopf (Logistik / zweiteilige Logistik)          Basis g2-b35sN_p1_ep8   models/entity_g2_b51.recipe.json
#   b52          weiches Form-Ziel wie g2-b47d (0,25-fache Runden-Streuung)         Basis g2-b35sN_p1_ep8   models/entity_g2_b52.recipe.json
#   b65          Urform, Basis eingefroren, lr 1,5e-05 (Bezug fuer g2-b44)          Basis g2-b35sN_p1_ep8   models/entity_g2_b65.recipe.json
# -LrStage a|b (Pflicht fuer b51a, b51b, b52; par.5e "AENDERUNG vor dem ersten Lauf"): Lernrate der Phase 2 aus g2-b42
#   Stufe a bzw. b, gelesen aus models/entity_g2_b42.recipe.json (Klasse phase2_b42a/b, Feld lr) und als --lr an train.py
#   gegeben (landet im Manifest unter cli_args.lr und recipe.overrides). Cosine-Plan unveraendert aus dem Rezept
#   (lr_t_max 12). Der Versionsname traegt die Stufe NICHT. Fuer alle anderen Arme ist -LrStage verboten.
#   b44a, b44b und b65 tragen ihre Lernrate (1,5e-05) FEST im Rezept statt ueber -LrStage: sie ist entschieden (par.5c
#   "LERNRATE ENTSCHIEDEN"), kein Sweep, und ein vergessener Schalter kann so keinen Lauf mit 5e-05 erzeugen.
# -DryRun: druckt die Befehle (Training, Val-Auswertung) statt sie auszufuehren; Dateipruefungen laufen mit.
# Versionen: g2-b42as1 usw.; b49 mit mu im Namen (g2-b49as1_mu050 fuer mu 0,5); b46 Abschnitt A g2-b46sN_a (von b46a und
# b46b GETEILT: liegt sein End-Checkpoint schon, wird er weiterverwendet statt neu trainiert), Abschnitt B g2-b46asN /
# g2-b46bsN. Bei b44 und b46 zusaetzlich eine Auswertung gegen g2-b25sN Epoche 7 (Policy, par.5c Entscheidungsmetrik).
# Ein Ergebnis, das schon liegt (End-Checkpoint bzw. Artefakt), bricht ab statt zu ueberschreiben; ein abgebrochenes
# Training mit Zwischenstand wird mit --resume fortgesetzt. Nach einem Abbruch mit -Seeds und -Step gezielt neu starten.
# Laeuft EXKLUSIV (GPU und CPU). Start im Terminal-Tab, ohne Pipe und ohne Umleitung, z.B.:
#   & .\tools\chains\entity_g2_value_arms.ps1 -Arm b42a
#   & .\tools\chains\entity_g2_value_arms.ps1 -Arm b49a -Mu 0.5
#   & .\tools\chains\entity_g2_value_arms.ps1 -Arm b46a -Seeds 2 -Step eval
#   & .\tools\chains\entity_g2_value_arms.ps1 -Arm b51a -LrStage a
#   & .\tools\chains\entity_g2_value_arms.ps1 -Arm b65
param(
    [Parameter(Mandatory = $true)]
    [ValidateSet("b42a", "b42b", "b43a", "b43b", "b44a", "b44b", "b45", "b46a", "b46b", "b49a", "b49b", "b51a", "b51b", "b52", "b65")]
    [string]$Arm,
    [int[]]$Seeds = @(1, 2),
    [ValidateSet("all", "train", "eval")][string]$Step = "all",
    [double]$Mu = -1.0,
    [ValidateSet("", "a", "b")][string]$LrStage = "",
    [switch]$DryRun
)
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
$valList = "data/window_entity_g1_k12_val.txt"
$envFile = "tools/chains/entity_g2_tessa_val_eval_env.json"
$t0 = Get-Date
foreach ($s in $Seeds) { if ($s -notin @(1, 2)) { throw "-Seeds: nur 1 und 2 (Lehrer und Basen gibt es je Seed)" } }

$num = $Arm.Substring(1, 2)                  # "42" .. "65"
$stage = $Arm.Substring(3)                   # "a", "b" oder "" (b45, b52, b65)
$recipe = "models/entity_g2_b$num.recipe.json"
$classOf = @{ "b42a" = "phase2_b42a"; "b42b" = "phase2_b42b"; "b43a" = "phase2_b43"; "b43b" = "phase2_b43";
              "b44a" = "phase2_b44a"; "b44b" = "phase2_b44b"; "b45" = "phase2_b45";
              "b46a" = "phase_b_a"; "b46b" = "phase_b_b"; "b49a" = "phase2_b49a"; "b49b" = "phase2_b49b";
              "b51a" = "phase2_b51a"; "b51b" = "phase2_b51b"; "b52" = "phase2_b52"; "b65" = "phase2_b65" }
$baseEpochOf = @{ "b43a" = 6; "b43b" = 4 }
$snapArms = @("b42a", "b42b")                # Zwischenstaende in Epoche 1 mit auswerten
$policyRefArms = @("b44a", "b44b", "b46a", "b46b")
$muTag = ""
if ($num -eq "49") {
    if ($Mu -lt 0.0 -or $Mu -gt 1.0) { throw "-Arm $($Arm): -Mu in [0, 1] ist Pflicht (Prereg par.5d: mu wird als Sweep festgelegt)" }
    $muTag = "_mu{0:D3}" -f [int][math]::Round($Mu * 100)
} elseif ($Mu -ge 0.0) { throw "-Mu gilt nur fuer b49a/b49b" }
$lrStageArms = @("b51a", "b51b", "b52")      # par.5e: Lernrate der Phase 2 aus g2-b42, nie die alte 5e-05
$lrExtra = @()
if ($Arm -in $lrStageArms) {
    if (-not $LrStage) { throw "-Arm $($Arm): -LrStage a|b ist Pflicht (par.5e: Lernrate aus g2-b42, nicht 5e-05)" }
    $b42 = Get-Content "models/entity_g2_b42.recipe.json" -Raw | ConvertFrom-Json
    $lrValue = $b42.classes."phase2_b42$LrStage".lr
    if ($null -eq $lrValue -or [double]$lrValue -le 0.0) { throw "Lernrate der Stufe $LrStage nicht in models/entity_g2_b42.recipe.json" }
    $lrExtra = @("--lr", ([double]$lrValue).ToString("R", [System.Globalization.CultureInfo]::InvariantCulture))
} elseif ($LrStage) { throw "-LrStage gilt nur fuer $($lrStageArms -join ', ')" }

function Get-Version([int]$seed) { return "g2-b$num$($stage)s$seed$muTag" }

function Assert-Files([string[]]$files) {
    foreach ($f in $files) { if (-not (Test-Path $f)) { throw "fehlt: $f" } }
}

function Invoke-Train([string]$name, [string]$class, [int]$seed, [string[]]$extra) {
    # Fertig heisst: der End-Checkpoint liegt (das Manifest schreibt train.py schon beim Start).
    if (Test-Path "models/alphazero_$name.pth") {
        throw "$($name): End-Checkpoint liegt vor; Abbruch statt Ueberschreiben (anderen Namen waehlen oder Altlauf klaeren)"
    }
    $args2 = @("--recipe", $recipe, "--class", $class, "--name", $name, "--seed", "$seed") + $extra
    if (Test-Path "models/alphazero_$($name)_resume.pth") { $args2 += "--resume" }
    Write-Host "=== $(Get-Date -Format s) Start $name (Klasse $class, Seed $seed) $($extra -join ' ')"
    if ($DryRun) { Write-Host "DRYRUN python -X utf8 -u train.py $($args2 -join ' ')"; return }
    python -X utf8 -u train.py @args2
    if ($LASTEXITCODE -ne 0) { throw "Training $name fehlgeschlagen ($LASTEXITCODE); Kette haelt an" }
}

function Get-Checkpoints([string]$name, [bool]$withSnapshots) {
    $list = @()
    if ($withSnapshots) {
        $list += @(Get-ChildItem "models/alphazero_$($name)_e1p*.pth" -ErrorAction SilentlyContinue |
                   Sort-Object { [int]($_.BaseName -replace '^.*_e1p', '') } | ForEach-Object { "models/$($_.Name)" })
    }
    $list += @(Get-ChildItem "models/alphazero_$($name)_ep*.pth" | Sort-Object { [int]($_.BaseName -replace '^.*_ep', '') } |
               ForEach-Object { "models/$($_.Name)" })
    return $list
}

function Invoke-ValEval([string]$name, [string]$reference, [string]$out, [bool]$withSnapshots) {
    if (Test-Path $out) { throw "Artefakt liegt vor: $out; Abbruch statt Ueberschreiben" }
    if ($DryRun) {
        Write-Host "DRYRUN python -X utf8 -u tools/checkpoint_val_eval.py --checkpoints $reference <Epochen von $name> --reference $reference --val-list $valList --train-manifest $envFile --device cuda --out $out"
        return
    }
    $ckpts = @(Get-Checkpoints $name $withSnapshots)
    if ($ckpts.Count -eq 0) { throw "$($name): keine Epochen-Checkpoints" }
    Write-Host "=== $(Get-Date -Format s) Val-Auswertung $name, $($ckpts.Count) Staende, Bezug $reference"
    python -X utf8 -u tools/checkpoint_val_eval.py --checkpoints $reference @ckpts --reference $reference --val-list $valList --train-manifest $envFile --device cuda --out $out
    if ($LASTEXITCODE -ne 0) { throw "Val-Auswertung $name fehlgeschlagen ($LASTEXITCODE); Kette haelt an (nicht reparieren, melden)" }
}

function Invoke-ArmEval([string]$name, [int]$seed, [bool]$withSnapshots) {
    $ref = "models/alphazero_g2-b25s$($seed)_p_ep2.pth"
    Assert-Files @($valList, $envFile, $ref)
    Invoke-ValEval $name $ref "evaluations/artifacts/towers_val_eval_$($name).json" $withSnapshots
    if ($Arm -in $policyRefArms) {
        $pref = "models/alphazero_g2-b25s$($seed)_p_ep7.pth"
        Assert-Files @($pref)
        Invoke-ValEval $name $pref "evaluations/artifacts/towers_val_eval_$($name)_policyref.json" $withSnapshots
    }
}

$common = @("data/policy_carrier_manifest_entity_g2_pdose2000.json", "data/window_entity_g2.txt")

if ($num -eq "46") {
    # Abschnitt A (geteilt von b46a und b46b), dann E je Seed, dann Abschnitt B.
    if ($Step -in @("all", "train")) {
        foreach ($seed in $Seeds) {
            $a = "g2-b46s$($seed)_a"
            if ((Test-Path "models/alphazero_$a.pth") -and -not (Test-Path "models/alphazero_$($a)_resume.pth")) {
                Write-Host "=== Abschnitt A $a liegt vor, wird weiterverwendet (geteilt von b46a und b46b)"
            } else {
                Assert-Files (@($recipe, "models/alphazero_g1-b58.pth") + $common)
                Invoke-Train $a "phase_a" $seed @()
            }
        }
    }
    foreach ($seed in $Seeds) {
        $a = "g2-b46s$($seed)_a"
        $aOut = "evaluations/artifacts/towers_val_eval_$($a).json"
        if ($Step -in @("all", "train")) {
            if (Test-Path $aOut) { Write-Host "=== Val-Auswertung von $a liegt vor, wird weiterverwendet" }
            else {
                $ref = "models/alphazero_g2-b25s$($seed)_p_ep2.pth"
                Assert-Files @($valList, $envFile, $ref)
                Invoke-ValEval $a $ref $aOut $true
            }
        }
    }
    foreach ($seed in $Seeds) {
        $a = "g2-b46s$($seed)_a"
        $aOut = "evaluations/artifacts/towers_val_eval_$($a).json"
        $name = Get-Version $seed
        if ($Step -in @("all", "train")) {
            Assert-Files @($aOut)
            $e = python -X utf8 tools/towers_freeze_epoch.py --artifact $aOut --name $a
            if ($LASTEXITCODE -ne 0) { throw "Einfrier-Epoche fuer $a nicht bestimmbar ($LASTEXITCODE)" }
            $e = [int]($e | Select-Object -Last 1)
            Write-Host "=== Einfrier-Epoche E = $e fuer Seed $seed"
            if ($e -le 1) {
                throw "E = $e fuer Seed $($seed): Fensterrand (par.5c). Zwischenstaende von $a liegen in der Auswertung; Kette haelt an, Entscheid beim Koordinator"
            }
            Assert-Files (@($recipe, "models/alphazero_$($a)_ep$e.pth") + $common)
            Invoke-Train $name $classOf[$Arm] $seed @("--load", "$($a)_ep$e", "--epochs", "$(8 - $e)")
        }
    }
    if ($Step -in @("all", "eval")) {
        foreach ($seed in $Seeds) { Invoke-ArmEval (Get-Version $seed) $seed $false }
    }
} else {
    if ($Step -in @("all", "train")) {
        foreach ($seed in $Seeds) {
            $be = 8
            if ($baseEpochOf.ContainsKey($Arm)) { $be = $baseEpochOf[$Arm] }
            $base = "g2-b35s$($seed)_p1_ep$be"
            $extra = @("--load", $base) + $lrExtra
            $files = @($recipe, "models/alphazero_$base.pth") + $common
            if ($num -eq "49") {
                $teacher = "g2-b25s$($seed)_p_ep2"
                $files += "models/alphazero_$teacher.pth"
                $extra += @("--margin-form-teacher", $teacher, "--margin-form-teacher-mu", "$Mu")
            }
            Assert-Files $files
            Invoke-Train (Get-Version $seed) $classOf[$Arm] $seed $extra
        }
    }
    if ($Step -in @("all", "eval")) {
        foreach ($seed in $Seeds) { Invoke-ArmEval (Get-Version $seed) $seed ($Arm -in $snapArms) }
    }
}
Write-Host ("=== {0} g2-{1} Seeds {2} Schritt {3} fertig, {4:N0} s" -f (Get-Date -Format s), $Arm, ($Seeds -join ","), $Step, ((Get-Date) - $t0).TotalSeconds)
