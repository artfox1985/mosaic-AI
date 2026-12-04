# lambda-Sweep ohne Maske, Arena EINES Punkts gegen g2-b28sN (PREREG_entity_g2_window.md par.5b, Absatz
# "Auswahlregel des Arena-Stands" Punkte 5 und 6, Absatz "ERGEBNIS lambda-Sweep ohne Maske"; Nutzer 2026-12-04:
# "arenen kannst fahren nach eigenem ermessen der sweep punkte gegen g2-b28").
# Nur fuer Punkte, die die Auswahlregel bestanden haben: die Epoche kommt aus evaluations/artifacts/arena_epoch_<v>.json
# (chosen_epoch), ein Arm ohne Arena-Stand oder mit "nichts gewonnen" haelt die Kette an.
# Schritte: A1 auf dem gewaehlten Checkpoint mit dem Rezept des Arms (Klasse des Sweep-Rezepts, also seinem lambda;
# Trainings-Manifest des Arms per Default des Werkzeugs), Export, Paritaet, dann die gespiegelte Arena
# A = g2-b28sN, B = <Arm>sN in der Bauform von g2-b28 gegen g2-b01 (tools/chains/entity_g2_b28_remote.ps1):
# @400, c_puct 1,5, Blockgroesse 5, Basis-Seed 20263101, feste 200 Paare ohne SPRT-Stopp.
# A1-Abnahme (keine Runde R1-R4 schlechter als der Hauptkopf) wird aus dem A1-Artefakt gelesen, nicht von der Kette.
# Laeuft EXKLUSIV. Start im Terminal-Tab, ohne Pipe und ohne Umleitung:
#   & .\tools\chains\entity_g2_lambda_sweep_arena.ps1 -Arm g2-b08 -Seed 2            (Bau und Arena)
#   & .\tools\chains\entity_g2_lambda_sweep_arena.ps1 -Arm g2-b08 -Seed 2 -NoArena   (nur A1, Export, Paritaet)
#   & .\tools\chains\entity_g2_lambda_sweep_arena.ps1 -Arm g2-b08 -Seed 2 -ArenaOnly (Netz liegt schon vor)
param([Parameter(Mandatory = $true)][ValidateSet("g2-b08", "g2-b17", "g2-b18", "g2-b27")][string]$Arm,
      [Parameter(Mandatory = $true)][ValidateSet(1, 2)][int]$Seed, [int]$Threads = 14,
      [switch]$NoArena, [switch]$ArenaOnly)
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
function Assert-Ok($what) { if ($LASTEXITCODE -ne 0) { throw "$what fehlgeschlagen ($LASTEXITCODE)" } }
$recipeClass = @{ "g2-b08" = "lam015"; "g2-b17" = "lam05"; "g2-b18" = "lam07"; "g2-b27" = "lam10" }[$Arm]
$v = "$($Arm)s$Seed"
$ref = "g2-b28s$Seed"
$arenaSeed = 20263101
$chainStart = Get-Date

