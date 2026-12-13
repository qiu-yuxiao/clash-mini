# Clash Mini 待处理 Bug 跟踪列表 (Pending Bug Tracking List)

> [!IMPORTANT]
> **AI 协同开发与维护规范 (CRITICAL MAINTENANCE RULES)**:
> 1. **待验证/排查中 Bug 强制卡片化**：所有状态为 `排查中` 或 `代码已修正，待用户确认` 的条目必须在顶部「待验证与活动中 Bug 详情」区以结构化卡片登记，严禁在用户明确人工确认前提前归档入底部历史表。
> 2. **已确认历史条目索引**：历史已验收条目详见 [Changelog.md](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/Changelog.md) 与 Git 提交历史。

---

## 📌 待验证与活动中 Bug 详情 (Active & Pending Bugs)

### BUG-436 `show_in_folder` 路径兼容修复、SSRF 边界分级、Rust 依赖 CVE 修补与 CI 收敛

- **对应模块**：[cmd/app.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/cmd/app.rs)、[utils/network/ssrf.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/utils/network/ssrf.rs)、[utils/network/mod.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/utils/network/mod.rs)、[config/prfitem/remote.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/config/prfitem/remote.rs)、[utils/resolve/scheme.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/utils/resolve/scheme.rs)、[universal_parser/containers.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/utils/resolve/universal_parser/containers.rs)、[enhance/field.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/enhance/field.rs)、[core_updater/mod.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/core/core_updater/mod.rs)、[prebuild.mjs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/scripts/prebuild.mjs)、[Cargo.toml](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/Cargo.toml)、[deny.toml](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/deny.toml)、[verify.py](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/verify.py)、[.github/workflows/cargo-audit.yml](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/.github/workflows/cargo-audit.yml)
- **问题描述**：自查前序外部审核整改发现：① `show_in_folder` 使用 `std::fs::canonicalize` 在 Windows 上返回 `\\?\` 扩展前缀导致资源管理器定位兼容风险；② SSRF 防护一刀切阻断用户界面手动输入的私网/局域网自建订阅（如 `Sub-Store`/`subconverter`），且深链确认框缺少重入守卫；③ YAML 人工别名计数扫描易误伤正常订阅、远端订阅顶层白名单略窄；④ `prebuild.mjs` 中 `SimpleSC.dll` 压缩包缺少 SHA-256 锁定、Rust 传递依赖存在可升级修补的 CVE、部分 CI 工作流与文案正则冗余。
- **修复方案**：
  1. `cmd/app.rs` 切换 `dunce::canonicalize` 并补齐非 `\\?\` 回归单测；
  2. SSRF 拆分为 `Strict`/`AllowUserPrivate` 两档策略（UI 放行私网/环回自建服务，深链与公网重定向/DNS-Rebinding 严防，受控端口与云元数据全路径阻断），`scheme.rs` 增设 `SCHEME_CONFIRM_IN_FLIGHT` 原子防重入守卫；
  3. 移除脆弱别名计数改由 `serde_yaml_ng` 原生限制并收紧 `MAX_YAML_SIZE=20MB`，`SUBSCRIPTION_ALLOWED_TOP_KEYS` 扩充至 12 项；
  4. 锁定 `SimpleSC.dll` SHA-256、升级 `zip@9.4.1` 并执行受控 `cargo update` 修补 Rust CVE、收敛 CI 工作流并传入 `cargo-deny-action` `--locked` 参数、简化 `verify.py` 易碎正则并同步 `clash_mini_agreements.md`。
- **状态**：代码已修正，待用户确认

---

### BUG-435 TUN/服务模式内核热升级一致化、外部控制器 CORS 收敛、本地配置过滤分流与 CI/发布防线加固

- **对应模块**：[cmd/core_update.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/cmd/core_update.rs)、[core_updater/mod.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/core/core_updater/mod.rs)、[validate.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/core/validate.rs)、[config/clash.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/config/clash.rs)、[config/migrate.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/config/migrate.rs)、[enhance/field.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/enhance/field.rs)、[enhance/mod.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/enhance/mod.rs)、[use-core-update.ts](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/pages/_layout/hooks/use-core-update.ts)、[help-menu-button.tsx](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/pages/_layout/components/help-menu-button.tsx)、[core-update-dialog.tsx](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/pages/_layout/components/dialogs/core-update-dialog.tsx)、[release.ps1](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/scripts/release.ps1)、[prebuild.mjs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/scripts/prebuild.mjs)、[verify.py](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/verify.py)、[.husky/pre-commit](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/.husky/pre-commit)、[.github/workflows/](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/.github/workflows/rust-test.yml)
- **问题描述**：① `service.rs` 锁定服务模式仅使用内置内核，但 `core_updater` 仍向 `cores/` 写入热升级内核且 UI 提示成功，`validate.rs` 仍优先用 `cores/` 校验导致校核与运行核分裂；② `external-controller-cors` 默认开启 `allow-private-network: true` 并放行 3 个公网 WebUI 源；③ `enhance()` 对 `local` 本地配置无差别执行远端订阅顶层白名单，导致 `hosts` 等非高危键被静默剥离；④ CI 未跑 Rust 单测、`cross_check.yaml` 触发器被注释、Renovate patch 自动合并、`release.yml` 缺 `latest.json`/`app-update.json` 一致性断言；⑤ `release.ps1` 强依赖仓库根目录明文 `github_token.txt`、预检缺少文档与防漂移断言、`prebuild.mjs` 对 Geo 数据缺少格式/体积校验与离线缓存兜底。
- **修复方案**：
  1. 在 `core_updater` 与 `cmd/core_update.rs` 拦截 TUN/服务模式下的独立内核热升级，前端帮助菜单与内核更新弹窗联动禁用并提示随客户端更新，同时让 `validate.rs` 在 TUN/服务模式下统一使用内置内核；
  2. 在 `clash.rs` 模板与 `migrate.rs`（`clash.yaml` `v2→v3`）关闭 `allow-private-network` 并移除公网 WebUI `allow-origins`（按用户确认保留固定控制密钥 `adapted-by-qiu-yuxiao`）；
  3. 在 `enhance/field.rs` 与 `enhance/mod.rs` 区分 `remote`/`local` 来源：`remote` 维持严格白名单，`local` 仅剥离高危运行时键而保留 `hosts` 等非高危配置；
  4. 新增 `rust-test.yml`、`push: [dev]` 触发、恢复 `cross_check.yaml`、接入 `cargo deny check`、关闭 Renovate 自动合并、加固 `release.yml` 单测与清单一致性校验；
  5. 改造 `release.ps1` 与 `.husky/pre-commit`（凭据移出仓库并增设提交前凭据防泄露拦截）、完善 `prebuild.mjs` Geo 校验与离线兜底、统一修正文档协议数/F4 语义/SmartScreen 说明并在 `verify.py` 增加防漂移断言，同时按用户确认归档 `BUG-411`–`BUG-434`。
- **状态**：代码已修正，待用户确认

---

## 📌 已解决的历史 Bug 索引 (Resolved Historical Bugs)

历史已确认关闭条目（`BUG-057` ~ `BUG-434`）历史演进记录详见 [Changelog.md](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/Changelog.md) 与 Git 提交历史。

| 缺陷编号 | 对应版本基线 | 状态 |
| :--- | :---: | :---: |
| **BUG-434** | v3.7.3 | 代码已修正，已确认 |
| **BUG-433** | v3.7.3 | 代码已修正，已确认 |
| **BUG-432** | v3.7.3 | 代码已修正，已确认 |
| **BUG-431** | v3.7.3 | 代码已修正，已确认 |
| **BUG-430** | v3.7.2 | 代码已修正，已确认 |
| **BUG-429** | v3.7.1 | 代码已修正，已确认 |
| **BUG-428** | v3.7.0 | 代码已修正，已确认 |
| **BUG-427** | v3.7.0 | 代码已修正，已确认 |
| **BUG-426** | v3.6.9 | 代码已修正，已确认 |
| **BUG-425** | v3.6.8 | 代码已修正，已确认 |
| **BUG-424** | v3.6.7 | 代码已修正，已确认 |
| **BUG-423** | v3.6.6 | 代码已修正，已确认 |
| **BUG-422** | v3.6.5 | 代码已修正，已确认 |
| **BUG-421** | v3.6.5 | 代码已修正，已确认 |
| **BUG-420** | v3.6.5 | 代码已修正，已确认 |
| **BUG-419** | v3.6.4 | 代码已修正，已确认 |
| **BUG-418** | v3.6.3 | 代码已修正，已确认 |
| **BUG-417** | v3.6.2 | 代码已修正，已确认 |
| **BUG-416** | v3.6.1 | 代码已修正，已确认 |
| **BUG-415** | v3.6.1 | 代码已修正，已确认 |
| **BUG-414** | v3.6.0 | 代码已修正，已确认 |
| **BUG-413** | v3.6.0 | 代码已修正，已确认 |
| **BUG-412** | v3.6.0 | 代码已修正，已确认 |
| **BUG-411** | v3.6.0 | 代码已修正，已确认 |
| **BUG-410** | v3.5.9 | 代码已修正，已确认 |
| **BUG-409** | v3.5.8 | 代码已修正，已确认 |
| **BUG-408** | v3.5.8 | 代码已修正，已确认 |
| **BUG-407** | v3.5.8 | 代码已修正，已确认 |
| **BUG-406** | v3.5.8 | 代码已修正，已确认 |
| **BUG-405** | v3.5.7 | 代码已修正，已确认 |
| **BUG-404** | v3.5.7 | 代码已修正，已确认 |
| **BUG-403** | v3.5.6 | 代码已修正，已确认 |
| **BUG-402** | v3.5.6 | 代码已修正，已确认 |
| **BUG-401** | v3.5.6 | 代码已修正，已确认 |
| **BUG-400** | v3.5.6 | 代码已修正，已确认 |
| **BUG-399** | v3.5.6 | 代码已修正，已确认 |
| **BUG-398** | v3.5.5 | 代码已修正，已确认 |
| **BUG-397** | v3.5.4 | 代码已修正，已确认 |
| **BUG-396** | v3.5.3 | 代码已修正，已确认 |
| **BUG-395** | v3.5.2 | 代码已修正，已确认 |
| **BUG-394** | v3.5.2 | 代码已修正，已确认 |
| **BUG-393** | v3.5.1 | 代码已修正，已确认 |
| **BUG-392** | v3.5.1 | 代码已修正，已确认 |
| **BUG-391** | v3.5.0 | 代码已修正，已确认 |
| **BUG-390** | v3.5.0 | 代码已修正，已确认 |
| **BUG-389** | v3.5.0 | 代码已修正，已确认 |
| **BUG-388** | v3.5.0 | 代码已修正，已确认 |
| **BUG-387** | v3.4.2 | 代码已修正，已确认 |
| **BUG-386** | v3.4.2 | 代码已修正，已确认 |
| **BUG-385** | v3.4.2 | 代码已修正，已确认 |
| **BUG-384** | v3.4.2 | 代码已修正，已确认 |
| **BUG-383** | v3.4.1 | 代码已修正，已确认 |
| **BUG-382** | v3.4.0 | 代码已修正，已确认 |
| **BUG-381** | v3.4.0 | 代码已修正，已确认 |
| **BUG-380** | v3.4.0 | 代码已修正，已确认 |
| **BUG-379** | v3.4.0 | 代码已修正，已确认 |
| **BUG-378** | v3.3.4 | 文档已修正（废弃草案已物理移除），已确认 |
| **BUG-377** | v3.3.4 | 代码已修正，已确认 |
| **BUG-376** | v3.3.4 | 代码已修正，已确认 |
| **BUG-375** | v3.3.4 | 代码已修正，已确认 |
| **BUG-374** | v3.3.4 | 代码已修正，已确认 |
| **BUG-373** | v3.3.4 | 代码已修正，已确认 |
| **BUG-372** | v3.3.4 | 代码已修正，已确认 |
| **BUG-371** | v3.3.3 | 代码已修正，已确认 |
| **BUG-370** | v3.3.3 | 代码已修正，已确认 |
| **BUG-369** | v3.3.3 | 代码已修正，已确认 |
| **BUG-368** | v3.3.2 | ②④现行生效，①已由 BUG-377 收口，③清连接已停用移除，已确认 |
| **BUG-367** | v3.3.0 | 代码已修正，已确认 |
| **BUG-366** | v3.3.0 | 代码已修正，已确认 |
| **BUG-365** | v3.2.9 | 看门狗与 Session-0 拉起已于 v3.3.3 废止移除（仅留 WER/CrashDumps 取证），已确认 |
| **BUG-364** | v3.2.8 | 代码已修正，已确认 |
| **BUG-363** | v3.2.7 | 看门狗与哨兵窗已于 v3.3.3 废止移除（仅留安装清理与白名单指引），已确认 |
| **BUG-362** | v3.2.6 | 代码已修正，已确认 |
| **BUG-361** | v3.2.6 | 代码已修正，已确认 |
| **BUG-360** | v3.2.6 | 代码已修正，已确认 |
| **BUG-359** | v3.2.6 | 代码已修正，已确认 |
| **BUG-358** | v3.2.6 | 代码已修正，已确认 |
| **BUG-357** | v3.2.6 | 代码已修正，已确认 |
| **BUG-356** | v3.2.6 | 代码已修正，已确认 |
| **BUG-355** | v3.2.6 | 代码已修正，已确认 |
| **BUG-354** | v3.2.6 | 代码已修正，已确认 |
| **BUG-353** | v3.2.6 | 代码已修正，已确认 |
| **BUG-352** | v3.2.6 | 代码已修正，已确认（与 BUG-328 同源归档） |
| **BUG-351** | v3.2.6 | 代码已修正，已确认（与 BUG-329/BUG-330 同源归档） |
| **BUG-350** | v3.2.6 | 代码已修正，已确认（与 BUG-332 同源归档） |
| **BUG-349** | v3.2.6 | 代码已修正，已确认（与 BUG-322 同源归档） |
| **BUG-348** | v3.2.6 | 代码已修正，已确认（与 BUG-320 同源归档） |
| **BUG-347** | v3.2.6 | 代码已修正，已确认 |
| **BUG-346** | v3.2.6 | 代码已修正，已确认（与 BUG-319 同源归档） |
| **BUG-345** | v3.2.6 | 代码已修正，已确认（与 BUG-317 同源归档） |
| **BUG-344** | v3.2.6 | 直测已回退并收口加固，已确认 |
| **BUG-343** | v3.2.6 | 代码已修正，已确认 |
| **BUG-342** | v3.2.6 | 代码已修正，已确认 |
| **BUG-341** | v3.2.6 | 代码已修正，已确认 |
| **BUG-340** | v3.2.6 | 代码已修正，已确认 |
| **BUG-339** | v3.2.6 | 代码已修正，已确认 |
| **BUG-338** | v3.2.6 | 代码已修正，已确认 |
| **BUG-337** | v3.2.6 | 代码已修正，已确认 |
| **BUG-336** | v3.2.6 | 代码已修正，已确认 |
| **BUG-335** | v3.2.6 | 代码已修正，已确认 |
| **BUG-334** | v3.2.6 | 代码已修正，已确认 |
| **BUG-333** | v3.2.6 | copy_clash_env 零调用死命令已移除（10801 默认端口现行生效），已确认 |
| **BUG-332** | v3.2.6 | 代码已修正，已确认 |
| **BUG-331** | v3.2.6 | 代码已修正，已确认 |
| **BUG-330** | v3.2.6 | 代码已修正，已确认 |
| **BUG-329** | v3.2.6 | 代码已修正，已确认 |
| **BUG-328** | v3.2.6 | 代码已修正，已确认 |
| **BUG-327** | v3.2.6 | 代码已修正，已确认 |
| **BUG-326** | v3.2.6 | 代码已修正，已确认 |
| **BUG-325** | v3.2.6 | 代码已修正，已确认 |
| **BUG-324** | v3.2.6 | 代码已修正，已确认 |
| **BUG-323** | v3.2.6 | 代码已修正，已确认 |
| **BUG-322** | v3.2.6 | 代码已修正，已确认 |
| **BUG-321** | v3.2.6 | 代码已修正，已确认 |
| **BUG-320** | v3.2.6 | 代码已修正，已确认 |
| **BUG-319** | v3.2.6 | 代码已修正，已确认 |
| **BUG-318** | v3.2.6 | 代码已修正，已确认 |
| **BUG-317** | v3.2.6 | 代码已修正，已确认 |
| **BUG-316** | v3.2.5 | 代码已修正，已确认 |
| **BUG-315** | v3.2.4 | 代码已修正，已确认 |
| **BUG-314** | v3.2.3 | 代码已修正，已确认 |
| **BUG-312** | v3.2.2 | 代码已修正，已确认 |
| **BUG-311** | v3.2.1 | 代码已修正，已确认 |
