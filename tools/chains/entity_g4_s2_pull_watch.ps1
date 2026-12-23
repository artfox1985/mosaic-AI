# Waechter: g4-Erzeugung Seed 2 von der zweiten Maschine abholen, sobald ihr Bericht fertig ist
# (tools/chains/entity_g4_generation_s2_remote.md Abschnitt 5; PREREG_entity_g4_experiment_plan.md).
#
# Wartet, bis auf der zweiten Maschine der Bericht data/report_g4_s2.md liegt und seit -StableSeconds unveraendert ist
# und die Hashliste data/hashes_g4_s2.csv da ist. Dann robocopy der Partien, Manifeste und der
# Hashliste und des Berichts nach data/, Hash-Vergleich jeder Datei, Dateizahlen je Klasse gegen die Erwartung (policy 1.100,
# dice-v2-r1 200, excursion 700; Abweichung der Stueckzahl nur als HINWEIS, massgeblich ist die Hashliste). Kopiert nur, loescht und registriert nichts.
# Der Rechnername kommt als Parameter, nie ins Repo (CLAUDE.md "Oeffentliches Repo").
#
# Statusdatei: logs/g4_s2_pull.status ("wartet ...", "kopiert ...", "fertig ...", "FEHLER ...").
# Aufruf: pwsh -NoProfile -File tools/chains/entity_g4_s2_pull_watch.ps1 -RemoteRoot \\<rechner>\mosaic-AI [-PollSeconds 120]

param(
    [Parameter(Mandatory = $true)][string]$RemoteRoot,
    [int]$PollSeconds = 120,
    [int]$StableSeconds = 120
)
$ErrorActionPreference = "Stop"
$status = "logs/g4_s2_pull.status"
function Set-Status([string]$text) { Set-Content -Path $status -Value $text -Encoding utf8; Write-Host "$(Get-Date -Format s) $text" }
function Fail([string]$text) { Set-Status "FEHLER $text $(Get-Date -Format s)"; exit 1 }

$remoteData = Join-Path $RemoteRoot "data"
$remoteCsv = Join-Path $remoteData "hashes_g4_s2.csv"
$remoteReport = Join-Path $remoteData "report_g4_s2.md"
$expected = [ordered]@{ "policy" = 1100; "dice-v2-r1" = 200; "excursion" = 700 }

Set-Status "wartet auf Bericht der zweiten Maschine seit $(Get-Date -Format s)"
while ($true) {
    $remoteStatus = Get-ChildItem (Join-Path $RemoteRoot "logs") -Filter "*g4*s2*.status" -ErrorAction SilentlyContinue |
        Sort-Object LastWriteTime -Descending | Select-Object -First 1
    $statusText = if ($remoteStatus) { (Get-Content $remoteStatus.FullName -Raw).Trim() } else { "(keine Statusdatei)" }
    $count = (Get-ChildItem $remoteData -Filter "selfplay_g3-b31s2-*.pkl" -ErrorAction SilentlyContinue | Measure-Object).Count
    $csvReady = $false
    if ((Test-Path $remoteReport) -and (Test-Path $remoteCsv)) {
        $age = ((Get-Date) - (Get-Item $remoteReport).LastWriteTime).TotalSeconds
        $csvReady = $age -ge $StableSeconds
    }
    Write-Host "$(Get-Date -Format s) drueben: $statusText | Dateien $count | Bericht bereit: $csvReady"
    if ($statusText -match "^FEHLER") { Fail "Kette drueben meldet: $statusText" }
    if ($csvReady) { break }
    Start-Sleep -Seconds $PollSeconds
}

Set-Status "kopiert seit $(Get-Date -Format s)"
& robocopy $remoteData data "selfplay_g3-b31s2-*.pkl" "manifest_g3-b31s2-*.json" hashes_g4_s2.csv report_g4_s2.md /Z /NP /NFL /NDL
if ($LASTEXITCODE -ge 8) { Fail "robocopy Exit $LASTEXITCODE" }

$rows = Import-Csv data/hashes_g4_s2.csv
$bad = @()
$i = 0
foreach ($r in $rows) {
    $i++
    $local = Join-Path data $r.Name
    if (-not (Test-Path $local)) { $bad += "$($r.Name) fehlt"; continue }
    if ((Get-FileHash $local).Hash -ne $r.Hash) { $bad += "$($r.Name) Hash abweichend" }
    if ($i % 200 -eq 0) { Write-Host "  Hash-Vergleich $i/$($rows.Count)" }
}
$notes = @()
# Gegenrichtung: jede kopierte Partiedatei steht in der Hashliste.
$listed = @{}; foreach ($r in $rows) { $listed[$r.Name] = $true }
Get-ChildItem data -Filter "selfplay_g3-b31s2-*.pkl" | Where-Object { -not $listed.ContainsKey($_.Name) } | ForEach-Object { $bad += "$($_.Name) nicht in der Hashliste" }
$counts = foreach ($k in $expected.Keys) {
    $n = (Get-ChildItem data -Filter "selfplay_g3-b31s2-$($k)_*.pkl" | Measure-Object).Count
    "$k $n/$($expected[$k])"
    if ($n -ne $expected[$k]) { $notes += "Klasse $k hat $n statt $($expected[$k])" }
}
Write-Host "Dateien je Klasse: $($counts -join ', ')"
if ($bad.Count -gt 0) {
    $bad | Select-Object -First 20 | ForEach-Object { Write-Host "  ABWEICHUNG $_" }
    Fail "$($bad.Count) Abweichungen (Hashliste $($rows.Count) Zeilen; $($counts -join ', '))"
}
Set-Status "fertig $(Get-Date -Format s) Hashliste $($rows.Count) Zeilen gleich; $($counts -join ', ')$(if ($notes.Count -gt 0) { '; HINWEIS Stueckzahl: ' + ($notes -join ', ') })"
