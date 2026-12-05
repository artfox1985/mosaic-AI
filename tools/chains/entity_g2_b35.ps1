# g2-b35: geteilte Basis plus Policy- und Wert-Turm (evaluations/PREREG_entity_shared_base_towers.md par.3/par.4;
# Rezept models/entity_g2_b35.recipe.json, Netz engine/py/entity_towers_net.py). Je Seed vier Schritte, einzeln startbar:
#   -Step train1  Phase 1: S1 + S2 + points ab g1-b58 (Wertgewicht 0), 8 Epochen, je Epoche ein Checkpoint
#                 models/alphazero_g2-b35sN_p1_epE.pth
#   -Step eval1   Offline-Auswertung Phase 1 (par.4 Stufe 1, Policy): alle Phase-1-Epochen gegen g2-b25sN Epoche 7 auf dem
#                 Tessa-Val-Satz (tools/checkpoint_val_eval.py, gepaart mit Datei-Bootstrap, je Runde)
#   -Step train2  Phase 2: nur S3 auf der eingefrorenen Basis, Start = Phase-1-Epoche -BaseEpoch (Pflicht; die Wahl der
#                 Epoche gehoert NICHT in die Kette), Wert-Maske -Mask row|game, 8 Epochen, je Epoche ein Checkpoint
#                 models/alphazero_g2-b35sN_p2<mask>_epE.pth
#   -Step eval2   Offline-Auswertung Phase 2 (par.4 Stufe 1, Brier R3-R5): alle Phase-2-Epochen gegen g2-b25sN Epoche 2
# Epochenwahl, Export (tools/export_towers_onnx.py), Paritaet (tools/probes/towers_parity.py), A1 und Arenen sind NICHT Teil
# dieser Kette. Ein Schritt, dessen Ergebnis schon liegt (End-Checkpoint bzw. Artefakt), bricht ab statt zu
# ueberschreiben; ein abgebrochenes Training mit Zwischenstand wird mit --resume fortgesetzt.
# Laeuft EXKLUSIV (GPU und CPU; CLAUDE.md "Messungen laufen EXKLUSIV").
# Start im Terminal-Tab, ohne Pipe und ohne Umleitung, z.B.:
#   & .\tools\chains\entity_g2_b35.ps1 -Seed 1 -Step train1
#   & .\tools\chains\entity_g2_b35.ps1 -Seed 1 -Step train2 -BaseEpoch 7 -Mask row
# Breiten-Arme (par.5b): -Arm b36|b37|b38 (Default b35 = Bestand) mit -Step train2 bzw. eval2. Phase 2 auf der
# eingefrorenen Basis g2-b35sN_p1_ep<BaseEpoch>, Wert-Turm KALT, Wert-Fusion 512 (b36), 256 (b37), 128 (b38),
# Zeilen-Maske (Rezeptklassen phase2_cold512, phase2_w256, phase2_w128; -Mask game ist dort nicht vorgesehen).
# Version g2-b3XsN, je Epoche models/alphazero_g2-b3XsN_epE.pth; eval2 gegen g2-b25sN Epoche 2 wie der Bestand.
#   & .\tools\chains\entity_g2_b35.ps1 -Seed 1 -Step train2 -BaseEpoch 7 -Arm b37
# Kopfbreite g2-b11 (par.5b): -Arm b11 wie die Breiten-Arme (nur train2/eval2, Basis g2-b35sN_p1_ep<BaseEpoch>), Wert-
# Fusion 512 kalt, versteckte Schicht des Wert-Hauptkopfs 32 (Rezeptklasse phase2_b11), Version g2-b11sN.
#   & .\tools\chains\entity_g2_b35.ps1 -Seed 1 -Step train2 -BaseEpoch 7 -Arm b11
# Hilfskopf-Arme mit EIGENER Phase 1 (par.5b): -Arm b12 (points-Gewicht 0, Klasse phase1_b12) und -Arm b39 (opp_points
# an der Basis, nur Training, Gewichte nach Kendall, Klasse phase1_b39). Alle vier Schritte; Phase 1 = g2-b12sN_p1 bzw.
# g2-b39sN_p1 (eval1 gegen g2-b25sN Epoche 7 wie der Bestand), Phase 2 nur Zeilen-Maske auf der EIGENEN Basis
# g2-b12sN_p1_ep<BaseEpoch> bzw. g2-b39sN_p1_ep<BaseEpoch>: b12 mit phase2_row, b39 mit phase2_row_b39; Version
# g2-b12sN_p2row bzw. g2-b39sN_p2row. Der gepaarte Vergleich gegen g2-b35sN (Leseregel par.5b) laeuft ausserhalb.
#   & .\tools\chains\entity_g2_b35.ps1 -Seed 1 -Step train1 -Arm b39
#   & .\tools\chains\entity_g2_b35.ps1 -Seed 1 -Step train2 -BaseEpoch 7 -Arm b39
# Kendall-Bezug g2-b40 (par.5b, Festlegung des Koordinators): -Arm b40, eigene Phase 1 mit selbstregelndem points-Gewicht
# OHNE opp_points (Klasse phase1_kendall), Phase 2 mit phase2_row; Version g2-b40sN_p1 bzw. g2-b40sN_p2row. Bezug fuer
# g2-b39 (Kendall gegen Kendall), selbst gelesen gegen g2-b35.
# Ziel-Arm g2-b48 (par.5d): -Arm b48a / b48b wie die Breiten-Arme (nur train2/eval2 auf g2-b35sN_p1_ep<BaseEpoch>),
# Wert-Fusion 512 warm, Stichprobenquote je Runde (Klassen phase2_b48a, phase2_b48b); Version g2-b48asN, g2-b48bsN.
# Ziel-Arm g2-b47 (par.5d, weiches Form-Ziel): -Arm b47a / b47b / b47c / b47d wie die Breiten-Arme (nur train2/eval2
# auf g2-b35sN_p1_ep<BaseEpoch>), Wert-Fusion 128 KALT wie g2-b38, Glockenbreite 1,0 / 3,0 Punkte bzw. je Runde 0,1- /
# 0,25-fach der Runden-Streuung (Klassen phase2_b47a .. phase2_b47d); Version g2-b47asN .. g2-b47dsN. eval2 wie der
# Bestand gegen g2-b25sN Epoche 2; der gepaarte Vergleich gegen den Bezug g2-b38sN laeuft ausserhalb.
#   & .\tools\chains\entity_g2_b35.ps1 -Seed 1 -Step train2 -BaseEpoch 8 -Arm b47a
param(
    [Parameter(Mandatory = $true)][ValidateSet(1, 2)][int]$Seed,
    [Parameter(Mandatory = $true)][ValidateSet("train1", "eval1", "train2", "eval2")][string]$Step,
    [ValidateSet("row", "game")][string]$Mask = "row",
    [int]$BaseEpoch = 0,
    [ValidateSet("b35", "b36", "b37", "b38", "b11", "b12", "b39", "b40", "b48a", "b48b", "b47a", "b47b", "b47c", "b47d")][string]$Arm = "b35"
)
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
$recipe = "models/entity_g2_b35.recipe.json"
$valList = "data/window_entity_g1_k12_val.txt"
$envFile = "tools/chains/entity_g2_tessa_val_eval_env.json"
# Arme mit eigener Phase 1 (par.5b): Rezeptklasse Phase 1 und Phase 2; alle anderen Arme setzen auf g2-b35 auf.
$ownPhase1Class = @{ "b12" = "phase1_b12"; "b39" = "phase1_b39"; "b40" = "phase1_kendall" }
$ownPhase2Class = @{ "b12" = "phase2_row"; "b39" = "phase2_row_b39"; "b40" = "phase2_row" }
if ($ownPhase1Class.ContainsKey($Arm)) {
    $p1 = "g2-$($Arm)s$($Seed)_p1"
    $p1Class = $ownPhase1Class[$Arm]
} else {
    $p1 = "g2-b35s$($Seed)_p1"
    $p1Class = "phase1"
}
# Rezeptklasse und Version je Arm; b35 unveraendert (phase2_<Mask>, g2-b35sN_p2<Mask>).
$widthArmClass = @{ "b36" = "phase2_cold512"; "b37" = "phase2_w256"; "b38" = "phase2_w128"; "b11" = "phase2_b11";
                    "b48a" = "phase2_b48a"; "b48b" = "phase2_b48b";
                    "b47a" = "phase2_b47a"; "b47b" = "phase2_b47b"; "b47c" = "phase2_b47c"; "b47d" = "phase2_b47d" }
