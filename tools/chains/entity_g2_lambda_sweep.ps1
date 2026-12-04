# lambda-Sweep ohne Traeger-Maske: g2-b27 (1,0), g2-b18 (0,7), g2-b17 (0,5), g2-b08 (0,15), je 2 Seeds
# (PREREG_entity_g2_lambda_sweep.md par.1, Absatz "Umstellung des Sweeps und Punkt 1,0"; Rezept
# models/entity_g2_lambda_sweep.recipe.json = Rezept von g2-b25, geaendert nur lambda). Bezugspunkt 0,3 ist g2-b25.
# Reihenfolge: erst Seed 1 aller Punkte (dann steht die Kurve ueber lambda frueh), danach Seed 2; innerhalb eines
# Seeds 1,0 zuerst (der neue Punkt). Ein fertiger Lauf (Trainings-Manifest liegt vor) wird uebersprungen; ein
# abgebrochener wird mit --resume fortgesetzt, wenn sein Zwischenstand liegt.
# Nur Training. Auswertung (epoch_history, Tessa-Val-Brier gegen g2-b25) und A1 folgen nach Ruecksprache.
# Start im Terminal-Tab, ohne Pipe und ohne Umleitung:  & .\tools\chains\entity_g2_lambda_sweep.ps1
param([int[]]$Seeds = @(1, 2), [string[]]$Arms = @("g2-b27", "g2-b18", "g2-b17", "g2-b08"))
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
$classOf = @{ "g2-b08" = "lam015"; "g2-b17" = "lam05"; "g2-b18" = "lam07"; "g2-b27" = "lam10" }
$recipe = "models/entity_g2_lambda_sweep.recipe.json"
foreach ($f in @($recipe, "data/.cache_ff513b06368d.h5", "data/.cache_caf6bcd32630.h5", "models/alphazero_g1-b58.pth",
                 "data/policy_carrier_manifest_entity_g2_pdose2000.json", "data/window_entity_g2.txt")) {
    if (-not (Test-Path $f)) { throw "fehlt: $f" }
}
foreach ($arm in $Arms) { if (-not $classOf.ContainsKey($arm)) { throw "unbekannter Arm: $arm" } }

$chainStart = Get-Date
foreach ($seed in $Seeds) {
    foreach ($arm in $Arms) {
        $name = "$($arm)s$($seed)_p"
        if (Get-ChildItem "models/manifest_train_$($name)_*.json" -ErrorAction SilentlyContinue) {
            Write-Host "=== $(Get-Date -Format s) $($name): Trainings-Manifest liegt vor, uebersprungen"
            continue
        }
        $extra = @()
        if (Test-Path "models/alphazero_$($name)_resume.pth") { $extra = @("--resume") }
        Write-Host "=== $(Get-Date -Format s) Start $name (Klasse $($classOf[$arm]), Seed $seed) $extra"
        $t0 = Get-Date
        python -X utf8 -u train.py --recipe $recipe --class $classOf[$arm] --name $name --seed $seed @extra
        if ($LASTEXITCODE -ne 0) { throw "Training $name fehlgeschlagen ($LASTEXITCODE); Kette haelt an" }
        Write-Host ("=== {0} Ende {1}, {2:N0} s" -f (Get-Date -Format s), $name, ((Get-Date) - $t0).TotalSeconds)
    }
}
Write-Host ("=== {0} lambda-Sweep fertig, {1:N0} s gesamt" -f (Get-Date -Format s), ((Get-Date) - $chainStart).TotalSeconds)
