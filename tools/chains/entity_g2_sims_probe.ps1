# Sims-Vorstufe der eigenen g2-Erzeugung mit dem Erzeuger lam03a1-s2/E[u]
# (PREREG_entity_search_generations.md par.6c Nr. 4, par.6b; Vorbild Tessa PREREG_entity_g2_window.md
# par.4b/par.4d). Rezept models/entity_g2_sims_probe.recipe.json, Ausgabe data/probe_g2_sims.
# Teil A: Wert-Schwarm mit Hauptentscheid @100/@200/@400/@565 ungepaart (je 200 Partien),
#         Teilknoten fest nach R2, Runde 5 fest 400 (EINE Spec ..._margin_cheapkinds mit
#         pcr_cheap_node_kinds 1, die Stufe kommt ueber --sims); danach Divergenz und U-Brier
#         Netz gegen Suche je Stufe (net_search_divergence.py --u-brier).
# Teil B: Schueler mit main 100 (Teilknoten R2, Runde 5 400, Spec ..._margin_main100 = Suchform
#         des Schwarms @100) ohne / mit Lehrer main 400 / main 800 auf denselben Stellungen (je
#         100 Partien), danach Zugvergleich, Informationspruefung (U-Brier) und Divergenz gepaart.
# Voraussetzung: Wheel mit dem Spec-Feld pcr_cheap_node_kinds (Engine-Aenderung 2026-12-02);
# ein aelteres Wheel lehnt beide Specs als unbekanntes Feld ab.
# EXKLUSIV (Self-Play und netzgestuetzte Sonden). Start im Terminal-Tab, ohne Pipe und ohne
# Umleitung:  & .\tools\chains\entity_g2_sims_probe.ps1 [-Part A|B|All]
# LESART (Koordinator 2026-12-02, nach der Umstellung root_win_p -> value_p): mit dem neuen Wheel ist root_win_p
# beim E[u]-Erzeuger P(Sieg), root_q bleibt 0,5 + E[u] (plus Korrekturen). Deshalb je Auswertung zwei Laeufe:
#   Endung _eu (Netz auf E[u], U-Brier): gueltig sind nur die root_q-Groessen;
#   Endung _p  (Netz auf P(Sieg), Brier gegen Sieg): gueltig sind nur die root_win_p-Groessen.
param([ValidateSet("A", "B", "All")][string]$Part = "All")
$ErrorActionPreference = "Stop"
$data = "data/probe_g2_sims"
$env:MOSAIC_DATA_DIR = $data
$recipe = "models/entity_g2_sims_probe.recipe.json"
$ckpt = "models/alphazero_entity-marginlam03a1-s2.pth"
# lam03a1 hat kein eigenes Trainings-Manifest (Nachtraining der Bloecke ueber round_block_probe.py);
# Umgebung und Cache-Rezept sind die des Basislaufs lam03-s2.
$manifest = "models/manifest_train_entity-marginlam03-s2_20261202_063944.json"
$art = "evaluations/artifacts"

function Invoke-Step([string]$label, [string[]]$cmd) {
    Write-Host "=== $(Get-Date -Format 'HH:mm:ss') Start $label"
    & python -X utf8 -u @cmd
    if ($LASTEXITCODE -ne 0) { throw "$label fehlgeschlagen ($LASTEXITCODE)" }
    Write-Host "=== $(Get-Date -Format 'HH:mm:ss') Ende $label"
}

function Write-ValList([string]$pattern, [string]$out) {
    $names = Get-ChildItem -Path $data -Filter $pattern | Sort-Object Name | ForEach-Object { $_.Name }
    if (-not $names) { throw "keine Dateien fuer $pattern in $data" }
    Set-Content -Path $out -Value $names -Encoding utf8
    Write-Host "   $($names.Count) Dateien -> $out"
}