if ($Arm -eq "b35") {
    $p2 = "g2-b35s$($Seed)_p2$Mask"
    $p2Class = "phase2_$Mask"
} elseif ($ownPhase1Class.ContainsKey($Arm)) {
    if ($Mask -ne "row") { throw "-Arm $($Arm): nur Zeilen-Maske (Rezeptklasse $($ownPhase2Class[$Arm]), par.5b liest _p2row)" }
    $p2 = "g2-$($Arm)s$($Seed)_p2row"
    $p2Class = $ownPhase2Class[$Arm]
} else {
    if ($Step -notin @("train2", "eval2")) { throw "-Arm $($Arm): nur -Step train2 oder eval2 (Phase 1 gehoert zu g2-b35)" }
    if ($Mask -ne "row") { throw "-Arm $($Arm): nur Zeilen-Maske (Rezeptklasse $($widthArmClass[$Arm]), par.5b)" }
    $p2 = "g2-$($Arm)s$($Seed)"
    $p2Class = $widthArmClass[$Arm]
}
$t0 = Get-Date

function Assert-Files([string[]]$files) {
    foreach ($f in $files) { if (-not (Test-Path $f)) { throw "fehlt: $f" } }
}

function Invoke-Train([string]$name, [string]$class, [string[]]$extra) {
    # Fertig heisst: der End-Checkpoint liegt (das Trainings-Manifest schreibt train.py schon beim Start,
    # train.py:write_train_manifest vor dem Datenaufbau, es taugt darum nicht als Fertig-Marke).
    if (Test-Path "models/alphazero_$name.pth") {
        throw "$($name): End-Checkpoint liegt vor; Abbruch statt Ueberschreiben (anderen Namen waehlen oder Altlauf klaeren)"
    }
    $args2 = @("--recipe", $recipe, "--class", $class, "--name", $name, "--seed", "$Seed") + $extra
    if (Test-Path "models/alphazero_$($name)_resume.pth") { $args2 += "--resume" }
    Write-Host "=== $(Get-Date -Format s) Start $name (Klasse $class, Seed $Seed) $($extra -join ' ')"
    python -X utf8 -u train.py @args2
    if ($LASTEXITCODE -ne 0) { throw "Training $name fehlgeschlagen ($LASTEXITCODE); Kette haelt an" }
}

