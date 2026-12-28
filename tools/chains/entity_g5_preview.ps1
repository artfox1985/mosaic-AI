# Vorab-Messungen g5 auf der Hauptmaschine (evaluations/PREREG_entity_g5_plan.md par.8; Skill mosaic-generation-turnover
# Schritt 1b). Startet KEINE Erzeugung, nur die drei Probe-Klassen zu 50 Partien (data/probe_g5_chunk). Nacheinander:
#   probe        Probe-Chunks policy, dice, early4 mit g4-b20s1 (ueber tools/chains/entity_g5_generation.ps1)
#   divergence   Suche gegen Netz auf diesen Partien, Wert (U-Brier) und Zug
#   n_vs_2n      Zugvergleich N gegen 2N auf dem g4-Val-Satz, 100 Stellungen je Runde, Rauschboden N gegen N
#   lookback     Rueckblick: KL(Suche || Prior) auf dem g4-Val-Satz, g3-b31sN gegen g4-b20sN
# Wartet, bis die Maschine 60 s am Stueck frei ist (hoechstens 3 h), und prueft vor und nach jedem Schritt die installierte Engine.
# Exklusiv, ohne Pipe. Statusdatei logs/g5_preview.status. Abbruch: ab dem genannten Schritt mit -From fortsetzen.
#   pwsh -NoProfile -File tools/chains/entity_g5_preview.ps1 [-From divergence]
param([ValidateSet("probe", "divergence", "n_vs_2n", "lookback")][string]$From = "probe")
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
$status = "logs/g5_preview.status"
$art = "evaluations/artifacts"
$t0 = Get-Date
function Stop-Chain([string]$text, [int]$code) { "FEHLER $text $code $(Get-Date -Format s)" | Set-Content $status; Write-Host "ABBRUCH: $text"; exit $code }
if (@(Get-ChildItem Env: | Where-Object { $_.Name -like "MOSAIC_*" }).Count -gt 0) { Stop-Chain "MOSAIC_*-Variablen in der Shell" 2 }
function Get-Busy { @(Get-CimInstance Win32_Process | Where-Object { ($_.Name -match 'python' -and $_.CommandLine -match 'self_play|paired_|arena|probe|train\.py|unittest|maturin') -or $_.Name -match '^(cargo|maturin|rustc)' }) }
function Assert-Engine([string]$where) {
    $sha = & python -X utf8 -c "import glob,hashlib,importlib.util as u,os;print(hashlib.sha256(open(glob.glob(os.path.dirname(u.find_spec('mosaic_rust').origin)+'/*.pyd')[0],'rb').read()).hexdigest()[:12])"
    if ($sha -ne "dd38c53841ad") { Stop-Chain "andere Engine installiert ($sha) $where" 3 }
}
$free = 0
while ($free -lt 4) {
    if (@(Get-Busy).Count -eq 0) { $free++ } else { $free = 0 }
    if (((Get-Date) - $t0).TotalHours -gt 3) { Stop-Chain "Maschine nach 3 h noch belegt" 2 }
    "wartet auf freie Maschine $(Get-Date -Format s)" | Set-Content $status
    if ($free -eq 0) { Write-Host "$(Get-Date -Format s) Maschine belegt, warte" }
    Start-Sleep -Seconds 20
}
Assert-Engine "vor dem Start"
$t0 = Get-Date
$nsd = @("-X", "utf8", "-u", "tools/probes/net_search_divergence.py")
$g3 = @{ 1 = "models/manifest_train_g3-b31s1_p_20261220_031329.json"; 2 = "models/manifest_train_g3-b31s2_p_20261220_052903.json" }
$g4 = @{ 1 = "models/manifest_train_g4-b20s1_p_20261226_161453.json"; 2 = "models/manifest_train_g4-b20s2_p_20261226_202228.json" }
$steps = @(
    @{ Group = "divergence"; Name = "divergence"; Out = "$art/g5_preview_divergence.json"; Args = $nsd + @("--checkpoint", "models/alphazero_g4-b20s1.pth",
        "--train-manifest", $g4[1], "--data-dir", "data/probe_g5_chunk", "--files", "selfplay_g4-b20s1-*.pkl",
        "--classes", "g4-b20s1-policy-probe", "g4-b20s1-dice-v2-r1-probe", "g4-b20s1-early4-probe",
        "--class-prefix", "selfplay_", "--margin-leaf-mode", "eu", "--u-brier", "--device", "cuda", "--allow-build") },
    @{ Group = "n_vs_2n"; Name = "n_vs_2n"; Out = "$art/g5_preview_n_vs_2n.json"; Args = @("-X", "utf8", "-u", "tools/probes/value_tower_move_divergence.py",
        "--model-a", "models/alphazero_g4-b20s1_moments_leafeu.onnx", "--model-b", "models/alphazero_g4-b20s1_moments_leafeu.onnx",
        "--spec", "models/g5_generation.spec.json", "--spec-b", "models/g5_generation_2n.spec.json",
        "--window", "data/window_entity_g4_val.txt", "--per-round", "100", "--threads", "10", "--no-root-value") }
)
foreach ($r in @(@("g3-b31", 1, $g3), @("g3-b31", 2, $g3), @("g4-b20", 1, $g4), @("g4-b20", 2, $g4))) {
    $net = "$($r[0])s$($r[1])"
    $steps += @{ Group = "lookback"; Name = "lookback_$net"; Out = "$art/g5_lookback_$net.json"; Args = $nsd + @("--checkpoint", "models/alphazero_$net.pth",
        "--train-manifest", $r[2][$r[1]], "--val-list", "data/window_entity_g4_val.txt", "--classes", "g3-b31s1-policy", "g3-b31s2-policy",
        "--class-prefix", "selfplay_", "--margin-leaf-mode", "eu", "--device", "cuda", "--allow-build") }
}
$groups = @("probe", "divergence", "n_vs_2n", "lookback")
$first = $groups.IndexOf($From)
$steps = @($steps | Where-Object { $groups.IndexOf($_.Group) -ge $first })
foreach ($s in $steps) { if (Test-Path $s.Out) { Stop-Chain "$($s.Out) liegt schon" 2 } }
$secs = [ordered]@{}
if ($first -eq 0) {
    "laeuft probe seit $(Get-Date -Format s)" | Set-Content $status
    $ts = Get-Date
    & pwsh -NoProfile -File tools/chains/entity_g5_generation.ps1 -Classes "probe-s1-policy,probe-s1-dice,probe-s1-early4" -Name probe
    if ($LASTEXITCODE -ne 0) { Stop-Chain "probe" $LASTEXITCODE }
    Assert-Engine "nach probe"
    $secs["probe"] = [math]::Round(((Get-Date) - $ts).TotalSeconds, 1)
}
foreach ($s in $steps) {
    "laeuft $($s.Name) seit $(Get-Date -Format s)" | Set-Content $status
    Write-Host "=== $(Get-Date -Format s) $($s.Name)"
    $ts = Get-Date
    $callArgs = $s.Args + @("--out", $s.Out)
    & python @callArgs
    if ($LASTEXITCODE -ne 0) { Stop-Chain $s.Name $LASTEXITCODE }
    Assert-Engine "nach $($s.Name)"
    $secs[$s.Name] = [math]::Round(((Get-Date) - $ts).TotalSeconds, 1)
}
$wall = [math]::Round(((Get-Date) - $t0).TotalSeconds, 1)
[ordered]@{ kette = "tools/chains/entity_g5_preview.ps1"; ab_schritt = $From; wanduhr_s = $wall; schritte_wanduhr_s = $secs } | ConvertTo-Json | Set-Content "$art/g5_preview_laufzeit_$From.json" -Encoding utf8
"fertig $(Get-Date -Format s) wanduhr_s $wall" | Set-Content $status
Write-Host "=== Vorab-Messungen g5 fertig, wanduhr_s $wall ==="
