# Sims-Vorschau g4 mit dem Erzeuger g3-b31s1 (evaluations/PREREG_entity_g4_experiment_plan.md par.11d Nr. 7; Skill
# mosaic-generation-turnover Schritt 1b Nr. 1-3 und 7). Der Lehrerpfad, auf dem die g3-Vorschau lief, ist zurueckgebaut
# (Commit 6b07a729); Ersatz fuer Nr. 3 ist der Zugvergleich auf festen Stellungen ueber den Arena-Entscheid.
#   (1) Divergenz Netz gegen Suche auf den Records des Probe-Chunks (Weg C, Wuerfel, Ausflug Einpass), Netz g3-b31s1.
#   (2) Zugvergleich N gegen 2N: g3-b31s1 mit Spec g3-b31s1_st (N) und g3-b31s1_st_2n (Sims je Knotenart verdoppelt,
#       r5_net_sims 400 gleich), 100 Drafting-Stellungen je Runde aus dem g3-Val-Satz, Rauschboden N gegen N mit
#       anderem Such-Seed.
# Exklusiv, ohne Pipe. Statusdatei logs/g4_sims_preview.status. Aufruf aus dem Projektordner:
#   pwsh -NoProfile -File tools/chains/entity_g4_sims_preview.ps1
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
$status = "logs/g4_sims_preview.status"
New-Item -ItemType Directory -Force logs | Out-Null
$t0 = Get-Date
$shellEnv = @(Get-ChildItem Env: | Where-Object { $_.Name -like "MOSAIC_*" })
if ($shellEnv.Count -gt 0) { "FEHLER start 2 $(Get-Date -Format s)" | Set-Content $status; Write-Host "ABBRUCH: MOSAIC_* in der Shell"; exit 2 }
$busy = @(Get-CimInstance Win32_Process | Where-Object { ($_.Name -match 'python' -and $_.CommandLine -match 'self_play|paired_|arena|probe|train\.py|unittest') -or $_.Name -match '^(cargo|maturin|rustc)' })
if ($busy.Count -gt 0) { "FEHLER start 2 $(Get-Date -Format s)" | Set-Content $status; Write-Host "ABBRUCH: Maschine belegt (PID $(($busy | ForEach-Object { $_.ProcessId }) -join ', '))"; exit 2 }
$div = "evaluations/artifacts/g4_sims_preview_divergence.json"
$k8a = "evaluations/artifacts/g4_sims_preview_n_vs_2n.json"
foreach ($f in @($div, $k8a)) { if (Test-Path $f) { Write-Host "ABBRUCH: $f liegt schon"; exit 2 } }
$steps = @(
    @{ Name = "divergenz_probe_chunk"; Args = @("-X", "utf8", "-u", "tools/probes/net_search_divergence.py",
        "--checkpoint", "models/alphazero_g3-b31s1.pth", "--train-manifest", "models/manifest_train_g3-b31s1_p_20261220_031329.json",
        "--data-dir", "data/probe_g4_chunk_mixed", "--files", "selfplay_g3-b31s1-*.pkl",
        "--classes", "g3-b31s1-policy-probe", "g3-b31s1-dice-v2-r1-probe", "g3-b31s1-excursion-onepass-probe",
        "--class-prefix", "selfplay_", "--margin-leaf-mode", "eu", "--u-brier", "--device", "cuda", "--allow-build", "--out", $div) },
    @{ Name = "zugvergleich_n_vs_2n"; Args = @("-X", "utf8", "-u", "tools/probes/value_tower_move_divergence.py",
        "--model-a", "models/alphazero_g3-b31s1_moments_leafeu.onnx", "--model-b", "models/alphazero_g3-b31s1_moments_leafeu.onnx",
        "--spec", "models/g3-b31s1_st.spec.json", "--spec-b", "models/g3-b31s1_st_2n.spec.json",
        "--window", "data/window_entity_g3_val.txt", "--per-round", "100", "--threads", "10", "--no-root-value", "--out", $k8a) }
)
# Die Divergenz-Sonde liest EINEN Datenordner: Weg C und Wuerfel aus dem S-Probe-Chunk, Ausflug aus der Einpass-Probe
# (die S-Ausflugsprobe ist nicht der Erzeugungsstand). Kopien in einen eigenen Ordner (kein harter Link: der Projektordner liegt unter OneDrive).
$mixed = "data/probe_g4_chunk_mixed"
if (-not (Test-Path $mixed)) {
    New-Item -ItemType Directory $mixed | Out-Null
    foreach ($src in @(Get-ChildItem data/probe_g4_chunk -Filter "selfplay_g3-b31s1-policy-probe_*.pkl") + @(Get-ChildItem data/probe_g4_chunk -Filter "selfplay_g3-b31s1-dice-v2-r1-probe_*.pkl") + @(Get-ChildItem data/probe_g4_chunk_onepass -Filter "selfplay_*.pkl")) {
        Copy-Item $src.FullName (Join-Path $mixed $src.Name)
    }
}
$secs = [ordered]@{}
foreach ($s in $steps) {
    "laeuft $($s.Name) seit $(Get-Date -Format s)" | Set-Content $status
    Write-Host "=== $(Get-Date -Format s) $($s.Name)"
    $ts = Get-Date
    & python @($s.Args)
    if ($LASTEXITCODE -ne 0) { "FEHLER $($s.Name) $LASTEXITCODE $(Get-Date -Format s)" | Set-Content $status; Write-Host "FEHLER: $($s.Name) Code $LASTEXITCODE"; exit $LASTEXITCODE }
    $secs[$s.Name] = [math]::Round(((Get-Date) - $ts).TotalSeconds, 1)
}
$wall = [math]::Round(((Get-Date) - $t0).TotalSeconds, 1)
[ordered]@{ kette = "tools/chains/entity_g4_sims_preview.ps1"; wanduhr_s = $wall; schritte_wanduhr_s = $secs } | ConvertTo-Json | Set-Content "evaluations/artifacts/g4_sims_preview_laufzeit.json" -Encoding utf8
"fertig $(Get-Date -Format s) wanduhr_s $wall" | Set-Content $status
Write-Host "=== Sims-Vorschau fertig, wanduhr_s $wall ==="
