# Clash Mini 待处理 Bug 跟踪列表 (Pending Bug Tracking List)

> [!IMPORTANT]
> **AI 协同开发与维护规范 (CRITICAL MAINTENANCE RULES)**:
> 1. **待验证/排查中 Bug 强制卡片化**：所有状态为 `排查中` 或 `代码已修正，待用户确认` 的条目必须在顶部「待验证与活动中 Bug 详情」区以结构化卡片登记，严禁在用户明确人工确认前提前归档入底部历史表。
> 2. **已确认历史条目索引**：历史已验收条目详见 [Changelog.md](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/Changelog.md) 与 Git 提交历史。

---

## 📌 待验证与活动中 Bug 详情 (Active & Pending Bugs)

### BUG-434 构建供应链安全、版本真源一致、CI 加固与 `show_in_folder` 目录边界收敛

- **对应模块**：[prebuild.mjs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/scripts/prebuild.mjs)、[bump_version.py](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/scripts/bump_version.py)、[verify.py](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/verify.py)、[Makefile.toml](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/Makefile.toml)、[release.ps1](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/scripts/release.ps1)、[pre-commit](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/.husky/pre-commit)、[lib.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/lib.rs)、[cmd/app.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/cmd/app.rs)、[window-resizing.ts](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/utils/window-resizing.ts)、[app-data-provider.tsx](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/providers/app-data-provider.tsx)
- **问题描述**：① `prebuild.mjs` 下载 `mihomo`/`clash-verge-service-ipc`/`enableLoopback.exe` 缺少 SHA-256 校验与版本锁定，且工作区残留非自由字体 `SF-Pro.ttf`；② `bump_version.py`/`release.ps1` 预写 `app-update.json` 且含 `--no-verify`/`http.sslVerify false`，`Makefile.toml` 在 `lint-staged` 前执行 `git add`；③ `lib.rs` 全局放行 `collapsible_if`/`cognitive_complexity`；④ `cmd/app.rs` `show_in_folder` 未限定应用目录边界，文档/英文指导与源码/测试仍存少量过时表述、死代码与双重力转型（`as unknown as`）。
- **修复方案**：
  1. [prebuild.mjs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/scripts/prebuild.mjs) 锁定 `v1.19.33`/`v2.3.3` 与官方 SHA-256 摘要，删除 `src-tauri/assets/fonts/SF-Pro.ttf` 并在 [verify.py](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/verify.py) 纳入 3 文件版本一致与字体禁入校验；
  2. 移除 [bump_version.py](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/scripts/bump_version.py) 预写 `app-update.json`，清理 [release.ps1](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/scripts/release.ps1) 与 [.husky/pre-commit](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/.husky/pre-commit) 的 `--no-verify` 和 `http.sslVerify false`，加固 GitHub Actions 工作流权限与冻结依赖安装；
  3. 移除 [lib.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/lib.rs) 全局 clippy 豁免并全量收敛 `collapsible_if`/定向注释函数级 `cognitive_complexity`；
  4. 为 [cmd/app.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/cmd/app.rs) `show_in_folder` 增加 `app_home_dir`/`app_logs_dir`/`app_resources_dir` canonicalize 边界校验与单测，消除前端非测试代码全部 `as unknown as` 强转、补充语义键盘 a11y 与 `pagehide` 监听，同步中英文用户指南与防误杀说明。
- **状态**：代码已修正，待用户确认

### BUG-433 前端配置写路径防误清空、全局串行队列竞态修复与端口校验统一

- **对应模块**：[cmd/profile.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/cmd/profile.rs)、[quick-routing.ts](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/utils/quick-routing.ts)、[async-queue.ts](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/utils/async-queue.ts)、[use-verge.ts](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/hooks/use-verge.ts)、[use-clash.ts](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/hooks/use-clash.ts)、[use-profiles.ts](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/hooks/use-profiles.ts)、[use-minimal-settings.ts](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/pages/_layout/hooks/use-minimal-settings.ts)、[use-profile-actions.ts](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/pages/_layout/hooks/use-profile-actions.ts)、[first-run-guide-dialog](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/pages/_layout/components/first-run-guide-dialog/index.tsx)
- **问题描述**：① `quick-routing.ts::loadMergeObject` 把 IPC 超时/异常等同于 `Merge.yaml` 缺失而初始化为空 `{}`，后续写回会清空用户现有分流规则，且 `saveProfileFile` 返回 `false` 时误调 `enhanceProfiles()` 并弹出成功提示；② `use-verge`/`use-clash`/`use-profiles` 使用按 hook 实例隔离的 `useLockFn`，多组件并发修改仍可乱序覆盖，端口下界校验与错误提示（1 vs 1000）前后端不一致；③ 新手引导写系统代理未 await、`handleSelectProfile` 失败分支仍弹成功提示、部分选点/断连失败仅 `console.error` 无用户反馈。
- **修复方案**：
  1. [cmd/profile.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/cmd/profile.rs) 对 `ErrorKind::NotFound` 返回显式 `PROFILE_FILE_NOT_FOUND`，[quick-routing.ts](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/utils/quick-routing.ts) 仅在该错误下初始化空对象、其余异常向上抛出，四条写路径在 `applied === false` 时直接中止并补齐单测；
  2. 新增 [async-queue.ts](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/utils/async-queue.ts)，三大配置 hook 全部改为模块级 `createSerialQueue()` 串行排队，端口范围统一 `1000–65535`（同步更新 13 语种 `invalidPort` 文案）且串行保存；
  3. 补齐新手引导 `await patchVerge`、`handleSelectProfile` 失败早退与多处选点/断连失败 `showNotice.error` 及全局 `frontendLog`。
- **状态**：代码已修正，待用户确认

### BUG-432 默认开启客户端自动检查更新、配置迁移 v3→v4 与启动失败残留代理自愈

- **对应模块**：[verge.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/config/verge.rs)、[migrate.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/config/migrate.rs)、[client-update.ts](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/utils/client-update.ts)、[use-client-update.ts](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/pages/_layout/hooks/use-client-update.ts)、[help-menu-button.tsx](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/pages/_layout/components/help-menu-button.tsx)、[resolve/mod.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/utils/resolve/mod.rs)
- **问题描述**：① `IVerge::template()` 默认 `auto_check_update: Some(false)` 且前端无启动自动检查调度与开关 UI，存量用户无法收到安全与缺陷更新提示；② 启动期核心启动失败跳过 `init_system_proxy()` 后，若上次异常退出在 OS 遗留了指向本程序自身失效端口的 HTTP/PAC 代理，用户会持续断网。
- **修复方案**：
  1. [verge.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/config/verge.rs) 默认开启 `auto_check_update: Some(true)`，[migrate.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/config/migrate.rs) 升级至 `v4` 完成 `v3→v4` 存量迁移，前端延迟 15 秒静默检查 + 24 小时节流 + 已忽略版本记忆，并在「? 帮助菜单」提供开关（升级至 v4 后手动关闭不再强改）；
  2. [resolve/mod.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/utils/resolve/mod.rs) 在内核 `NotRunning` 启动分支探测 OS 系统代理/PAC，仅当确认指向本程序自身失效 Mixed/PAC 端口时调用 `reset_sysproxy()` 安全清理，避免误伤第三方企业代理。
- **状态**：代码已修正，待用户确认

### BUG-431 P0/P1 安全边界全面加固（单实例控制面、深链确认、订阅沙箱与服务提权路径收紧）

