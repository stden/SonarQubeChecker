# Script to disable unnecessary startup programs
Write-Host "Optimizing startup..." -ForegroundColor Green

# Programs that can safely be removed from startup
$AppsToDisable = @(
    "DeepL auto-start",
    "Docker Desktop",
    "electron.app.LM Studio",
    "JetBrains Toolbox",
    "MicrosoftEdgeAutoLaunch_*",
    "Microsoft.Lists",
    "Mathworks Service Host"
)

Write-Host "`nStartup programs that can be disabled:" -ForegroundColor Yellow
foreach ($app in $AppsToDisable) {
    Write-Host "❌ $app - can be disabled to speed up boot" -ForegroundColor Red
}

Write-Host "`nPrograms that should stay:" -ForegroundColor Yellow
Write-Host "✅ SecurityHealth - system security" -ForegroundColor Green
Write-Host "✅ Greenshot - screenshots" -ForegroundColor Green
Write-Host "✅ Acronis Scheduler2 Service - backups" -ForegroundColor Green

Write-Host "`nTo disable startup programs:" -ForegroundColor Cyan
Write-Host "1. Win + R → msconfig → Startup" -ForegroundColor Gray
Write-Host "2. Or Ctrl + Shift + Esc → Startup" -ForegroundColor Gray
Write-Host "3. Disable apps with a high startup impact" -ForegroundColor Gray
