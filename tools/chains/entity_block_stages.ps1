# Gemeinsame Block- und Export-Stufen der g4-Trainingsketten (zurueckgeholt aus tools/chains/g3_block_stages.ps1, Commit
# 9427b460^, unveraendert bis auf Namen und Paritaets-Korpus). Per Punkt-Quelltext einbinden; die aufrufende Kette stellt
# Set-Step, Fail, Assert-Ok und Format-Cmd bereit. Stufen: A1 (Lehrer), Stufe 1 (round_margin), Stufe 2
# (round_dist_convolved, Lehrer A1, mu 0), Export (leaf eu), native Paritaet.

function Get-EntityBlockPlan {
    param(
        [Parameter(Mandatory = $true)][string]$Name,         # Ausgabekennung, z.B. g3-b01s1
        [Parameter(Mandatory = $true)][string]$Ckpt,         # Rumpf-Checkpoint (Pfad)
        [Parameter(Mandatory = $true)][string]$RecipePath,
        [Parameter(Mandatory = $true)][string]$RecipeClass,  # Klasse, die zum Manifest des Rumpfs passt (Abgleich in der Sonde)
        [Parameter(Mandatory = $true)][string]$TrainList,
        [Parameter(Mandatory = $true)][string]$ValList,
        [Parameter(Mandatory = $true)][string]$Device,
        [Parameter(Mandatory = $true)][int]$Bound,
        # Epochen JEDER Blockstufe, unabhaengig von den Epochen des Rumpfs (auch g4-b20 lief so). `lr_t_max` kommt
        # dagegen aus dem Rezept: bei Rezept 8 / T_max 8 endet die Stufe auf halber Lernrate.
        [int]$BlockEpochs = 4,
        [Parameter(Mandatory = $true)][string]$ParityGlob  # Korpus mit hidden_bonus_chip_kinds und pending_stage
    )
    $a1Name = "$($Name)_a1"
    $stage1Name = "$($Name)_r"
    $p = [ordered]@{
        Name = $Name; Ckpt = $Ckpt
        A1Name = $a1Name; A1 = "models/alphazero_$a1Name.pth"; A1Out = "evaluations/artifacts/round_block_posttrain_$a1Name.json"
        Stage1Name = $stage1Name; Stage1 = "models/round_margin_blocks_$stage1Name.pth"
        Stage1Out = "evaluations/artifacts/round_block_posttrain_$stage1Name.json"
        Target = "models/alphazero_$Name.pth"; FinalOut = "evaluations/artifacts/round_block_posttrain_$Name.json"
        Onnx = "models/alphazero_$($Name)_leafeu.onnx"; Parity = "evaluations/artifacts/entity_native_margin_parity_$Name.json"
    }
    $common = @("--recipe", $RecipePath, "--recipe-class", $RecipeClass, "--train-list", $TrainList, "--val-list", $ValList, "--device", $Device, "--epochs", "$BlockEpochs")
    $probe = @("-X", "utf8", "-u", "tools/probes/round_block_probe.py", "--checkpoint", $Ckpt) + $common
    $p.A1Args = $probe + @("--out", $p.A1Out, "--save-checkpoint", $p.A1, "--save-version", $a1Name)
    $p.S1Args = $probe + @("--out", $p.Stage1Out, "--save-checkpoint", $p.Stage1, "--save-version", $stage1Name,
                           "--block-target", "round_margin", "--block-round-margin-bound", "$Bound")
    $p.S2Args = $probe + @("--out", $p.FinalOut, "--save-checkpoint", $p.Target, "--save-version", $Name,
                           "--block-target", "round_dist_convolved", "--block-round-dist-source", $p.Stage1,
                           "--block-form-teacher", $p.A1, "--block-form-teacher-output", "round_blocks")
    # Export, Paritaet
    $p.ExportArgs = @("-X", "utf8", "export_onnx.py", "--version", $Name, "--margin-leaf-mode", "eu")
    $p.ParityArgs = @("-X", "utf8", "-u", "tools/probes/entity_native_margin_parity.py", "--checkpoints", $p.Target, "--out", $p.Parity)
    $p.ParityArgs += @("--corpus-glob", $ParityGlob)
    return [pscustomobject]$p
}

# Zieldateien der Blockkette (duerfen vor dem Lauf nicht liegen)
function Get-EntityBlockTargets([object]$P) { return @($P.A1, $P.A1Out, $P.Stage1, $P.Stage1Out, $P.Target, $P.FinalOut, $P.Onnx, $P.Parity) }

function Write-EntityBlockDryRun([object]$P) {
    foreach ($a in @($P.A1Args, $P.S1Args, $P.S2Args, $P.ExportArgs, $P.ParityArgs)) { Write-Host "[DryRun] $(Format-Cmd $a)" }
}

function Invoke-EntityBlockStages([object]$P) {
    Set-Step "a1"
    & python @($P.A1Args)
    Assert-Ok "A1 $($P.A1Name)"
    if (-not (Test-Path $P.A1)) { Fail "A1 ohne Checkpoint: $($P.A1) fehlt" }
    Set-Step "stufe1"
    & python @($P.S1Args)
    Assert-Ok "Stufe 1 $($P.Stage1Name)"
    if (-not (Test-Path $P.Stage1)) { Fail "Stufe 1 ohne Checkpoint: $($P.Stage1) fehlt" }
    Set-Step "stufe2"
    & python @($P.S2Args)
    Assert-Ok "Stufe 2 $($P.Name)"
    if (-not (Test-Path $P.Target)) { Fail "Stufe 2 ohne Checkpoint: $($P.Target) fehlt" }
    Set-Step "export"
    & python @($P.ExportArgs)
    Assert-Ok "Export $($P.Name)"
    Set-Step "paritaet"
    & python @($P.ParityArgs)
    Assert-Ok "Paritaet $($P.Name)"
    $par = Get-Content $P.Parity -Raw -Encoding utf8 | ConvertFrom-Json
    if (-not $par.bestanden) { Fail "$($P.Parity): Paritaet nicht bestanden; keine Arena, melden" }
}