- **对应模块**：[server.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/utils/server.rs)、[scheme.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/utils/resolve/scheme.rs)、[enhance/field.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/enhance/field.rs)、[agreements.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/enhance/agreements.rs)、[service.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/core/service.rs)、[pe_verify.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/core/core_updater/pe_verify.rs)、[core_updater](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/core/core_updater/mod.rs)、[containers.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/utils/resolve/universal_parser/containers.rs)、[help-menu-button.tsx](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/pages/_layout/components/help-menu-button.tsx)、[tauri.conf.json](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/tauri.conf.json)、[profiles.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/config/profiles.rs)
- **问题描述**：全面排查识别并修补以下高危缺陷：① 单实例端口 `33335` 支持任意本机/浏览器 `GET` 跨站拉起深链或 `/commands/pac` Host 漂移，且 `clash://` 深链未确认直接导入；② 外部订阅未做顶层白名单与 provider 文件类型/路径沙箱，且 `mode: script` 与 `authentication` 等运行期键可绕过防护；③ 服务模式启动未锁定核心二进制至应用安装目录且 `pe_verify` 未拒符号链接/重解析点；④ 内核升级 IPC 接受外部传入下载 URL/摘要；⑤ `startup_script`/`danger_accept_invalid_certs` 存在持久化面、YAML 别名无预算上限、帮助菜单调用受 CSP/capability 阻断的 `shell:open` 且启用了不必要的 `assetProtocol`。
- **修复方案**：
  1. [server.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/utils/server.rs) 改 `/commands/scheme`、`/commands/visible` 为 `POST` + `Host`/`X-Clash-Mini-IPC`/反跨站请求头校验，[scheme.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/utils/resolve/scheme.rs) 增加多语种 Win32 原生置顶确认窗；
  2. [enhance](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/enhance/field.rs) 实施外部订阅顶层键白名单、封堵 `type: file` provider 并锁死路径沙箱，剥离高危运行期键并强制降级 `mode: script`；[containers.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/utils/resolve/universal_parser/containers.rs) 增加 `MAX_YAML_ALIAS_REFS = 2000` 展开预算限制；
  3. [service.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/core/service.rs) 仅使用与 `current_exe()` 同目录核心二进制，[pe_verify.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/core/core_updater/pe_verify.rs) 拦截重解析点；[core_updater](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/core/core_updater/mod.rs) 使用 30m 服务端缓存与 `expected_tag` 校验；
  4. 阻止 `startup_script` 与 `danger_accept_invalid_certs` 持久化，禁用 `assetProtocol` 与 `shell:allow-open`，将帮助菜单链接迁移至 `openWebUrl`/`showInFolder` 并补充安全测试。
- **状态**：代码已修正，待用户确认

### BUG-430 冷启动 `Platform` 状态竞态 Panic 叠加 NSIS 升级误删自启注册表导致重启不自启及同类启动/退出竞态

- **对应模块**：[lib.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/lib.rs)、[sysinfo.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/utils/sysinfo.rs)、[resolve/mod.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/utils/resolve/mod.rs)、[server.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/utils/server.rs)、[init.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/utils/init.rs)、[autostart.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/core/autostart.rs)、[installer.nsi](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/packages/windows/installer.nsi)
- **问题描述**：① [lib.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/lib.rs) `.setup(...)` 中 `init_platform(app)` 晚于 `resolve_setup_async()` 调用，后台异步线程比主线程更早进入 `Config::init_config()` 调用 `app.state::<RwLock<Platform>>()` 触发 panic，整条异步初始化链路中断（跳过 `autostart::reconcile_on_startup()`、`init_core_manager()`、`init_timer()`、`start_background_monitor()` 与 `resolve_done()`）；② [installer.nsi](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/packages/windows/installer.nsi) 的 `Section Install` 与 `Section Uninstall` 残留早期迁移清理代码，无条件删除当前有效的 `HKCU\...\Run\Clash Mini`，两者叠加导致升级后首次启动踩中竞态即丢失开机自启；③ 同源排查发现：`PageLeaveReinstall` 手动升级/降级选择「安装前先卸载」时未向旧卸载器传 `/UPDATE`；`LegacyUninstallLoop` 中 `StrCmp` 相对跳转偏移错误导致旧卸载键清理永远不可达；`/commands/visible` 未等待 `resolve_done()` 与检查 `is_exiting()`，`resolve_setup_async` 缺少 `defer` 释放 `resolve_done()` 且吞掉 `core_init` `JoinError`；`RunEvent::Exit` 未置 `is_exiting` 导致系统关机会话关闭期间后台触发 `tao` `cannot move state from Destroyed` panic；`delete_log()` 未判 `logs/service` 目录是否存在即直接 `read_dir`。
- **修复方案**：
  1. 调整 [lib.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/lib.rs) `.setup(...)` 顺序，在 `setup_autostart(app)` 后立即同步执行 `init_platform(app)` 与 `resolve::init_signal()`，严格先于 `setup_deep_links`/`resolve_setup_sync`/`resolve_setup_async`；在 `RunEvent::Exit` 首行调用 `Handle::global().set_is_exiting()`；
  2. 将 [sysinfo.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/utils/sysinfo.rs) `set_app_core_mode`/`is_current_app_handle_admin` 改为 `try_state::<RwLock<Platform>>()` 非 panic 兜底并补充初始化顺序回归单测；
  3. 在 [resolve/mod.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/utils/resolve/mod.rs) 为 `resolve_setup_async` 增加 `scopeguard::defer! { resolve_done(); }` 与 `core_init` `JoinError` 日志并补幂等单测；在 [server.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/utils/server.rs) `/commands/visible` 增加 `is_exiting()` 与有界 `wait_for_resolve_done()` 等待；在 [init.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/utils/init.rs) `delete_log()` 对 `logs/service` 判存在后再读取；
  4. 清理 [installer.nsi](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/packages/windows/installer.nsi) `Section Install`/`Section Uninstall` 中无条件删除 `HKCU "$R1" "Clash Mini"` 的逻辑，修正 `PageLeaveReinstall`（`$R0 <> 0` 传 `/UPDATE`）与 `LegacyUninstallLoop` `${If}/${OrIf}` 判等，并在 [autostart.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/core/autostart.rs) 补充 NSIS 防回归单测。
- **状态**：代码已修正，待用户确认

### BUG-429 订阅导入落盘吞错、SSRF/Provider 边界补全、日志错误透传与前后端假节点判定分叉

- **对应模块**：[profiles.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/config/profiles.rs)、[cmd/profile.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/cmd/profile.rs)、[scheme.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/utils/resolve/scheme.rs)、[ssrf.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/utils/network/ssrf.rs)、[cmd/proxy.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/cmd/proxy.rs)、[cmd/clash.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/cmd/clash.rs)、[use-log-data.ts](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/hooks/use-log-data.ts)、[filter.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/utils/node/filter.rs)、[node.ts](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/utils/node.ts)、[mihomo-api.ts](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/services/mihomo-api.ts)、[use-clash.ts](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/hooks/use-clash.ts)、[cmds.ts](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/services/cmds.ts)、[fe-be-parity.json](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/tests/contracts/fe-be-parity.json)
- **问题描述**：① 订阅与深链导入在 `profiles_append_item_safe` 成功后若 `profiles.yaml` 写盘失败仅记日志不报错，导致重启丢失配置的“幽灵订阅”；② SSRF IP 黑名单缺少 `0.0.0.0/8`、CGNAT `100.64.0.0/10`、`240.0.0.0/4`、组播/广播与 `fec0::/10`，且 `get_proxy_addr` 读取 `proxy-providers.*.path` 前未校验 canonicalize 路径边界；③ `get_clash_logs` 使用 `unwrap_or_default()` 吞错，且前端切点清旧连接 `closeStaleProxyConnections` 无并发上限、端口错误提示写为 `65536`、`showInFolder` 缺少 IPC 超时包装；④ `is_dummy_node("")` 在后端未拦截空名称/纯空白节点，与前端 `isDummyNode` 判定分叉，且前/后端双源逻辑缺少共享契约互测；⑤ 仓库仍残留 `chain_logs`/`ScriptSyntax`/`ScriptMissingMain`/不可达分支等死代码及重复复位/服务操作片段，部分子 crate 未继承 workspace lint。
- **修复方案**：
  1. 在 [profiles.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/config/profiles.rs) 新增原子事务方法 `profiles_append_and_save_item_safe`（同一 `with_data_modify` 内完成追加与落盘，落盘失败则不提交内存状态并向上报错），同步接入 `import_profile` 与 `scheme.rs::import_subscription`；
  2. 在 [ssrf.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/utils/network/ssrf.rs) 补齐上述保留/CGNAT/组播网段拦截并显式豁免 TUN Fake-IP（`198.18.0.0/16` 与 `2001:2::/64`），[cmd/proxy.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/cmd/proxy.rs) 校验 provider 路径 canonicalize 后归属 `app_dir`；
  3. [cmd/clash.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/cmd/clash.rs) 改为 `stringify_err()` 透传日志读取错误，[use-log-data.ts](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/hooks/use-log-data.ts) `onConnected` 增加 `try/catch` 防止阻断 WebSocket 实时日志监听；`closeStaleProxyConnections` 复用 `closeConnectionsByIds` 限制 16 并发，修正端口提示 `65535` 并为 `showInFolder` 补 `withIpcTimeout`；
  4. 新增共享契约夹具 [fe-be-parity.json](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/tests/contracts/fe-be-parity.json) 与前/后端互测用例，统一空名称/纯空白节点的 `is_dummy_node` 拦截；
  5. 抽取 `daemon.rs::reset_failover_tracking` 与 `service.rs::execute_service_action`，清理 `chain_logs`/`ScriptSyntax`/`ScriptMissingMain`/`notice-service.ts` 等死代码，补齐 `clash-verge-draft`/`clash-verge-logging` 的 workspace lint 继承并收紧 `Draft::with_data_modify` 锁作用域，移除 `lib.rs` 中 `clippy::bool_assert_comparison` 全局豁免。
