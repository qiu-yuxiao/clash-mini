# Clash Mini User Guide (English)

Clash Mini prioritizes **connection continuity**: once a working exit node is active, background monitors never switch nodes merely for lower latency, keeping terminals, AI sessions, calls, and downloads uninterrupted.

## Quick Start
1. Click the **Settings (Gear)** icon in the top-right corner.
2. Paste your subscription URL or node configuration (supports Clash YAML, sing-box JSON, SIP008 JSON, URI share links, and Base64) and click **Import**.
3. Wait for the `PROXY` exit node to become active; browsers will use the system proxy automatically.

## Ports & Routing Defaults
- **Mixed Proxy Port**: `127.0.0.1:10801`
- **External Controller API**: `127.0.0.1:9098` (internal named pipe `\\.\pipe\mini-mihomo` when external controller is disabled)
- **Default Routing Policy**: GFWList domain blacklist + direct fallback (`rule_fallback: direct`). Unlisted domains and direct public IPs bypass the proxy unless you switch to **Proxy All Traffic**.
- **TUN Mode**: Optional virtual NIC takeover for games/CLI apps that ignore Windows system proxy settings; leave disabled for daily browsing to conserve resources.

## Key Shortcuts & Features
- **`F1`**: Benchmark all nodes and select the fastest working node.
- **`F4`**: Re-test and refresh latency only for nodes matching your current filter box (e.g. `JP|SG -x2`) without switching the active node or dropping existing connections.
- **Auto-Update Check**: Enabled by default (`auto_check_update: true`) on startup (15s delay, 24h throttle); toggleable anytime inside the `?` Help menu.
- **Silent Start**: Opt-in and disabled by default (`enable_silent_start: false`); can be enabled in Basic Settings to launch directly to the tray when a profile exists.
- **Path Control (Right-Click Routing)**: Expand the window wider than `285px` (or maximize), open **Settings**, and right-click any domain/connection in **Path Control** to create top-priority `DIRECT`/`PROXY`/`REJECT` rules in global `Merge.yaml`.
