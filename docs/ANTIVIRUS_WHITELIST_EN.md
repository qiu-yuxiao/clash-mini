# Clash Mini Antivirus & Cleanup Whitelist Guide (English)

When Clash Mini minimizes to **Lightweight Mode** (closing the main window), it destroys the WebView2 UI process (~30–40 MB memory freed) while keeping the system tray process and `mini-mihomo.exe` running.

## Security Boundary & Defaults
- **Silent Start Default**: Silent start (`enable_silent_start`) is disabled by default (`false`). Users can opt in under **Settings -> Basic Settings**.
- **No Tampering**: Clash Mini uses standard OS tray APIs and never bypasses or modifies third-party security software files programmatically.

## Recommended Exclusions (Windows Defender / General Antivirus)
If your security suite flags or terminates Clash Mini components during background activity or high memory usage, add the installation folder (`C:\Program Files\Clash Mini\`) or these binaries to your exclusion/allow list:
- `clash-mini.exe` / `Clash Mini.exe`
- `mini-mihomo.exe`
- `clash-verge-service.exe`
- `clash-verge-service-install.exe`
- `clash-verge-service-uninstall.exe`
- `enableLoopback.exe`

For 360 Total Security/360 Safe performance optimization engines (`whiteinternal.ini`, `useroptm2.ini`, `useroptm_game2.ini`), follow the step-by-step Safe Mode instructions in [antivirus-whitelist.md](antivirus-whitelist.md).