if (-not $ArenaOnly) {
    $sel = "evaluations/artifacts/arena_epoch_$v.json"
    if (-not (Test-Path $sel)) { throw "fehlt: $sel (erst tools/chains/entity_g2_lambda_sweep_select.ps1)" }
    $selJson = Get-Content $sel -Raw -Encoding utf8 | ConvertFrom-Json
    if ($selJson.verdict -ne "Arena-Stand gewaehlt") { throw "$v hat keinen Arena-Stand ($($selJson.verdict)); Kette haelt an" }
    $epoch = [int]$selJson.chosen_epoch
    $ckpt = "models/alphazero_$($v)_p_ep$epoch.pth"
    if (-not (Test-Path $ckpt)) { throw "fehlt: $ckpt" }
    if (Test-Path "models/alphazero_$v.pth") { throw "models/alphazero_$v.pth liegt schon vor; nicht ueberschreiben (-ArenaOnly oder melden)" }
    if (-not (Test-Path "models/$ref.spec.json")) { throw "fehlt: models/$ref.spec.json" }
    if (-not (Test-Path "models/$v.spec.json")) { Copy-Item "models/$ref.spec.json" "models/$v.spec.json" }

    # A1 bricht ab, wenn der Tessa-Val-Cache in der TRAININGS-Umgebung fehlt (round_block_probe.py, Block "Val").
    # Auf der zweiten Maschine hat ihn die Val-Auswertung von g2-b25 gebaut (.cache_fc527bedb0b2.h5); hier baut ihn
    # derselbe Weg: checkpoint_val_eval.py mit dem Manifest des Arms und --allow-build (seriell, 150 Dateien, nur
    # beim ersten Aufruf). Weicht der Schluessel ab, haelt A1 danach selbst an.
    $man = Get-ChildItem "models/manifest_train_$($v)_p_*.json" | Sort-Object LastWriteTime | Select-Object -Last 1
    if (-not $man) { throw "kein Trainings-Manifest fuer $($v)_p" }
    # Der Schritt dient NUR dem Cache-Bau. Seine Selbstpruefung vergleicht mit epoch_history (Val-Split der eigenen
    # Partien, 40 Dateien) und faellt auf dem Tessa-Val-Satz per Konstruktion durch (Exit 3, gesehen 2026-12-04 beim
    # ersten Lauf mit g2-b08s2); Exit 3 haelt die Kette deshalb nicht an, jeder andere Fehler schon. Liegt der Cache
    # vor, entfaellt der Schritt.
    if (-not (Test-Path "data/.cache_fc527bedb0b2.h5")) {
        Write-Host "=== $(Get-Date -Format s) Val-Auswertung in der Trainings-Umgebung (baut den A1-Val-Cache)"
        python -X utf8 -u tools/checkpoint_val_eval.py --checkpoints $ckpt --val-list data/window_entity_g1_k12_val.txt --train-manifest $man.FullName --allow-build --device cuda --out "evaluations/artifacts/$($v)_ep$($epoch)_trainenv_tessa_eval.json"
        if ($LASTEXITCODE -ne 0 -and $LASTEXITCODE -ne 3) { throw "Cache-Bau ueber checkpoint_val_eval fehlgeschlagen ($LASTEXITCODE)" }
        if (-not (Test-Path "data/.cache_fc527bedb0b2.h5")) { throw "Val-Cache data/.cache_fc527bedb0b2.h5 fehlt nach dem Bau (anderer Schluessel?); Kette haelt an" }
    }
    Write-Host "=== $(Get-Date -Format s) Start A1 $ckpt -> $v (Rezeptklasse $recipeClass, Epoche $epoch)"
    python -X utf8 -u tools/probes/round_block_probe.py --checkpoint $ckpt --recipe models/entity_g2_lambda_sweep.recipe.json --recipe-class $recipeClass --train-list data/window_entity_g2_train.txt --val-list data/window_entity_g1_k12_val.txt --out "evaluations/artifacts/round_block_posttrain_$v.json" --save-checkpoint "models/alphazero_$v.pth" --save-version $v --device cuda
    Assert-Ok "A1 (bei Abbruch NICHT reparieren, Log melden)"
    python -X utf8 export_onnx.py --version $v --margin-leaf-mode eu
    Assert-Ok "Export"
    python -X utf8 -u tools/probes/entity_native_margin_parity.py --checkpoints "models/alphazero_$v.pth" --out "evaluations/artifacts/entity_native_margin_parity_$v.json"
    Assert-Ok "Paritaet"
    Write-Host ("=== {0} Bau {1} fertig, {2:N0} s" -f (Get-Date -Format s), $v, ((Get-Date) - $chainStart).TotalSeconds)
}

if ($NoArena) { Write-Host "Arena uebersprungen (-NoArena)"; exit 0 }

foreach ($f in @("models/alphazero_$($ref)_leafeu.onnx", "models/alphazero_$($v)_leafeu.onnx", "models/$ref.spec.json", "models/$v.spec.json")) {
    if (-not (Test-Path $f)) { throw "fehlt: $f" }
}
$out = "evaluations/artifacts/paired_$($ref)_vs_$($v)_s$($arenaSeed)_fixed200.json"
if (Test-Path $out) { throw "$out liegt schon vor; nicht ueberschreiben (Fortsetzung von Hand mit --resume)" }
$env:MOSAIC_ENTITY_NATIVE = "1"
Write-Host "=== $(Get-Date -Format s) Start Arena $ref gegen $v, Seed $arenaSeed, feste 200 Paare, $Threads Threads"
python -X utf8 -u tools/paired_gating.py --model-a "models/alphazero_$($ref)_leafeu.onnx" --model-b "models/alphazero_$($v)_leafeu.onnx" --name-a $ref --name-b $v --spec-a "models/$ref.spec.json" --spec-b "models/$v.spec.json" --sims 400 --c-puct 1.5 --block-size 5 --max-pairs 200 --fixed-length --h1 0.65 --seed $arenaSeed --threads $Threads --log-games --out $out
Assert-Ok "Arena (Fortsetzung: derselbe Befehl mit --resume)"
python -X utf8 -u tools/probes/arena_column_probe.py --artifact $out --out "evaluations/artifacts/arena_columns_$($v)_vs_b28_s$arenaSeed.json"
Assert-Ok "Spalten-Kennzahlen"
python -X utf8 -u tools/plate_points_from_arena.py $out --block 5 --out "evaluations/artifacts/plate_points_$($v)_vs_b28_s$arenaSeed.json"
Assert-Ok "Plattenpunkte"
python -X utf8 tools/probes/arena_round_breakdown.py $out --out "evaluations/artifacts/arena_rounds_$($v)_vs_b28_s$arenaSeed.json"
Assert-Ok "Rundenauswertung"
Write-Host ("=== {0} Kette {1} gegen {2} fertig, {3:N0} s gesamt" -f (Get-Date -Format s), $v, $ref, ((Get-Date) - $chainStart).TotalSeconds)
