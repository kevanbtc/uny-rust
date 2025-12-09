# Start Docker Desktop and Wait for Ready
Write-Host "Starting Docker Desktop..." -ForegroundColor Cyan

# Kill any existing Docker processes
Get-Process | Where-Object {$_.Name -like "*docker*"} | Stop-Process -Force -ErrorAction SilentlyContinue
Start-Sleep -Seconds 3

# Start Docker Desktop
$dockerPath = "C:\Program Files\Docker\Docker\Docker Desktop.exe"
if (Test-Path $dockerPath) {
    Start-Process $dockerPath
    Write-Host "Docker Desktop process started" -ForegroundColor Green
} else {
    Write-Host "Docker Desktop not found at: $dockerPath" -ForegroundColor Red
    Write-Host "Please install Docker Desktop or update the path" -ForegroundColor Yellow
    exit 1
}

# Wait for Docker to be ready (up to 2 minutes)
Write-Host "Waiting for Docker daemon to be ready..." -ForegroundColor Cyan
$maxWait = 120
$elapsed = 0

while ($elapsed -lt $maxWait) {
    Start-Sleep -Seconds 5
    $elapsed += 5
    
    Write-Host "Checking Docker status ($elapsed seconds)..." -ForegroundColor Gray
    
    try {
        $dockerVersion = docker version 2>&1
        if ($LASTEXITCODE -eq 0) {
            Write-Host "`n✓ Docker is ready!" -ForegroundColor Green
            Write-Host "`nDocker Version:" -ForegroundColor Cyan
            docker version
            Write-Host "`nYou can now run:" -ForegroundColor Yellow
            Write-Host "  docker compose build" -ForegroundColor White
            Write-Host "  docker compose up -d" -ForegroundColor White
            exit 0
        }
    } catch {
        # Continue waiting
    }
}

Write-Host "`n⚠ Docker took longer than expected to start" -ForegroundColor Yellow
Write-Host "Try these commands manually:" -ForegroundColor Cyan
Write-Host "  1. Open Docker Desktop from Start Menu" -ForegroundColor White
Write-Host "  2. Wait for the whale icon in system tray to be steady (not animating)" -ForegroundColor White
Write-Host "  3. Then run: docker compose build" -ForegroundColor White