- **状态**：代码已修正，待用户确认

### BUG-428 正式版 `tauri-plugin-devtools` 激活 `tauri/tracing` 触发轻量唤醒期 UI 主线程 AB-BA 死锁

- **对应模块**：[Cargo.toml](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/Cargo.toml)、[notification.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/core/notification.rs)、[core_updater/mod.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/core/core_updater/mod.rs)、[commands.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/crates/tauri-plugin-mihomo/src/commands.rs)、[lib.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/lib.rs)、[app.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/cmd/app.rs)、[proxy.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/cmd/proxy.rs)
- **问题描述**：[Cargo.toml](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/Cargo.toml) 无条件依赖 `tauri-plugin-devtools = "2.1.0"`，通过 Cargo feature unification 为正式 Release 构建意外激活了 `tauri/tracing` 与 `tauri-runtime-wry/tracing`，导致 `Webview::eval_script` 从异步投递退化为同步阻塞等待主线程消息回包；当后台线程在轻量唤醒重建窗口瞬间调用 `window.emit(...)` 持有 `WebviewManager.webviews` 互斥锁等待主线程执行 `EvaluateScript`，而 UI 主线程同时处理 `WindowEvent` 并尝试获取同一 `webviews` 锁时，双方形成 AB-BA 死锁，界面与托盘完全卡死无响应（`mini-mihomo` 数据面仍存活）。
- **修复方案**：
  1. 在 [Cargo.toml](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/Cargo.toml) 将 `tauri-plugin-devtools` 设为 `optional = true` 并严格收敛于 `tauri-dev = ["dep:tauri-plugin-devtools"]` 特性门控，彻底消除默认/Release 构建中的 `tauri/tracing` 特性泄漏，并在 [notification.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/core/notification.rs) 补充清单防回归单测；
  2. 将 [notification.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/core/notification.rs)（`NotificationSystem::send_event`）、[core_updater/mod.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/core/core_updater/mod.rs)（`emit_core_upgrade_progress`）与 [commands.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/crates/tauri-plugin-mihomo/src/commands.rs)（`emit_on_main_thread`）全部后端事件派发统一收口到 `run_on_main_thread` 执行，消除跨线程持 `webviews_lock` 竞态；
  3. 清理 [lib.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/lib.rs) `.on_window_event` 回调中冗余的 `window.get_webview_window` 查询，直接复用 `&tauri::Window` 避免无谓锁争用；
  4. 将 [app.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/cmd/app.rs)（`show_in_folder`/`open_antivirus_guide`/`open_web_url`/`get_auto_launch_status`）与 [proxy.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/cmd/proxy.rs)（`get_confirmed_fake_proxy_names`）等含 Shell/注册表/磁盘/锁读取的同步 Tauri 命令改为 `async fn` + `spawn_blocking`，防止阻塞 UI 主线程消息循环。
- **状态**：代码已修正，待用户确认

### BUG-427 路径控制「断开全部」按钮在输入过滤关键词时仍无差别断开内核全部活跃连接

- **对应模块**：[connections-panel.tsx](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/pages/_layout/components/connections-panel.tsx)、[path-control.ts](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/utils/path-control.ts)、[search-matcher.ts](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/utils/search-matcher.ts)、[mihomo-api.ts](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/services/mihomo-api.ts)、`src/locales/*/settings.json`
- **问题描述**：路径控制搜索框旁的操作按钮固定显示「断开全部」并无条件调用 `closeAllConnectionsWithTimeout()`（即 Mihomo `DELETE /connections`），即使用户已通过关键词筛选出了特定目标连接列表，点击后仍会连带断开所有未匹配的直连与代理活跃连接。
- **修复方案**：
  1. 在 [search-matcher.ts](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/utils/search-matcher.ts) 新增 `hasActiveFilterClauses`，精确判断搜索框是否包含有效正/负过滤条件（空白与 `-`/`!`/`|` 等孤立操作符视同无过滤）；在 [path-control.ts](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/utils/path-control.ts) 新增 `collectMatchingActiveConnectionIds` 复用 `matchesPathControlSearch` 提取去重后的真实活跃连接 ID（排除合成行与已关闭行）；
  2. 在 [mihomo-api.ts](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/services/mihomo-api.ts) 新增 `closeConnectionsByIds`（并发上限 16、逐 ID 容错隔离），并在 [connections-panel.tsx](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/pages/_layout/components/connections-panel.tsx) 动态切换按钮文案、Tooltip 与动作（无过滤时「断开全部」全断，有过滤时「断开匹配」拉取实时快照后仅断命中连接，无匹配活跃流时自动禁用，并补齐 13 语种文案与单测）。
- **状态**：代码已修正，待用户确认

### BUG-426 自动更新端点直连 `dev` 分支导致 CI 编译期间客户端提前提示新版且下载失败

- **对应模块**：[tauri.conf.json](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/tauri.conf.json)、[.github/workflows/release.yml](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/.github/workflows/release.yml)
- **问题描述**：客户端 `plugins.updater.endpoints` 原指向 `raw.githubusercontent.com/.../dev/updater/app-update.json`；而 `release.ps1` 在触发 CI 前即执行 `bump_version.py` 并提交 `updater/app-update.json` 至 `origin/dev`，且原 CI 在 `publish` 公开 Draft Release 之前就向 `origin/dev` 回写新清单，导致在约 20–25 分钟云端编译期间及发布尾部切换窗口内，已安装客户端会提前弹出新版本提示，点击更新则因安装包尚未公开（404）或签名尚未更新而失败。
- **修复方案**：
  1. 在不破坏 `dev` 四处版本号一致性检查的前提下，将 [tauri.conf.json](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/tauri.conf.json) 更新端点切换至官方正式版直链 `https://github.com/qiu-yuxiao/clash-mini/releases/latest/download/latest.json`，利用 GitHub Release `Draft → Published` 状态机天然隔离未完成构建；
  2. 调整 [release.yml](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/.github/workflows/release.yml) 后两阶段顺序为 `publish` → `update_dev`：`publish` 先整理/去重 Draft Release 并生成 `latest.json` 上传至 Draft，随后原子切换 `draft=false` 对外公开（`latest.json` 与安装包同时可达）；`update_dev` 在发布后拉取 `latest.json` 同步写回 `origin/dev::updater/app-update.json`，保障存量 `<= v3.6.8` 客户端平滑升级。
- **状态**：代码已修正，待用户确认

### BUG-425 订阅容器格式覆盖不全、URI 分享链接字段缺失及链式代理/Provider 规范化盲区

