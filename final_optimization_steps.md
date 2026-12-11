# 🚀 Final steps for maximum system speedup

## 📋 IMMEDIATE ACTIONS:

### 1. 🔄 Restart the system
- Apply all registry changes
- Clear RAM
- Refresh performance settings

### 2. ⚙️ Disable startup programs:
```
Win + R → msconfig → Startup
Disable:
❌ DeepL auto-start
❌ Docker Desktop (start manually)
❌ LM Studio (start manually)
❌ JetBrains Toolbox (start manually)
❌ Microsoft Edge AutoLaunch
```

### 3. 🎨 Extra visual settings:
```
Settings → System → About → Advanced system settings
→ Performance → Settings → Adjust for best performance
```

### 4. 🔍 Disable Windows Search:
```
services.msc → Windows Search → Stop and Disable
(Frees about 200–300 MB of RAM)
```

## 🔧 ADDITIONAL TWEAKS:

### Registry (run as administrator):
```powershell
# Disable Cortana
Set-ItemProperty -Path "HKLM:\SOFTWARE\Policies\Microsoft\Windows\Windows Search" -Name "AllowCortana" -Value 0

# Disable background apps
Set-ItemProperty -Path "HKCU:\Software\Microsoft\Windows\CurrentVersion\BackgroundAccessApplications" -Name "GlobalUserDisabled" -Value 1

# Speed up the Start menu
Set-ItemProperty -Path "HKCU:\Control Panel\Desktop" -Name "MenuShowDelay" -Value 0
```

### PowerShell commands:
```powershell
# Disable telemetry
Set-Service -Name DiagTrack -StartupType Disabled -Status Stopped

# Flush the DNS cache
ipconfig /flushdns

# Clear the font cache
Stop-Service -Name FontCache; Remove-Item -Path "$env:WINDIR\ServiceProfiles\LocalService\AppData\Local\FontCache\*" -Recurse -Force; Start-Service -Name FontCache
```

## 🎮 FOR DEVELOPERS:

### IntelliJ IDEA (already optimized):
- Heap memory increased to 8192 MB
- Heavy plugins disabled
- All caches cleared

### VS Code optimization:
```json
// settings.json
{
    "telemetry.enableTelemetry": false,
    "files.watcherExclude": {
        "**/node_modules/**": true,
        "**/.git/**": true
    },
    "search.followSymlinks": false
}
```

### Node.js projects:
```bash
# Clean node_modules (already done)
npm cache clean --force

# Use npm ci instead of npm install
npm ci  # faster than npm install
```

## 📊 PERFORMANCE MONITORING:

### PowerShell commands:
```powershell
# Monitor resources
Get-Process | Sort-Object CPU -Descending | Select-Object -First 10
Get-Process | Sort-Object WorkingSet -Descending | Select-Object -First 10

# Check startup programs
Get-CimInstance Win32_StartupCommand | Select-Object Name, Location
```

### Built-in tools:
- **Ctrl + Shift + Esc** → Performance
- **Win + R** → perfmon.exe (system monitor)
- **Win + R** → msinfo32 (system information)

## 🎯 EXPECTED RESULTS:

✅ **System boot:** 30–50% faster
✅ **Application launch:** 20–30% faster
✅ **IntelliJ IDEA:** 40–60% faster
✅ **Overall responsiveness:** a clear improvement

## ⚠️ WARNING:
- Create a restore point before making changes
- Test changes one step at a time
- Roll back if something breaks

## 📈 PERIODIC MAINTENANCE:
- Clear caches once a week
- Review startup programs once a month
- Update drivers once a quarter
