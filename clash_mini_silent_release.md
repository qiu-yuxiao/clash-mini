# 👑 Clash Mini One-Click Silent Release Guidelines

> [!IMPORTANT]
> **These guidelines are for AI Agent automatic releases. Any unexpected dialogs or workflow errors caused by violating these rules will be considered a critical failure.**
>
> **[Kernel Release Guideline] Build-time sidecar binaries (`mini-mihomo`, `clash-verge-service-ipc`, `enableLoopback.exe`) are pinned to explicit versions and verified against official SHA-256 digests in `scripts/prebuild.mjs` (never fetched unverified at build time).**

---

## 🔐 Token Usage Rule (Highest Priority)

- **Strictly forbidden in repository working directory**: Never store plaintext tokens (`github_token.txt`) or updater signing keys (`tauri-key` / `tauri-key.pub`) inside the repository directory.
- Authenticate via `gh auth login`, pre-injected `$env:GH_TOKEN`, or an external token file stored outside the repo (default: `%APPDATA%\clash-mini-release\github_token.txt`, or `$env:CLASH_MINI_TOKEN_FILE`).
- It is strictly forbidden to print or output the token value to logs or embed it in command-line strings.
- Token reading example (when using external token file):
  ```powershell
  $TokenPath = Join-Path $env:APPDATA "clash-mini-release\github_token.txt"
  $env:GH_TOKEN = (Get-Content $TokenPath -Raw -Encoding UTF8).Trim()
  # After this, all gh commands automatically use this environment variable without passing it as an argument.
  ```

---

## 🛡️ Proxy Server Protection Rule (Highest Priority)

- The local execution environment runs a TUN mode proxy server, and **the release workflow requires no proxy configuration**.
- **It is strictly forbidden** to kill, stop, restart, or interfere with the following live proxy processes, services, and ports: `clash-mini`, `mini-mihomo`, `clash_verge_service`, `verge-mihomo`, `clash-verge`, ports `10801`, `9098`, `33335`.
- Release scripts must not contain any `Stop-Process` or `taskkill` commands targeting the above processes.

---

## 🚦 Standard Release Path (The Only Recommended Flow)

### Trigger Condition
Local code has been fully committed, and a new version needs to be released.

### One-Click Execution
```powershell
.\scripts\release.ps1 <version>
# Example: .\scripts\release.ps1 1.4.5
```

The user **only needs to click Submit once** to confirm, and the script will automatically complete all of the following phases without manual intervention:

---

## 🃏 Phase 1: Local Preparation (~1 minute)

The script executes automatically without any interactive prompts:

1. **Token Load**: Validate that no secret files exist in repo root, then resolve auth from `$env:GH_TOKEN`, active `gh auth` session, or external `%APPDATA%\clash-mini-release\github_token.txt` (silent, never printed).
2. **Pre-flight Checks**:
   - Confirm currently on `dev` branch.
   - Confirm local workspace is clean (no uncommitted changes).
   - Confirm version number format is valid (`x.y.z`).
   - Confirm tag `v<version>` does not conflict with existing tags.
3. **Version Update**: Call `python scripts/bump_version.py <version>` to update the 3-file version source of truth:
   - `package.json`
   - `src-tauri/tauri.conf.json`
   - `src-tauri/Cargo.toml`
   - (`updater/app-update.json` is strictly synced post-publish by the CI `update_dev` job, never pre-written locally.)
4. **Git Operations (Executed Silently by `release.ps1`)**:
   - Run `python verify.py` preflight check first.
   - Commit the 3 version files + `Cargo.lock` via standard `git commit` (without `--no-verify`), then push `dev` and tag `v<version>` via TLS-verified `Invoke-GitPushWithSslFallback` (never disables `http.sslVerify`).
5. **Print Actions Monitoring Link**: `https://github.com/qiu-yuxiao/clash-mini/actions`

> [!WARNING]
> **Pushing any new commits to the `dev` branch is prohibited from the time `git push origin v<version>` triggers the CI until the CI `update_dev` job finishes.**
> Reason: The CI `update_dev` job automatically generates and force-pushes `app-update.json` to `dev`. Any prior `git push origin dev` might conflict with or overwrite the CI commit.

---