- **对应模块**：[universal_parser/mod.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/utils/resolve/universal_parser/mod.rs)、[containers.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/utils/resolve/universal_parser/containers.rs)、[uri_classic.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/utils/resolve/universal_parser/uri_classic.rs)、[uri_modern.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/utils/resolve/universal_parser/uri_modern.rs)、[prfitem/remote.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/config/prfitem/remote.rs)、[prfitem/mod.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/config/prfitem/mod.rs)、[scheme.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/utils/resolve/scheme.rs)、[enhance/agreements.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/enhance/agreements.rs)、[enhance/mod.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/enhance/mod.rs)、[node.ts](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/utils/node.ts)、[use-profile-actions.ts](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/pages/_layout/hooks/use-profile-actions.ts)
- **问题描述**：① `universal_parser` 仅识别 11 个精确小写 URI 前缀，漏掉高频 `hy2://` 短别名、`ssr://` 与 `wg://`；`hysteria2://` 缺失 `mport`/`ports`、`hop-interval`、`pinSHA256`、`alpn`、`up`/`down`、`allowInsecure`；`vless://` 的 `grpc` 错误读取 `path` 而非标准 `serviceName` 且缺失 `xhttp`/`splithttp`/`httpupgrade`/`h2`/`http`/`allowInsecure`/`encryption`；`trojan://` 缺失 `ws`/`grpc`/`httpupgrade`/`reality`/`alpn`/`fp`；`ss://` 丢弃 SIP002 `plugin=` 与 `uot`；`vmess://` 仅支持 Base64-JSON 且缺失 `scy`/`alpn`/`fp`/`httpupgrade`/`h2`/`http`/`xhttp`，不支持 Shadowrocket/AEAD URI；`wireguard://` `allowed-ips` 未对双栈节点补齐 `::/0`；② `parse_subscription_content` 不支持 sing-box JSON（`outbounds`）与 SIP008 JSON（`servers`），且 `from_url_direct` 与前端 `isSupportedSubscriptionOrNodeInput` 拒绝直接粘贴 Clash YAML、Base64 订阅内容及 `clash://`/`clash-mini://` 深链；③ `get_merged_proxies` 重命名节点后未同步改写 `dialer-proxy`，多订阅 `proxy-providers` 未聚合且 `proxy:` 指向已裁剪原策略组时导致配置校验失败。
- **修复方案**：
  1. 将 `universal_parser` 拆分为 `mod.rs` / `uri_classic.rs` / `uri_modern.rs` / `containers.rs` / `tests.rs`：新增 sing-box JSON（含 1.11+ `endpoints`、`server_ports` 推导端口、`utls.enabled: false` 与 `detour` 非法引用剔除）与 SIP008 JSON 容器解析与统一 `parse_subscription_payload`，补全 14 种大小写无关 URI 前缀（拒绝空主机、支持 Hysteria2 authority 端口跳跃及各字段百分号解码）及上述全部协议参数映射；
  2. 在 `scheme.rs`、`prfitem/remote.rs`、`prfitem/mod.rs` 接入单行深链拆包（严格隔离多行文本防 `Url::parse` 拼坏）、统一 `parse_subscription_payload` 粘贴导入（首次与合并落盘统一仅收口 `proxies`/`proxy-providers` 防止污染顶层键），并在 `src/utils/node.ts`、`use-profile-actions.ts` 同步升级前后端一致的入口门控与 URL 归一化激活定位；
  3. 在 `enhance/agreements.rs` 与 `enhance/mod.rs` 收口 `merge_profiles_proxies_and_providers`，同步完成 `dialer-proxy` 与 `proxy-providers.*.proxy` 节点引用改名映射、跨订阅 `proxy-providers` 聚合与重名缓存 `path` 隔离，并在 `normalize_proxy_providers` 清理悬空原策略组引用，全面补齐前后端单测。
- **状态**：代码已修正，待用户确认

### BUG-424 路径控制与日志页搜索框提示支持与/或/排除语法但实际仅执行单串字面包含匹配

- **对应模块**：[search-matcher.ts](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/utils/search-matcher.ts)、[node.ts](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/utils/node.ts)、[path-control.ts](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/utils/path-control.ts)、[log-item.tsx](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/components/log/log-item.tsx)、[search-matcher.test.ts](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/utils/search-matcher.test.ts)、[path-control.test.ts](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/utils/path-control.test.ts)
- **问题描述**：[BaseSearchBox](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/components/base/base-search-box.tsx) 默认占位符 `shared.placeholders.filter` 提示支持「空格与 / `|` 或 / `-` 排除」，但仅主页节点列表绕过 `BaseSearchBox` 调用了 `matchNodeFilter`；路径控制与日志页直接依赖 `compileStringMatcher` 的单一 `.includes()` 字面包含匹配，导致用户输入空格、`｜`/`|` 或 `-`/`!` 时完全不生效，且日志高亮亦按整段原始输入构建正则。
- **修复方案**：
  1. 在 [search-matcher.ts](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/utils/search-matcher.ts) 新增 `parseFilterClauses` 与 `extractPositiveSearchTerms` 并升级 `compileStringMatcher`，与后端 `match_node_filter` 1:1 对齐支持空格 `AND`、`|`/`｜` `OR`（含两侧空格）及 `-`/`!`/`！` 排除，同时将 [node.ts](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/utils/node.ts)`::matchNodeFilter` 收口至同一底层实现；
  2. 更新 [path-control.ts](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/utils/path-control.ts)`::matchesPathControlSearch`：移除 `if (match('')) return true` 短路（防纯排除词失效），将单行可见地址、`host`、真实目标 IP 与 `process` 以空格拼为整行文本后统一匹配；
  3. 更新 [log-item.tsx](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/components/log/log-item.tsx) 使用 `extractPositiveSearchTerms` 对正向多关键词做长度降序正则高亮（忽略否定排除项），并补齐 [search-matcher.test.ts](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/utils/search-matcher.test.ts) 与 [path-control.test.ts](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/utils/path-control.test.ts) 回归单测。
- **状态**：代码已修正，待用户确认

### BUG-423 路径控制混用 `remoteDestination`（代理节点 IP）与 `destinationIP` 导致过滤命中无关连接及纯 IP 目标错显

- **对应模块**：[path-control.ts](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/utils/path-control.ts)、[connections-panel.tsx](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/pages/_layout/components/connections-panel.tsx)、[connection-table.tsx](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/components/connection/connection-table.tsx)、[connection-detail.tsx](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/components/connection/connection-detail.tsx)、[path-control.test.ts](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/utils/path-control.test.ts)
- **问题描述**：Mihomo 在代理出站连接的 `metadata.remoteDestination` 中填入的是实际拨号的代理节点服务器 IP（仅 `DIRECT` 直连时为真实远端 IP），而请求的真实目标 IP 位于 `metadata.destinationIP`。原有路径控制逻辑在多处倒置或混用了这两个字段：① `formatPathControlHostLabel`、`ConnectionTable::handleCopy` 与 `ConnectionDetail` 的「主机」行在 `host` 为空时将 `remoteDestination` 排在 `destinationIP` 之前，导致纯 IP 代理连接被错显并复制为「代理节点 IP:目标端口」；② `ConnectionDetail` 的「目标地址」行在代理域名连接 `destinationIP` 为空时错误回退显示 `remoteDestination`；③ [connections-panel.tsx](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/pages/_layout/components/connections-panel.tsx) 搜索过滤无条件匹配 `remoteDestination`，输入代理节点 IP 时会筛出不相关连接，且未匹配可见展示串（含 `:port` / `*.根域名`）；④ `matchesConnectionTarget`、`findMatchingManagedRule`、`extractConnectionTarget` 与 `createDisconnectedRecordFromConnection` 在代理连接缺少 `destinationIP` 时回退读取 `remoteDestination`，存在规则误匹配或误断活跃代理连接的风险。
- **修复方案**：
  1. 在 [path-control.ts](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/utils/path-control.ts) 新增 `resolveConnectionDestinationIp` 作为唯一事实源（严格优先 `metadata.destinationIP`，仅在 `chains[0]` 为 `DIRECT` 时兜底 `metadata.remoteDestination`），并统一收敛 `extractConnectionTarget`、`matchesConnectionTarget`、`findMatchingManagedRule`、`createDisconnectedRecordFromConnection` 与 `formatPathControlHostLabel`；
  2. 新增 `formatPathControlAddress`、`formatPathControlCopyAddress` 与 `matchesPathControlSearch`，对齐 [connections-panel.tsx](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/pages/_layout/components/connections-panel.tsx) 搜索过滤、[connection-table.tsx](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/components/connection/connection-table.tsx) 列表展示/复制以及 [connection-detail.tsx](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/components/connection/connection-detail.tsx) 详情弹窗的「主机」/「目标地址」展示（同步支持 `[IPv6]:port` 拼接）；
  3. 在 [path-control.test.ts](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/utils/path-control.test.ts) 补齐纯 IP 代理展示/复制、代理与直连 IP 隔离、`matchesPathControlSearch` 及 `matchesConnectionTarget`/`findMatchingManagedRule` 防串扰单测。
- **状态**：代码已修正，待用户确认

### BUG-422 运行期写入 HKCU URL Protocol 注册表启动命令未为可执行文件路径加双引号且 URL Protocol 键值不规范

