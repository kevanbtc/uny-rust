Param(
    [switch]$NoGrafana
)

$ErrorActionPreference = 'Stop'

function Write-Info($msg) {
    Write-Host "[+] $msg" -ForegroundColor Cyan
}

function Ensure-Prometheus {
    $promVersion = '2.52.0'
    $toolsDir   = Join-Path $PSScriptRoot '.tools'
    $promDir    = Join-Path $toolsDir "prometheus-$promVersion.windows-amd64"
    $promExe    = Join-Path $promDir 'prometheus.exe'

    if (Test-Path $promExe) {
        return $promExe
    }

    Write-Info "Downloading Prometheus $promVersion..."
    New-Item -ItemType Directory -Force -Path $toolsDir | Out-Null
    $zipPath = Join-Path $toolsDir "prometheus-$promVersion.windows-amd64.zip"
    $url = "https://github.com/prometheus/prometheus/releases/download/v$promVersion/prometheus-$promVersion.windows-amd64.zip"
    Invoke-WebRequest -Uri $url -OutFile $zipPath

    Write-Info "Extracting Prometheus..."
    Expand-Archive -Path $zipPath -DestinationPath $toolsDir -Force
    Remove-Item $zipPath -Force
    return $promExe
}

function Start-Prometheus {
    $promExe = Ensure-Prometheus
    $configPath = Join-Path $PSScriptRoot 'prometheus.yml'
    if (-not (Test-Path $configPath)) {
        throw "prometheus.yml not found at $configPath"
    }
    Write-Info "Starting Prometheus (config: $configPath)..."
    $proc = Start-Process -FilePath $promExe -ArgumentList "--config.file=$configPath" -PassThru
    Write-Info "Prometheus PID: $($proc.Id)"
}

function Start-Optimizer {
    $projDir = $PSScriptRoot
    Write-Info "Starting Optimizer (port 8788)..."
    Start-Process -FilePath powershell.exe -ArgumentList "-NoLogo -NoProfile -Command `"cd '$projDir'; cargo run --release`"" | Out-Null
}

function Start-Node {
    $nodeDir = Join-Path (Split-Path $PSScriptRoot -Parent) 'node'
    if (-not (Test-Path $nodeDir)) { throw "node project not found at $nodeDir" }
    Write-Info "Starting Node (port 3030)..."
    Start-Process -FilePath powershell.exe -ArgumentList "-NoLogo -NoProfile -Command `"cd '$nodeDir'; cargo run --release`"" | Out-Null
}

function Start-Grafana {
    if ($NoGrafana) { return }
    Write-Info "Grafana not automated in this script (optional). Use Docker/installer if needed."
}

Write-Info 'Bringing up local stack without Docker...'
Start-Prometheus
Start-Optimizer
Start-Node
Start-Grafana

Write-Info 'Stack launch initiated. Check endpoints after ~60s:'
Write-Host "  Prometheus: http://localhost:9090/api/v1/targets" -ForegroundColor Green
Write-Host "  Node metrics: http://localhost:3030/metrics" -ForegroundColor Green
Write-Host "  Optimizer stats: http://localhost:8788/stats" -ForegroundColor Green
Write-Host "  RL recommend: http://localhost:8788/rl/recommend" -ForegroundColor Green