function Invoke-ValEval([string]$name, [string]$reference, [string]$out) {
    if (Test-Path $out) { throw "Artefakt liegt vor: $out; Abbruch statt Ueberschreiben" }
    $ckpts = @(Get-ChildItem "models/alphazero_$($name)_ep*.pth" | Sort-Object { [int]($_.BaseName -replace '^.*_ep', '') } |
               ForEach-Object { "models/$($_.Name)" })
    if ($ckpts.Count -eq 0) { throw "$($name): keine Epochen-Checkpoints" }
    Write-Host "=== $(Get-Date -Format s) Val-Auswertung $name, $($ckpts.Count) Epochen, Bezug $reference"
    python -X utf8 -u tools/checkpoint_val_eval.py --checkpoints $reference @ckpts --reference $reference --val-list $valList --train-manifest $envFile --device cuda --out $out
    if ($LASTEXITCODE -ne 0) { throw "Val-Auswertung $name fehlgeschlagen ($LASTEXITCODE); Kette haelt an (nicht reparieren, melden)" }
}

switch ($Step) {
    "train1" {
        Assert-Files @($recipe, "models/alphazero_g1-b58.pth", "data/policy_carrier_manifest_entity_g2_pdose2000.json",
                       "data/window_entity_g2.txt")
        Invoke-Train $p1 $p1Class @()
    }
    "eval1" {
        $ref = "models/alphazero_g2-b25s$($Seed)_p_ep7.pth"
        Assert-Files @($valList, $envFile, $ref)
        Invoke-ValEval $p1 $ref "evaluations/artifacts/towers_val_eval_$($p1).json"
    }
    "train2" {
        if ($BaseEpoch -lt 1) { throw "-Step train2 braucht -BaseEpoch (gewaehlte Phase-1-Epoche, >= 1)" }
        $base = "$($p1)_ep$BaseEpoch"
        Assert-Files @($recipe, "models/alphazero_$base.pth", "data/policy_carrier_manifest_entity_g2_pdose2000.json",
                       "data/window_entity_g2.txt")
        Invoke-Train $p2 $p2Class @("--load", $base)
    }
    "eval2" {
        $ref = "models/alphazero_g2-b25s$($Seed)_p_ep2.pth"
        Assert-Files @($valList, $envFile, $ref)
        Invoke-ValEval $p2 $ref "evaluations/artifacts/towers_val_eval_$($p2).json"
    }
}
Write-Host ("=== {0} g2-{1} Seed {2} Schritt {3} fertig, {4:N0} s" -f (Get-Date -Format s), $Arm, $Seed, $Step, ((Get-Date) - $t0).TotalSeconds)