- **对应模块**：[init.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/utils/init.rs)（`init_scheme`，`format_scheme_open_command`）
- **问题描述**：实测本机注册表与代码比对发现：安装包写入 `HKLM\SOFTWARE\Classes\clash\shell\open\command` 的路径带双引号（`"C:\Program Files\Clash Mini\clash-mini.exe" "%1"`）且 `URL Protocol` 为空字符串 `""`；但程序每次启动在 [init.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/utils/init.rs) 写入 `HKCU\Software\Classes\clash-mini\Shell\Open\Command` 与 `HKCU\Software\Classes\Clash\Shell\Open\Command` 时使用了 `&format!("{app_exe} \"%1\"")`，漏掉了 `{app_exe}` 两侧双引号（实测落盘为 `C:\Program Files\Clash Mini\clash-mini.exe "%1"`），而 Windows 合并视图 `HKCR` 会优先采用 `HKCU` 覆盖 `HKLM`。因默认安装路径包含空格，存在未加引号路径解析与安全隐患；另 `URL Protocol` 写入了非空描述串 `"Clash Mini URL Scheme Protocol"`，与微软规范（空字符串 `""`）及 `HKLM` 不一致。
- **修复方案**：在 [init.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/utils/init.rs) 新增 `URL_PROTOCOL_REG_VALUE = ""` 与 `format_scheme_open_command`，清理可能残留的外围引号后统一格式化为 `"\"{clean_exe}\" \"%1\""`，同步将 `clash-mini` 与 `Clash` 两套注册表项的 `URL Protocol` 收敛为空字符串 `""` 与 `HKLM` 安装项对齐，并补充路径加引号单测。
- **状态**：代码已修正，待用户确认

### BUG-421 轻量模式下经 URL Scheme 导入订阅无任何用户可见反馈且深链入口日志级别偏低

- **对应模块**：[tray/mod.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/core/tray/mod.rs)、[scheme.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/utils/resolve/scheme.rs)（`resolve_scheme`、`import_subscription`、`fetch_profile_item`、`refresh_core_config`）
- **问题描述**：当 Clash Mini 处于轻量模式（主窗口已销毁、仅驻留托盘）时，用户从外部网页点击 `clash://install-config?url=...` 触发导入：虽然 `/commands/scheme` 路由已在后台调用 [scheme.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/utils/resolve/scheme.rs) 完成订阅下载、落盘与配置应用，但 ① `import_subscription` / `fetch_profile_item` 仅通过 `Handle::notice_message("import_sub_url::ok" / "import_sub_url::error", ...)` 派发窗口事件，轻量模式下 `!WindowManager::is_main_window_ready()` 会跳过派发，且既未唤醒主窗口也未弹出 Win32 托盘气泡，导致画面毫无动静，用户误以为按钮完全无反应；② [scheme.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/utils/resolve/scheme.rs) 的 `received deep link` 仅为 `debug` 级别，默认 `info` 级别 `latest.log` 中无深链入口痕迹，不便排障取证。
- **修复方案**：
  1. 在 [tray/mod.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/core/tray/mod.rs) 扩展 `show_tray_balloon(..., is_error)` 支持 `NIIF_INFO`/`NIIF_ERROR`，新增 `notify_scheme_import_success`、`notify_scheme_import_error`、`normalize_balloon_language`、`sanitize_balloon_error_detail` 与 13 语种 `scheme_import_balloon_texts`（错误详情经 `mask_url` 脱敏并截断至 `<=140` 字符，严格满足 Win32 `szInfoTitle`/`szInfo` 缓冲区长度限制）；
  2. 在 [scheme.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/utils/resolve/scheme.rs) 将脱敏后的深链入口日志提升为 `info` 级别并记录成功导入 `uid`/`name`，当 `!is_main_window_visible_to_user()`（轻量模式、主窗口未就绪、隐藏或最小化）时自动通过 Win32 托盘气泡提示订阅下载/解析/保存/应用成败，并补齐 13 语种与脱敏单测。
- **状态**：代码已修正，待用户确认

### BUG-420 冷启动经 URL Scheme（clash:// / clash-mini://）拉起时未消费启动命令行参数，首次点击仅启动软件并吞掉订阅导入

- **对应模块**：[server.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/utils/server.rs)、[lib.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/lib.rs)（`setup_deep_links`）、[resolve/mod.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/utils/resolve/mod.rs)（`resolve_setup_async`、`resolve_scheme`）、[scheme.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/utils/resolve/scheme.rs)
- **问题描述**：实测在 Clash Mini 未启动（冷启动）时从网页点击 `clash://install-config?url=...` 按钮，系统能拉起 Clash Mini，但目标订阅并未导入；必须等待软件启动稳定后再次点击按钮（走热启动转发）才能导入成功。代码实证：① [server.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/utils/server.rs) 仅在单实例端口已被占用（第二实例热启动）时读取 `std::env::args().get(1)` 并经 `/commands/scheme` 转发，首个冷启动实例 `bind_socket(port)` 成功后直接返回 `Ok(())`，未读取或暂存命令行传入的 `clash://` / `clash-mini://` 参数；② [lib.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/lib.rs) `setup_deep_links` 仅注册了 `on_open_url` 回调，Windows 下冷启动不会向该回调重放命令行深链参数，全工程亦未在初始化就绪后读取 `std::env::args()` 或 `app.deep_link().get_current()` 进行消费。
- **修复方案**：
  1. 在 [scheme.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/utils/resolve/scheme.rs) 新增大小写无关的 `is_supported_scheme_url` 与 `collect_startup_deep_links`，在 [lib.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/lib.rs)`::setup_deep_links` 同步采集 `std::env::args().skip(1)` 与 `app.deep_link().get_current()` 去重后存入 `resolve::PENDING_STARTUP_DEEP_LINKS`；
  2. 在 [resolve/mod.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/utils/resolve/mod.rs) 的 `resolve_setup_async()` 于 `resolve_done()` 后启动受托管任务逐条导入冷启动深链（并抑制泛化静默气泡避免掩盖导入反馈），同时令公共 `resolve::resolve_scheme` 先 `wait_for_resolve_done().await` 消除早到热启动与 `on_open_url` 竞态；
  3. 更新 [server.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/utils/server.rs) 遍历全部非 `argv[0]` 参数识别大小写无关深链转发（优先于 `--silent`），并补充多参数与大小写单测。
- **状态**：代码已修正，待用户确认

### BUG-419 「添加规则」缺失直连/封锁入口且路径控制右键缺乏一键整站根域名作用域切换

- **对应模块**：[quick-routing.ts](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/utils/quick-routing.ts)、[routing-preference-card.tsx](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/pages/_layout/components/routing-preference-card.tsx)、[add-url-dialog.tsx](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/pages/_layout/components/add-url-dialog.tsx)、[connection-table.tsx](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/components/connection/connection-table.tsx)、[path-control.ts](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/utils/path-control.ts)、[use-path-control.ts](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/hooks/use-path-control.ts)
- **问题描述**：`BUG-367` 为防止封锁 `play.googleapis.com` 误扩散至 `*.googleapis.com` 而将右键菜单收紧为仅生成精确 `DOMAIN` 规则，且左侧代理方式第三档「添加网址」写死只能生成 `PROXY` 规则而无法选择 `DIRECT` 或 `REJECT`；这导致用户需要为 Oracle 等多子域名站点整站直连时无界面入口可走，只能逐个子域名反复右键试错。
- **修复方案**：
  1. 在 [routing-preference-card.tsx](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/pages/_layout/components/routing-preference-card.tsx) 与 13 语种资源中将代理方式第三档更名为 **`添加规则`**（保留 `verge.yaml` 配置枚举 `'addurl'` 兼容），并在 [add-url-dialog.tsx](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/pages/_layout/components/add-url-dialog.tsx) 顶部新增 3D 三选一滑块 **`[ 代理 | 直连 | 封锁 ]`**（默认 `代理`），提交后自动按新规则关闭匹配活跃连接；
  2. 在 [quick-routing.ts](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/utils/quick-routing.ts) 新增 `extractRegistrableDomain`（内置 `.co.uk`/`.com.cn`/`.github.io` 等公共后缀识别与裸后缀拦截）与 `buildQuickRuleFromInput`：输入裸根域名（如 `oracle.com`）或显式通配（`*.oracle.com`）生成 `DOMAIN-SUFFIX`，具体子域名（如 `play.googleapis.com`）严格生成精确 `DOMAIN`；`upsertPrependRule` 在写入 `DOMAIN-SUFFIX` 时自动收编下层冗余子域名规则并保留后续精确例外置顶覆写能力；
  3. 在 [connection-table.tsx](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/components/connection/connection-table.tsx) 右键菜单顶部新增 **`[ 仅此域名 | *.根域名 ]`** 切换条（默认锁定 `仅此域名`，零误伤单子域封锁），切换后可一键下发整站 `DOMAIN-SUFFIX` 并联动 [path-control.ts](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/utils/path-control.ts) / [use-path-control.ts](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/hooks/use-path-control.ts) 清理整站已断开记录与匹配活跃流，同步补齐 13 语种文本及单测。
