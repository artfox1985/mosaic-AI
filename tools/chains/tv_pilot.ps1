# Pilot der Sonde T-V (evaluations/PREREG_entity_attention_architecture.md par.5b, Bauplan T-V):
# 20 Entscheide mit Alternative, M = 8 gekoppelte Fortsetzungen je Kandidat, Tessa gegen Tessa @400.
# Wartet, bis der Monolith der ersten Entity-Generation steht (Blockbau ist CPU-Volllast), und laeuft
# dann als EIN CPU-Auftrag neben dem GPU-Training. Wiederaufnehmbar (playouts.jsonl wird fortgesetzt).
# Aufruf aus dem Repo-Wurzelverzeichnis:
#   powershell -ExecutionPolicy Bypass -File tools/chains/tv_pilot.ps1
$mono = "data/.cache_9aefa77e09bb.h5"
while (-not (Test-Path $mono)) {
    Write-Host "warte auf Monolith ($mono) $(Get-Date -Format s)"
    Start-Sleep -Seconds 60
}
Start-Sleep -Seconds 180
$out = "evaluations/artifacts/tv_pilot_20261123"
if (-not (Test-Path "$out/decisions.jsonl")) {
    Write-Host "=== Auswahl $(Get-Date -Format s) ==="
    python -X utf8 -u tools/probes/tiling_investment_probe.py select --out $out --n-ambiguous 20
    if ($LASTEXITCODE -ne 0) { Write-Host "ABBRUCH Auswahl (Exit $LASTEXITCODE)"; exit 1 }
}
Write-Host "=== Fortsetzungen $(Get-Date -Format s) ==="
python -X utf8 -u tools/probes/tiling_investment_probe.py playout --out $out --m 8 --threads 10
if ($LASTEXITCODE -ne 0) { Write-Host "ABBRUCH Fortsetzungen (Exit $LASTEXITCODE)"; exit 1 }
Write-Host "=== Bericht $(Get-Date -Format s) ==="
python -X utf8 -u tools/probes/tiling_investment_probe.py report --out $out
Write-Host "=== fertig $(Get-Date -Format s) ==="
