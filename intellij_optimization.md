# IntelliJ IDEA Optimization Guide

## 🚀 Performance settings

### VM Options (Help → Edit Custom VM Options):
```
-Xms2048m
-Xmx8192m
-XX:ReservedCodeCacheSize=512m
-XX:+UseG1GC
-XX:SoftRefLRUPolicyMSPerMB=50
-XX:CICompilerCount=2
-XX:+HeapDumpOnOutOfMemoryError
-Dsun.io.useCanonPrefixCache=false
-Djdk.http.auth.tunneling.disabledSchemes=""
```

### Settings to turn off:
1. **File → Settings → Build, Execution, Deployment**
   - ☐ Build project automatically
   - ☐ Compile independent modules in parallel

2. **Editor → General**
   - ☐ Sync scrolling in split editor
   - ☐ Highlight usages of element at caret

3. **Editor → Code Completion**
   - ☐ Show suggestions as you type
   - Set "Autopopup in" to 1000ms

4. **Editor → Inspections**
   - Disable unused inspections
   - Keep only the critical ones

5. **Version Control**
   - ☐ Show author and date in the editor

## 🔌 Plugins to disable

### High impact:
- [ ] AI Assistant
- [ ] GitHub Copilot
- [ ] Docker
- [ ] Kubernetes
- [ ] Database Tools and SQL
- [ ] Markdown

### Medium impact:
- [ ] Spring Boot
- [ ] Maven Helper
- [ ] HTTP Client
- [ ] UML Support
- [ ] Terminal
- [ ] Cloud Code (AWS/GCP)

### Indexing:
- Exclude from indexing:
  - node_modules/
  - .git/
  - target/
  - build/
  - dist/

## ⚡ Quick actions
1. File → Invalidate Caches and Restart
2. Increase the memory heap in Help → Change Memory Settings
3. Disable unused languages in Settings → Languages & Frameworks