- **状态**：代码已修正，待用户确认

### BUG-418 路径控制表活跃连接与已关闭/已封锁链接混排，需在「链接目标」表头同排右侧增加二选一开关隔离

- **对应模块**：[path-control.ts](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/utils/path-control.ts)、[use-path-control.ts](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/hooks/use-path-control.ts)、[connections-panel.tsx](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/pages/_layout/components/connections-panel.tsx)、[connection-table.tsx](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/components/connection/connection-table.tsx)、[path-control.test.ts](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/utils/path-control.test.ts)
- **问题描述**：当前设置页右侧「路径控制」表格将实时活跃连接、近期已关闭连接以及 `Merge` `REJECT` 封锁/置顶规则混合渲染在同一列表内，长流实时连接与已结束死链/封锁项混杂在一起导致日常排查不够直观清爽；若在结果为空时整体替换为 `<BaseEmpty />` 还会令嵌入式表头开关随空表一起消失。
- **修复方案**：
  1. 将 [path-control.ts](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/utils/path-control.ts) 合表函数重构为 `partitionPathControlConnections` 与 [use-path-control.ts](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/hooks/use-path-control.ts) 双视图输出：**左侧「活跃」** 仅显示当前实时 `直连 / 代理` 连接；**右侧「已关闭」** 顶部固定置顶 `封锁 (REJECT)` 规则（重启后仍可一眼定位解封），其后依次为手动 `已断开` 记录、无活跃流的自定义规则及按目标去重的近期已关闭连接（自动排除活跃视图中已在线的目标）；
  2. 在 [connection-table.tsx](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/components/connection/connection-table.tsx) 「链接目标」列头同排右侧嵌入紧凑 3D 二选一开关（`活跃 / 已关闭`，点击阻止冒泡隔离排序），由 [connections-panel.tsx](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/pages/_layout/components/connections-panel.tsx) 始终保持表格挂载（空态在表头下方呈现 `<BaseEmpty />`），并补齐 13 语种 `active` / `closed` 翻译与 [path-control.test.ts](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/utils/path-control.test.ts) 单测覆盖。
- **状态**：代码已修正，待用户确认

### BUG-417 备用测速 URL 误赦免坏节点、服务模式启动竞态未对账、首次观测伪宽限期与客户端升级单路断流无日志

- **对应模块**：[probe.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/module/monitor/probe.rs)、[verdict.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/module/monitor/verdict.rs)、[daemon.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/module/monitor/daemon.rs)、[service.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/core/service.rs)、[lifecycle.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/core/manager/lifecycle.rs)、[use-client-update.ts](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/pages/_layout/hooks/use-client-update.ts)、[client-update.ts](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/utils/client-update.ts)
- **问题描述**：
  1. [probe.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/module/monitor/probe.rs) 在主测速 URL 全超时后对整组打备用 URL 时，只要任意其他节点返回响应即无条件置 `primary_url_distorted = true`，而 [verdict.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/module/monitor/verdict.rs) 未核对当前活跃节点自身是否通过备用 URL 便直接返回 `NoAction` 并清零失败计数，导致主/备双超时的坏节点被同组其他健康节点「替考免死」，长时间锁死 Antigravity 等长流请求；
  2. 升级重装或冷启动期间若 `clash_verge_service` IPC 瞬时繁忙超时，[lifecycle.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/core/manager/lifecycle.rs) 将 `CoreManager::running_mode` 回滚为 `NotRunning` 后即使服务 1 秒后成功拉起内核也无运行期自动对账恢复机制，致使 `BUG-411`（缺管快重启）、`BUG-415`（`service_latest.log` 建连失败突发监控）与 `BUG-416`（网卡事件增量读取）整场失效；
  3. [daemon.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/module/monitor/daemon.rs) 在守护循环首次观测到活跃节点（`None -> Some`）时误当作节点切换开启 `20s` 切换宽限期吞掉首轮异常；且启动期 `select=false` 纯测速若已实证持久节点超时不可达而同组存在可达候选，未进入快速复核；
  4. [use-client-update.ts](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/pages/_layout/hooks/use-client-update.ts) 使用默认单路裸下且未在 `check()` / `downloadAndInstall()` 异常时调用 `frontendLog` 落盘，代理节点短暂抖动即中断报错且日志无可追溯记录。
- **修复方案**：
  1. 收紧 [probe.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/module/monitor/probe.rs) 备用 URL 有效真实节点响应判定，并在 [verdict.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/module/monitor/verdict.rs) 新增 `is_active_excused_by_primary_distortion`：仅当当前活跃节点自身通过备用 URL 时方免于判死；若仅其他节点通而活跃节点仍超时，同步向 UI 标红当前节点并照常推进故障裁决与切换；
  2. 在 [service.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/core/service.rs)`::start_with_existing_service` 为 `start_clash` IPC 补充 3 次短退避重试，并在 [lifecycle.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/core/manager/lifecycle.rs) 新增 `CoreManager::reconcile_running_mode_if_needed`，于守护就绪及周期循环探测到服务内核管道在线而状态仍为 `NotRunning` 时自动对账恢复 `RunningMode::Service`；
  3. 在 [daemon.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/module/monitor/daemon.rs) 仅对真实节点切换（`Some(old) -> Some(new)`）启用 `20s` 宽限期，且启动纯测速实证持久节点超时而同组另有可达节点时预置第 1 次失败并按 3 秒间隔二次复核（恢复即保活、再败即切换），同步补齐 [monitor/tests.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/module/monitor/tests.rs) 单测；
  4. 新增 [client-update.ts](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/utils/client-update.ts) 及 [client-update.test.ts](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/utils/client-update.test.ts) 接入 [use-client-update.ts](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/pages/_layout/hooks/use-client-update.ts)：检查阶段优先本地混合端口代理并在失败后自动回退直连/系统代理，下载流中断（`Finished` 前）自动退避重试最多 3 次，且全部失败/重试通过 `frontendLog` 落盘；
  5. 为 `[TUN] default interface lost/changed` 设立独立 `300s`（`TUN_EVENT_MAX_AGE_SECS`）回溯窗与 `60s`（`TUN_INTERFACE_CHANGED_TTL_SECS`）信号自动过期 TTL，将 `NodeStatus` 上收至 [monitor/mod.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/module/monitor/mod.rs) 消除 `observer ↔ verdict` 双向依赖，统一订阅三阶段下载失败前后端 13 语种 `withClashProxyFailed` 提示路径（激活 `update_failed_even_with_clash` 通知处理），并校准 `Changelog.md`、架构/契约文档与前端注释中陈旧 `monitor.rs` 路径引用。
- **状态**：代码已修正，待用户确认

### BUG-416 订阅更新失败误判成功与快重试失效、诊断包漏采现行内核崩溃、网卡切换/断开免测盲区及前端陈旧注释收口

- **对应模块**：[profile.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/feat/profile.rs)、[timer.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/core/timer.rs)、[diagnostics.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/cmd/diagnostics.rs)、[monitor/mod.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/module/monitor/mod.rs)、[monitor/observer.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/module/monitor/observer.rs)、[monitor/verdict.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/module/monitor/verdict.rs)、[monitor/daemon.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/module/monitor/daemon.rs)、[delay.ts](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/services/delay.ts)
- **问题描述**：
  1. [profile.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/feat/profile.rs)`::perform_profile_update` 在订阅三阶段下载全部失败时仅发送后端通知却返回 `Ok(is_current)`，[update_profile](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/feat/profile.rs) 对配置校验失败分支亦同，导致：[timer.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/core/timer.rs) 误判更新成功而无法触发 `2` 分钟快速重试，前端手动更新误走成功分支重载未变配置并弹出绿色 `subscriptionUpdated` 提示；
  2. [diagnostics.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/cmd/diagnostics.rs) 收集 Windows WER Application 崩溃事件与 `%LOCALAPPDATA%\CrashDumps` 转储清单时仅匹配旧内核 `verge-mihomo`，漏采当前运行内核 `mini-mihomo` 与系统服务 `clash-verge-service` 崩溃记录；
  3. 后台守护线程增量消费内核日志时未识别 `[TUN] default interface lost by monitor` 与 `[TUN] default interface changed by monitor`，发生物理断网或默认网卡切换后仍可能被近 `60s` 的 `ONLINE_CHECK_FLOWING_SKIP_SECS` 或 `Flowing`/`Idle` 健康缓存继续免测滞留；
  4. [delay.ts](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/services/delay.ts) 第 394 行注释仍残留陈旧的 `PROXY__METRICS` `5` 分钟（`300s`）周期旧假定（实际为 `HISTORY_FALLBACK_MAX_AGE_MS` `45` 分钟容忍窗）。