## 🃠 Phase 2: Cloud Build Monitoring (Polled every 3 minutes, ~30 minutes)

The script queries the Actions run status via the GitHub API, printing progress **every 3 minutes**:

```
[12:05] ⏳ CI Status: in_progress | Elapsed: 3 min | Stage: build
[12:08] ⏳ CI Status: in_progress | Elapsed: 6 min | Stage: build
...
[12:32] ✅ CI Status: completed | Conclusion: success | Total Time: 27 min
```

### Automatic Error Resolution

| Failure Type | Auto-handling Method |
|---|---|
| Network timeout / temporary API error | Wait 3 minutes and retry polling, up to 2 retries |
| CI Run queue timeout (> 15 minutes before starting) | Delete tag and push again to trigger a new Run, up to 1 retry |
| Build failure (compile/signature error) | Print the full error log URL, stop and report, requires manual intervention |

---

## 🏁 Phase 3: Verification & Completion (~2 minutes)

After the CI succeeds, the script automatically:

1. Waits for the Draft Release to be published (polls for `draft=false`).
2. Downloads `setup.exe` to `portable_test/` directory.
3. Verifies that the file size is > 0 (confirms the artifact is valid).
4. Prints final report:
   ```
   ✅ Release Succeeded!
   Version: v1.4.5
   File: portable_test/Clash.Mini_1.4.5_x64-setup.exe (42.3 MB)
   Release: https://github.com/qiu-yuxiao/clash-mini/releases/tag/v1.4.5
   ```

---

## 🔧 Emergency Rollback Plan (Only used when release.ps1 is completely unavailable)

> [!CAUTION]
> The following is a manual emergency operation and **should absolutely not be used under normal circumstances**. Every step must be executed manually, and the operator assumes all risks.

1. **Update Version**: Run `python scripts/bump_version.py <version>` (updates the 3 version sources: `package.json`, `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml`; never edit `updater/app-update.json` locally before CI publishes).
2. **Register Docs & Verify**: Record changes in `clash_mini_agreements.md`, update `bug_list.md` / `Changelog.md`, and run `python verify.py`.
3. **Git Commit** (standard hook-verified commit; never bypass pre-commit checks):
   ```powershell
   git add package.json src-tauri/tauri.conf.json src-tauri/Cargo.toml Cargo.lock clash_mini_agreements.md
   git commit -m "release: bump version to <version>"
   git push origin dev
   git tag v<version>
   git push origin v<version>
   ```
4. **Monitor CI**: Manually visit `https://github.com/qiu-yuxiao/clash-mini/actions` to inspect build status.
5. **Download Artifact** (using `gh auth` or external token outside the repo):
   ```powershell
   $TokenPath = Join-Path $env:APPDATA "clash-mini-release\github_token.txt"
   if (-not $env:GH_TOKEN -and (Test-Path $TokenPath)) {
       $env:GH_TOKEN = (Get-Content $TokenPath -Raw -Encoding UTF8).Trim()
   }
   gh release download v<version> --pattern '*_x64-setup.exe' --dir 'portable_test' --clobber --repo qiu-yuxiao/clash-mini
   ```
6. **Update Git TLS Backend (If TUN handshake fails, switch backend without disabling TLS verification)**:
   ```powershell
   git -c http.sslBackend=schannel push origin dev
   # or: git -c http.sslBackend=openssl push origin dev
   ```
   ```powershell
   git config --local http.sslBackend openssl
   # Restore after push:
   git config --local --unset http.sslBackend
   ```

---

## ⚙️ GitHub Release Workflow Specs (Workflow Architecture)

`release.yml` is the **only official release pipeline** for Clash Mini, triggered only when pushing a version tag `git push v<version>`.

### Job Dependency Chain (Four-Step Deadlock-Free Design)

```
validate → build → publish → update_dev
```

- `validate`: Quickly verifies tag source (restricted to dev branch), `verify.py`, and version consistency (~2 minutes).
- `build`: Runs `cargo test --lib --workspace`, compiles Tauri on Windows x64 in the cloud, packages setup.exe + portable.zip, uploads them as a Draft Release, and signs and uploads the `.sig` automatically (~25-30 minutes).
- `publish`: Extracts release notes from Changelog.md, generates and verifies `latest.json` against Draft Release assets, uploads `latest.json`, and atomically publishes the Draft Release (`draft=false`) (~1 minute).
- `update_dev`: Downloads `latest.json` from the published release, verifies consistency with `updater/app-update.json` and published release assets, and commits/pushes to `dev` (~1 minute).

