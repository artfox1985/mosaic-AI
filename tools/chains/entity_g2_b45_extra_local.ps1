# Lokale Zusatzlaeufe zu g2-b45 auf der zweiten Maschine (Nutzer 2026-12-08, nicht registriert, nicht committen):
#   g2-b45e1sN   Klasse phase2_b45 (lr 1,5e-05), Zwischenstaende in Epoche 1 bei 1/8 .. 7/8: wo liegt das Minimum?
#                Nebenbei Determinismus-Pruefung: die Epochenstaende muessten denen von g2-b45sN gleichen.
#   g2-b45lr5sN  Klasse phase2_b45 mit --lr 5e-05 (Vergleich zur kleinen Lernrate), ebenfalls mit Zwischenstaenden.
# Je Lauf: Training, danach Val-Auswertung aller Staende (Zwischenstaende plus Epochen) auf dem Tessa-Val-Satz gegen
# g2-b25sN Epoche 2, wie tools/chains/entity_g2_value_arms.ps1. Wartet vorher auf das Ende der Kette g2-b45.
# Start im Terminal-Tab, ohne Pipe, ohne Umleitung:  & .\tools\chains\entity_g2_b45_extra_local.ps1
param([switch]$DryRun)
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
$recipe = "models/entity_g2_b45.recipe.json"
$snaps = "0.125,0.25,0.375,0.5,0.625,0.75,0.875"
$valList = "data/window_entity_g1_k12_val.txt"
$envFile = "tools/chains/entity_g2_tessa_val_eval_env.json"
$runs = @(
    @{ tag = "e1";  extra = @() },
    @{ tag = "lr5"; extra = @("--lr", "5e-05") }
)

function Get-Busy {
    return @(Get-CimInstance Win32_Process -Filter "Name='python.exe'" |
             Where-Object { $_.CommandLine -match 'train\.py|checkpoint_val_eval|paired_gating|value_tower_move_divergence' }).Count
}

if (-not $DryRun) {
    while (-not (Test-Path "evaluations/artifacts/towers_val_eval_g2-b45s2.json") -or (Get-Busy) -gt 0) {
        Write-Host "$(Get-Date -Format s) warte auf Ende der Kette g2-b45 (Artefakt s2 / laufende Prozesse)"
        Start-Sleep 60
    }
}

foreach ($r in $runs) {
    foreach ($seed in 1, 2) {
        $name = "g2-b45$($r.tag)s$seed"
        $out = "evaluations/artifacts/towers_val_eval_$name.json"
        $ref = "models/alphazero_g2-b25s$($seed)_p_ep2.pth"
        if (-not (Test-Path "models/alphazero_$name.pth")) {
            $a = @("--recipe", $recipe, "--class", "phase2_b45", "--name", $name, "--seed", "$seed",
                   "--load", "g2-b35s$($seed)_p1_ep8", "--first-epoch-snapshots", $snaps) + $r.extra
            if (Test-Path "models/alphazero_$($name)_resume.pth") { $a += "--resume" }
            Write-Host "=== $(Get-Date -Format s) Start $name"
            if ($DryRun) { Write-Host "DRYRUN python -X utf8 -u train.py $($a -join ' ')" }
            else {
                python -X utf8 -u train.py @a
                if ($LASTEXITCODE -ne 0) { throw "Training $name fehlgeschlagen ($LASTEXITCODE); Kette haelt an" }
            }
        } else { Write-Host "$($name): End-Checkpoint liegt vor, Training uebersprungen" }
        if (Test-Path $out) { Write-Host "$($name): Artefakt liegt vor, Auswertung uebersprungen"; continue }
        if ($DryRun) { Write-Host "DRYRUN python -X utf8 -u tools/checkpoint_val_eval.py --checkpoints $ref <e1p* und ep* von $name> --reference $ref ... --out $out"; continue }
        $ckpts = @(Get-ChildItem "models/alphazero_$($name)_e1p*.pth" | Sort-Object { [int]($_.BaseName -replace '^.*_e1p', '') } | % { "models/$($_.Name)" })
        $ckpts += @(Get-ChildItem "models/alphazero_$($name)_ep*.pth" | Sort-Object { [int]($_.BaseName -replace '^.*_ep', '') } | % { "models/$($_.Name)" })
        Write-Host "=== $(Get-Date -Format s) Val-Auswertung $name, $($ckpts.Count) Staende"
        python -X utf8 -u tools/checkpoint_val_eval.py --checkpoints $ref @ckpts --reference $ref --val-list $valList --train-manifest $envFile --device cuda --out $out
        if ($LASTEXITCODE -ne 0) { throw "Val-Auswertung $name fehlgeschlagen ($LASTEXITCODE); Kette haelt an" }
    }
}
Write-Host "=== $(Get-Date -Format s) Zusatzlaeufe g2-b45 fertig"