- **修复方案**：
  1. 在 [profile.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/feat/profile.rs) 中令三阶段下载全败与配置校验失败严格向上返回 `Err(...)`（仅在后台定时触发且非轻量模式下发送后端失败通知，手动更新由前端统一弹出唯一错误提示，不重载未变配置），并在 [timer.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/core/timer.rs) 提炼 `compute_next_schedule_minutes` 并补齐 `2` 分钟快重试单测；
  2. 在 [diagnostics.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/cmd/diagnostics.rs) 新增 `is_clash_mini_wer_target` / `is_clash_mini_dump_target`，统一覆盖 `clash-mini`、`mini-mihomo`、`clash-verge-service`、`verge-mihomo` 与 `msedgewebview2` 并更新单元测试；
  3. 在 [observer.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/module/monitor/observer.rs)、[mod.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/module/monitor/mod.rs)、[daemon.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/module/monitor/daemon.rs) 与 [verdict.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/module/monitor/verdict.rs) 新增 `KernelLogEvent` / `KernelReprobeReason` 与 `FORCE_ONLINE_RECHECK`：`lost` 与 `changed` 均立即清零 `LAST_FLOWING_TRAFFIC_AT` 并置位 `FORCE_ONLINE_RECHECK` 跳过 `60s` 免探窗口；`changed` 额外在 `60s` 冷却外触发一次活跃节点实拨复核，补齐 [monitor/tests.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/module/monitor/tests.rs) 单元测试及全局静态并发串行锁；
  4. 校准 [delay.ts](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/services/delay.ts) 陈旧注释。
- **状态**：代码已修正，待用户确认

### BUG-415 代理节点建连握手超时盲区突破免测缓存、启动纯测速及 10 分钟稳态摘要可观测性补齐与陈旧注释校准

- **对应模块**：[monitor.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/module/monitor.rs)、[state.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/core/manager/state.rs)
- **问题描述**：
  1. [monitor.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/module/monitor.rs)`::sample_active_node_traffic` 仅统计 `/connections` 中已成功建连的活跃隧道，节点建连/握手阶段即超时的失败请求（如 `dial PROXY ... failed to create session: context deadline exceeded` / `i/o timeout`）不会进入 `/connections`；若同时存在存量长连接维持下行字节（`Flowing` 免测窗 `1800s`）或处于 `Idle` 免测窗（`900s`），新连接持续失败的半死状态最长可滞后 15~30 分钟才触发实拨复核；
  2. 轻量模式下启动期 `select: false` 纯测速刷新不输出完成结果，且后台守护线程稳态心跳仅为 `debug` 级别，导致正常运行 1 小时以上 `latest.log` 零日志输出，难以区分“稳态健康免测”与“任务卡死”；
  3. [monitor.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/module/monitor.rs) 多处注释仍残留 `PROXY__METRICS` 每 `300s` 自治轮询的旧假设（实际在 [enhance/mod.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/enhance/mod.rs) 已收敛为 `interval: 1800` + `lazy: true` 且无业务规则引用）。
- **修复方案**：
  1. 在 [monitor.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/module/monitor.rs) 新增零常驻 WebSocket、零管道占用的代理建连失败突发追踪器（`Service` 模式按字节偏移增量读取 `service_latest.log` 完整行并兼容轮转重置，首次挂载与切换节点时锚定文件末尾及切换时刻；`Sidecar` 模式由 [state.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/core/manager/state.rs) 标准输出/错误消费循环直喂），精准匹配 `dial PROXY ` 握手/会话/超时错误（排除 `DIRECT`、`PROXY__METRICS`、`operation was canceled` 与 DNS 无记录噪声）；当 `DIAL_FAIL_WINDOW_SECS (30s)` 内累计 `>= DIAL_FAIL_REPROBE_THRESHOLD (3)` 次且不在 `DIAL_FAIL_REPROBE_COOLDOWN_SECS (60s)` 冷却期时，突破 `Flowing`/`Idle` 免测缓存立即触发一轮 `probe_metrics_group` 体检复核（最终切点仍严格遵守连续 2 次判死 / 间歇黑洞统一裁决）；
  2. 为 `trigger_backend_auto_select_inner` 的 `select == false` 纯测速路径补齐 `info` 级完成摘要日志（待测数、可达数、数据来源、当前节点及其实测延迟），并在 `start_background_monitor` 新增每 `MONITOR_SUMMARY_INTERVAL_SECS (600s)` 一次的零额外 IPC `info` 级周期状态摘要；
  3. 同步修正 [monitor.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/module/monitor.rs) 中 5 处关于 `PROXY__METRICS` `300s` 自然周期的陈旧注释，并补齐日志解析、增量文件偏移读取（含截断轮转与半行保留）及免测突破门控的单元测试。
- **状态**：代码已修正，待用户确认

### BUG-414 自启计划任务判存迁移、单实例端口独占与唤醒验真、选点任务可中止及构建告警/陈旧注释收口

- **对应模块**：[autostart.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/core/autostart.rs)、[installer.nsi](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/packages/windows/installer.nsi)、[server.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/utils/server.rs)、[lifecycle.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/core/manager/lifecycle.rs)、[state.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/core/manager/state.rs)、[monitor.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/module/monitor.rs)、[ipc.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/crates/tauri-plugin-mihomo/src/ipc.rs)、[config.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/config/config.rs)、[index.scss](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/assets/styles/index.scss)、[_theme.tsx](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/pages/_theme.tsx)
- **问题描述**：全项目验收审核发现四处工程健壮性与可维护性瑕疵：① [autostart.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/core/autostart.rs) 对管理员权限历史计划任务删不掉时仍无条件落盘 `.autostart_task_migrated` 导致永久跳过，且安装器未顺带清理历史任务；② [server.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/utils/server.rs) 残留禁用但误导的 `SO_REUSEADDR` 注释、唤醒端口未校验响应状态与 `--silent` 探活、且瞬时释放期缺少短退避重绑；③ [lifecycle.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/core/manager/lifecycle.rs) `spawn_ensure_proxy_group_selection` 丢弃 `JoinHandle` 且未监听 `MANUAL_SWITCH_EPOCH` 手动切点退让；④ `font.scss` 引用不存在的 `Twemoji.Mozilla.ttf` 触发构建告警、[ipc.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/crates/tauri-plugin-mihomo/src/ipc.rs) `max_connections` 注释过时、`config.rs` 残留已实现的 `TODO(config-version)`，以及 `ALERT_DIALOG_OPEN` 复位缺少异常守卫。
- **修复方案**：
  1. 在 [autostart.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/core/autostart.rs) 基于 `%SystemRoot%\System32\Tasks\<name>` 判存与 `done` / `pending_admin` 双态标记避免永久跳过提权任务，并在 [installer.nsi](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/packages/windows/installer.nsi) 安装/卸载段静默清理历史计划任务；
  2. 在 [server.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/utils/server.rs) 修正 Windows 独占绑定注释、新增 `/commands/ping` 探活路由并校验 HTTP 响应状态后才静默退出，遇 `ConnectionRefused` 瞬时释放窗口执行 `3 × 150ms` 短退避重绑；
  3. 在 [lifecycle.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/core/manager/lifecycle.rs) 与 [state.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/core/manager/state.rs) 托管 `SELECTION_ENSURE_HANDLE`（新派发及停核时 `abort()`）并接入 [monitor.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/module/monitor.rs) `current_manual_switch_epoch()` 手动切点退让，同时用 `scopeguard::defer!` 守护 `ALERT_DIALOG_OPEN` 复位；
  4. 移除孤立 `font.scss` 与失效 `Twemoji.Mozilla.ttf` 引用，回退原生 `"Segoe UI Emoji"`，校准 `ipc.rs` 注释并清理 `config.rs` 陈旧 TODO。
- **状态**：代码已修正，待用户确认

### BUG-413 诊断包 WireGuard 密钥脱敏遗漏、内核升级强制 SHA-256 校验及运行核/沙箱权限收口