> [!IMPORTANT]
> **`updater/app-update.json` follows a two-stage update contract:**
> - **Local bump (`scripts/bump_version.py`)**: Updates ONLY the 3 version files (`package.json`, `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml`) and never pre-writes `updater/app-update.json`.
> - **CI automation (`update_dev` job)**: Syncs `updater/app-update.json` directly from the published `latest.json` and pushes back to `dev` so legacy `<= v3.6.8` clients continue receiving updates.

### Release Assets (Since v1.3.8)

**Official release assets are limited to the following two items for Windows x64:**

- **[Required]** `Clash.Mini_<version>_x64-setup.exe` (NSIS installer, supports Tauri auto-update).
- **[Optional]** `Clash.Mini_<version>_x64_portable.zip` (Portable green version, `continue-on-error: true`).

**The following assets must not be released under any circumstances:**
- ❌ Linux builds (.deb / .rpm / .AppImage)
- ❌ macOS builds (.dmg)
- ❌ ARM Windows builds
- ❌ WebView2 fixed version

### Prohibitions

- Mixing conditionally skipped jobs as `needs` dependencies in `release.yml` is strictly forbidden.
- Including non-Windows platform artifact links in official Release release notes is strictly forbidden.

---

## 📦 Release Artifact Description (Since v1.3.8)

### `Clash.Mini_<version>_x64-setup.exe` (Primary Asset)

- NSIS installer, supports Tauri auto-updater.
- Users run the NSIS installer, and by default the program is installed per-machine in `C:\Program Files\Clash Mini\`.
- Auto-updates download the new `setup.exe` and run the installer automatically.

### `Clash.Mini_<version>_x64_portable.zip` (Optional Asset)

- Portable green version, ready to run after extraction.
- **Does not support auto-updates** (Tauri updater does not support ZIP on Windows).
- Provided only for users who do not want to install and prefer manual downloads.

---

## 🔐 Signature and Auto-Update Specs

### Private Key Management

- Private key file: `tauri-key` (stored outside the repository in `%APPDATA%\clash-mini-release\` or offline encrypted backup; strictly forbidden in the repo working directory or Git history).
- Public key file: `tauri-key.pub` (stored alongside offline key backup; content written in `tauri.conf.json`'s `updater.pubkey`).
- The CI automatically reads the two GitHub Secrets `TAURI_PRIVATE_KEY` and `TAURI_KEY_PASSWORD` to complete the signature during build.

### app-update.json Automated Maintenance

- The CI `update_dev` job automatically generates and commits this file after each successful build, requiring no manual actions.
- Ensure the `signature` field is identical to the content of the `.sig` file (guaranteed by CI).
- Ensure the `url` field points to the correct Release download link (guaranteed by CI).
- Ensure the `size` field matches the actual file size in bytes (guaranteed by CI).

---

## 📝 Release Checklist

Confirm before release:

- [ ] Local code is fully committed and pushed (`git log origin/dev..dev` has no output).
- [ ] `clash_mini_agreements.md` has registered the new features/modifications (staged alongside any `.ts`/`.tsx`/`.rs`/`tauri.conf.json` commit per `.husky/pre-commit`).
- [ ] `bug_list.md` has updated the Bug statuses (and has been committed separately).
- [ ] `Changelog.md` has added the release notes for this version (used by CI to auto-generate Release Notes).
- [ ] Version numbers are consistent across `package.json`, `tauri.conf.json`, and `Cargo.toml` (`verify.py` / `cargo make check-version-consistency`; `updater/app-update.json` is updated strictly by CI `update_dev`).
- [ ] CI build succeeded and the Release is published (not Draft).
- [ ] The `setup.exe` of this version exists in `portable_test/` and the file size is normal (automatically validated by `release.ps1`).
- [ ] `https://raw.githubusercontent.com/qiu-yuxiao/clash-mini/dev/updater/app-update.json` is accessible on GitHub.
- [ ] Older clients can receive auto-update notifications.
