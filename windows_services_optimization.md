# Optimizing Windows services for a developer

## 🔴 Services you can DISABLE:

### Unused network services:
- **Fax** — fax (if you do not use it)
- **RemoteRegistry** — remote registry
- **Telephony** — telephony
- **WebClient** — web client

### Multimedia (if you do not need it):
- **Themes** — themes (disables Aero)
- **TabletInputService** — tablet input
- **TouchKeyboard** — touch keyboard

### Legacy technologies:
- **Fax**
- **WinRM** — Windows Remote Management
- **RemoteAccess** — remote access

## 🟡 Services you can set to MANUAL:

### Development:
- **Docker Desktop Service** — start on demand
- **PostgreSQL/MySQL** — if you use them locally
- **IIS** — if you do not develop for the web

### System:
- **Windows Search** — indexing (slows the system)
- **Superfetch** — application prefetch
- **Bluetooth** — if you do not use it

## 🟢 Services you should KEEP:

### Security:
- **Windows Defender**
- **Windows Firewall**
- **SecurityHealthService**

### System:
- **Audio**
- **DHCP Client**
- **DNS Client**
- **EventLog**
- **Plug and Play**
- **RPC**
- **Task Scheduler**

## 🛠️ Service management commands:

```powershell
# Stop and disable a service
Stop-Service -Name "ServiceName" -Force
Set-Service -Name "ServiceName" -StartupType Disabled

# Switch a service to manual
Set-Service -Name "ServiceName" -StartupType Manual

# Enable a service
Set-Service -Name "ServiceName" -StartupType Automatic
Start-Service -Name "ServiceName"
```

## ⚠️ WARNING:
- Disable services one at a time
- Test the system after each change
- Create a restore point before making changes