- **对应模块**：[diagnostics.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/cmd/diagnostics.rs)、[universal_parser.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/utils/resolve/universal_parser.rs)、[core_updater.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/core/core_updater.rs)、[types.ts](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/pages/_layout/types.ts)、[verge.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/config/verge.rs)、[migrated.json](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/capabilities/migrated.json)、[desktop.json](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/capabilities/desktop.json)
- **问题描述**：全项目验收审核发现三项安全边界缺陷：① [diagnostics.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/cmd/diagnostics.rs) `SENSITIVE_KEYS` 仅包含 `psk` 而遗漏 WireGuard 标准键名 `pre-shared-key`（[universal_parser.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/utils/resolve/universal_parser.rs) 写入键名）及 `short-id` 等字段，致导出诊断包外泄预共享密钥；② 上游 `MetaCubeX/mihomo` Release 不附带 `checksums.txt`（[core_updater.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/core/core_updater.rs) 总是走 `Ok(())` 跳过 SHA-256 校验），且未消费 GitHub API 自带 `asset.digest`，下载/解压亦缺少源域名白名单与大小上限；③ [verge.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/config/verge.rs)::`get_valid_clash_core` 未在运行期强校验 `VALID_CLASH_CORES` 白名单（可被 IPC 写入后污染 `LocalSystem` 服务路径），且 [migrated.json](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/capabilities/migrated.json) `fs:scope` 对 `$APPDATA/**` 授权偏宽。
- **修复方案**：
  1. 在 [diagnostics.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/cmd/diagnostics.rs) `SENSITIVE_KEYS` 与 `LOG_SENSITIVE_KV` 补全 `pre-shared-key`、`preshared-key`、`private-key-passphrase`、`short-id`、`obfs-param`、`protocol-param` 及 `private-key`/`psk` 脱敏规则与单测；
  2. 在 [core_updater.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/core/core_updater.rs) 与 [types.ts](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src/pages/_layout/types.ts) 解析 GitHub Release `asset.digest`（`sha256:...`）与 `size`，缺失摘要或校验不符一律 Fail-Closed 拒装；锁定 `https://github.com/MetaCubeX/mihomo/releases/download/` 下载源，设置 `100 MiB` 下载上限与 `150 MiB` 解压上限，并移除 `stop_core` 前误置的恢复启动分支；
  3. 在 [verge.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/config/verge.rs) 运行时强制收敛 `clash_core` 为 `VALID_CLASH_CORES`（仅 `"mini-mihomo"`），同时将 [migrated.json](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/capabilities/migrated.json) 与 [desktop.json](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/capabilities/desktop.json) 平台收口为 `windows`，收紧 `fs:scope` 至 `[$TEMP/**]` 并显式 `deny` `$APPDATA/cores/**`。
- **状态**：代码已修正，待用户确认

### BUG-412 间歇性黑洞节点在二次确认借备用 URL 逃生后长期锁死、且故障切离未清理原死节点滞留代理连接

- **对应模块**：[monitor.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/module/monitor.rs)
- **问题描述**：`2026-11-20 13:05 ~ 13:26` 实证日志发现：当活跃节点（如 `日本5 (031306)`）陷入「短时黑洞丢包 / UDP QUIC 勉强维持但 TCP HTTP/2 长流持续卡死」的间歇性劣化（Flapping / Brownout）状态时，存在三重滞留机制：① [monitor.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/module/monitor.rs)::`evaluate_failover` 仅对 `consecutive_fails == 0` 启用单目标免打备用 URL（`allow_single_target_skip`），第 2 次确认判死时即使主测速地址已有 `35+` 个真实节点响应（证实测速地址未失真），仍强行再打备用 `gstatic` 给故障节点第 3 次压线逃生机会；② 只要间歇性黑洞节点在 3 秒复检中挤回一次 `204` 空包，`consecutive_fails` 即清零，20 分钟内触发 11 次 `Stalled`（有上行零下行）与 5 次 `ShouldFailover` 仍无法自动切走；③ 后台确认故障切往新节点后不清理仍粘滞在原 `dead_node` 上的半开 TCP 长连接，导致长流应用持续卡在旧连接重传中。
- **修复方案**：
  1. 在 `evaluate_failover` 中对单活跃节点（`std::slice::from_ref(&active_node)`）全阶段统一启用 `allow_single_target_skip = true`：当同组已有 `>= 3` 个真实节点通过主测速地址响应时，第 2 次确认超时的节点不再借备用 URL 逃生（`< 3` 个时仍完整保留备用 URL 全局防失真复核）；
  2. 新增 `BROWNOUT_WINDOW_SECS (600s)` / `BROWNOUT_CONFIRM_FAILS (2)` 与 `record_brownout_episode`，在保留 `NoAction` 恢复正常单次抖动防误切的同时，于 `decide_self_heal` 中对同一活跃节点在 600s 滑动窗口内发生 `>= 2` 次独立 `ShouldFailover` 故障周期直接放行自愈切点；
  3. 新增 `should_close_dead_node_proxy_connection` 与 `close_dead_node_proxy_connections`，在 `self_heal_with_accounting` 确认切离 `dead_node != new_node` 时仅精准断开滞留在该故障旧节点上的 `PROXY` 存量代理连接（零触碰 `DIRECT` / `REJECT` 与其他节点），促使 HTTP/2 / gRPC 等长连接立即重建于新健康出口，并补齐 Rust 边界单测。
- **状态**：代码已修正，待用户确认

### BUG-411 内核进程意外消失（命名管道 `os error 2`）时自愈状态机空等 3 轮 API 轮询与 30 秒就绪超时致断流近 4 分钟

- **对应模块**：[ipc.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/crates/tauri-plugin-mihomo/src/ipc.rs)、[mihomo.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/crates/tauri-plugin-mihomo/src/mihomo.rs)、[lib.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/crates/tauri-plugin-mihomo/src/lib.rs)、[manager/mod.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/core/manager/mod.rs)、[monitor.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/module/monitor.rs)
- **问题描述**：`2026-11-20 12:27:40 ~ 12:31:27` 实证日志复现：当后台 `mini-mihomo.exe` 进程消失导致 `\\.\pipe\mini-mihomo` 报 `os error 2`（管道文件不存在）时，[monitor.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/module/monitor.rs) 未区分「管道瞬时繁忙」与「管道服务端本身已不存在」，仍机械执行 `3 轮 × (3 × 15s API 异常轮询 + 30s wait_for_clash_ready 空等)` 累计约 **216 秒**后才调用 `restart_core()`（而重启本身仅耗时 0.86 秒即恢复）。此外，`FailoverVerdict::NoAction` 稳态恢复时未清零 `auto_select_fail_count` / `api_dead_heal_fail_count`。
- **修复方案**：
  1. 在 [ipc.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/crates/tauri-plugin-mihomo/src/ipc.rs) 新增零句柄侵占探测 `is_named_pipe_server_missing` / `is_pipe_missing_os_error`（使用 `WaitNamedPipeW(..., 1)` 仅对 `ERROR_FILE_NOT_FOUND` / `ERROR_PATH_NOT_FOUND` / `ERROR_BAD_PATHNAME` 判为缺管，严格排除繁忙态 `ERROR_SEM_TIMEOUT` / `ERROR_PIPE_BUSY`），并在 [mihomo.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/crates/tauri-plugin-mihomo/src/mihomo.rs) 暴露 `is_local_socket_missing()`；
  2. 在 [manager/mod.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/core/manager/mod.rs) 新增 `should_expect_core_pipe_alive()`（排除退出态、`NotRunning`、配置更新及生命周期锁占期间）；
  3. 在 [monitor.rs](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/src-tauri/src/module/monitor.rs) 新增 `try_fast_restart_missing_pipe`（经 `500ms` 二次复核与 `25s` 冷却门控后立即调用 `execute_core_restart_with_accounting` 重启内核），同时在 `ApiChannelDown` 入口通过 `precheck_api_channel_down` 复核仍不可达时直接跳过 30 秒 `wait_for_clash_ready()` 空等，并在 `NoAction` 恢复时清零双失败计数，补齐双 Crate 单元测试。
- **状态**：代码已修正，待用户确认

---

## 📌 已解决的历史 Bug 索引 (Resolved Historical Bugs)

历史已确认关闭条目（`BUG-057` ~ `BUG-410`）历史演进记录详见 [Changelog.md](file:///c:/Users/sun_y/Documents/AntiGravity_Projects/ClashVerge/Changelog.md) 与 Git 提交历史。

| 缺陷编号 | 对应版本基线 | 状态 |
| :--- | :---: | :---: |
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