if ($Part -in "A", "All") {
    foreach ($c in "simsprobe-s100", "simsprobe-s200", "simsprobe-s400", "simsprobe-s565") {
        Invoke-Step "Self-Play $c" @("self_play.py", "--recipe", $recipe, "--class", $c)
    }
    Write-ValList "selfplay_lam03a1s2-simsprobe-s*.pkl" "$data/val_part_a.txt"
    Invoke-Step "Divergenz und U-Brier Teil A" @("tools/probes/net_search_divergence.py",
        "--data-dir", $data, "--val-list", "$data/val_part_a.txt",
        "--classes", "simsprobe-s100", "simsprobe-s200", "simsprobe-s400", "simsprobe-s565",
        "--class-prefix", "selfplay_lam03a1s2-",
        "--checkpoint", $ckpt, "--train-manifest", $manifest,
        "--margin-leaf-mode", "eu", "--u-brier", "--allow-build", "--threads", "6",
        "--out", "$art/g2_sims_probe_divergence_eu.json")
    Invoke-Step "Divergenz Teil A (P)" @("tools/probes/net_search_divergence.py",
        "--data-dir", $data, "--val-list", "$data/val_part_a.txt",
        "--classes", "simsprobe-s100", "simsprobe-s200", "simsprobe-s400", "simsprobe-s565",
        "--class-prefix", "selfplay_lam03a1s2-",
        "--checkpoint", $ckpt, "--train-manifest", $manifest,
        "--margin-leaf-mode", "p", "--threads", "6",
        "--out", "$art/g2_sims_probe_divergence_p.json")
}

if ($Part -in "B", "All") {
    foreach ($c in "agree-u100", "agree-u100-t400", "agree-u100-t800") {
        Invoke-Step "Self-Play $c" @("self_play.py", "--recipe", $recipe, "--class", $c)
    }
    Invoke-Step "Zugvergleich @100 gegen main 400" @("tools/probes/swarm_move_agreement.py",
        "--data-dir", $data, "--student-version", "lam03a1s2-agree-u100",
        "--teacher-version", "lam03a1s2-agree-u100-t400",
        "--out", "$art/g2_sims_probe_agreement_u100_vs_m400.json")
    Invoke-Step "Zugvergleich @100 gegen main 800" @("tools/probes/swarm_move_agreement.py",
        "--data-dir", $data, "--student-version", "lam03a1s2-agree-u100",
        "--teacher-version", "lam03a1s2-agree-u100-t800",
        "--out", "$art/g2_sims_probe_agreement_u100_vs_m800.json")
    Invoke-Step "Informationspruefung main 400 gegen 800 (U-Brier)" @("tools/probes/sims_information_check.py",
        "--data-dir", $data, "--low-version", "lam03a1s2-agree-u100-t400",
        "--high-version", "lam03a1s2-agree-u100-t800", "--target", "u",
        "--out", "$art/g2_sims_probe_information_m400_vs_m800_eu.json")
    Invoke-Step "Informationspruefung main 400 gegen 800 (Brier gegen Sieg)" @("tools/probes/sims_information_check.py",
        "--data-dir", $data, "--low-version", "lam03a1s2-agree-u100-t400",
        "--high-version", "lam03a1s2-agree-u100-t800", "--target", "win",
        "--out", "$art/g2_sims_probe_information_m400_vs_m800_p.json")
    Write-ValList "selfplay_lam03a1s2-agree-u100*.pkl" "$data/val_part_b.txt"
    Invoke-Step "Divergenz und U-Brier Teil B (gleiche Stellungen)" @("tools/probes/net_search_divergence.py",
        "--data-dir", $data, "--val-list", "$data/val_part_b.txt",
        "--classes", "agree-u100", "agree-u100-t400", "agree-u100-t800",
        "--class-prefix", "selfplay_lam03a1s2-",
        "--checkpoint", $ckpt, "--train-manifest", $manifest,
        "--margin-leaf-mode", "eu", "--u-brier", "--allow-build", "--threads", "6",
        "--out", "$art/g2_sims_probe_divergence_paired_eu.json")
    Invoke-Step "Divergenz Teil B (P)" @("tools/probes/net_search_divergence.py",
        "--data-dir", $data, "--val-list", "$data/val_part_b.txt",
        "--classes", "agree-u100", "agree-u100-t400", "agree-u100-t800",
        "--class-prefix", "selfplay_lam03a1s2-",
        "--checkpoint", $ckpt, "--train-manifest", $manifest,
        "--margin-leaf-mode", "p", "--threads", "6",
        "--out", "$art/g2_sims_probe_divergence_paired_p.json")
}
Write-Host "Sims-Vorstufe g2 fertig ($Part)"
