## v4.0.0

### 🛡️ 运行稳定性、定时调度、错误链诊断与配置卫生全面加固（BUG-437）

- **订阅更新节点后缀兼容恢复与持久化同步**：
  - `utils/node/filter.rs` 新增 `strip_node_timestamp_suffix` 与 `resolve_preferred_proxy`（精确同名优先，失配后按剥离尾部 6 位时间戳后缀 ` (HHMMSS)` 同名匹配并优先已验真变体），接入 `promote_preferred_proxy_first` 与 `core/manager/lifecycle.rs` 恢复流程；
  - 恢复或维持新后缀同名节点后自动同步刷新 `profiles.yaml` 中的 `selected`，消除每日订阅更新将稳定出口误踢回过滤子集首节点的问题。
- **定时订阅更新串行 FIFO 队列、初始错峰与指数退避**：
  - `core/timer.rs` 引入 `SchedulerState` 串行 FIFO 调度队列，新增同周期任务 15 秒阶梯错峰（`interval >= 5min`），彻底消除多订阅同毫秒到期并发撞锁；
  - 区分 `Success`/`LockBusy`（30 秒重试）/`Failed`（2→4→8→16→30 分钟封顶指数退避），避免上游短时故障期间的级联重试风暴。
- **订阅请求完整错误链保留与无效重试短路**：
  - `utils/network/mod.rs` TLS 回退分支改用 `{:#}` 保留底层原因，`config/prfitem/remote.rs` 经 `help::mask_err` 脱敏输出完整错误链；
  - 新增 `RemoteProfileHttpStatusError` 与 `is_non_retryable_profile_http_error`，`feat/profile.rs` 对确定性 `404`/`410` 状态跳过代理回退，并在系统代理未启用时跳过冗余的第 3 路重试。
- **服务日志抗刷屏下限与监控摘要精度修正**：
  - `core/logger.rs` 为服务日志设置 `SERVICE_LOG_MIN_SIZE_KB = 1024`（1 MB）单文件下限（保留 `mihomo` `log-level: warning` 以保障 `BUG-415`/`BUG-416` 突发建连失败与网卡切换监测），防止短时 P2P 直连告警冲毁历史内核日志；
  - `module/monitor/daemon.rs` 输出周期状态摘要前先调用 `prune_brownout_episodes`，消除过期 `brownouts` 计数长期滞留。
- **订阅导入孤儿扩展项防泄漏与启动自动清理**：
  - `config/prfitem/remote.rs` 与 `config/prfitem/mod.rs` 将 `ensure_enhance_items` 延迟至下载/解析/序列化成功之后，彻底堵住失败导入泄漏 `merge`/`rules`/`proxies` 孤儿项；
  - `config/profiles.rs` 新增 `IProfiles::prune_orphaned_enhance_items` 并在 `config/config.rs` 启动清理前落盘执行（保护全局 `Merge`/`Script`、`current` 及有效引用项），联动 `cleanup_orphaned_files` 自动回收磁盘孤儿文件。

---

## v3.7.6

### 🧹 代码瘦身、后端 i18n 单轨收敛、冗余依赖清理与 CI 提速

- **Rust 侧死代码清理与 Windows 单平台纯化**：
  - 删除零调用的 `window_manager.rs`（`toggle_main_window`/`handle_not_exist_toggle`/`activate_existing_main_window`，并将 `WindowOpType` 双槽防抖收敛为单槽 `LAST_WINDOW_SHOW_OP_MS`）、`profiles.rs::reorder`、`verify_store.rs::is_confirmed_fake` 与 `enhance/tun.rs` 未使用的 `append!` 宏；
  - 清理 `utils/resolve/scheme.rs` 与 `cmd/diagnostics.rs` 中仅存的 2 处 `#[cfg(not(windows))]` 死分支，严格对齐 Windows x64 单平台契约；
  - 移除本地 `crates/tauri-plugin-mihomo/examples/` 未引用示例目录与 `utils.rs` 注释死代码。
- **后端 i18n 单轨收敛与工具链精简**：
  - 正式收敛为前端 `src/locales/` 单轨翻译资源包，保留 `core/tray/mod.rs` 与 `utils/resolve/scheme.rs` 两处 Win32 原生弹窗 13 语种硬编码文案；
  - `crates/clash-verge-i18n` 移除 `rust-i18n` 过程宏依赖（同步从 `Cargo.lock` 剔除 3 个 crate）与 13 个 1 行占位 YAML，改用 `SUPPORTED_LOCALES` 静态常量驱动 `system_language()`，同步清理无读取者的 `sync_locale`/`set_locale` 与 `UpdateFlags::LANGUAGE`；
  - 移除 `scripts/cleanup-unused-i18n.mjs` 后端 Rust/YAML 空转扫描分支与 `Makefile.toml` 对应配置，同步更新 `docs/CONTRIBUTING_i18n.md` 与 `clash_mini_agreements.md`。
- **前端死类型与冗余依赖清理**：
  - 删除 `src/providers/app-data-context.ts` 与 `src/types/{clash,connection,profile}.ts` 中 8 个未引用类型定义；
  - 从 `package.json` 移除 8 个零引用 npm 包（`@tauri-apps/plugin-process`、`@tauri-apps/plugin-shell`、`nanoid`、`axios`、`@vitejs/plugin-legacy`、`terser`、`commander`、`glob`，`pnpm-lock.yaml` 净减 114 个包节点）。
- **CI 发布流水线优化**：
  - `release.yml` 与 `dev` 共享 Rust/pnpm 发布缓存并并行执行 Windows x64 单元测试，缩短发版耗时。

---

## v3.7.5

### 🛡️ 路径兼容修复、SSRF 边界分级、Rust 依赖漏洞修补与 CI 收敛（BUG-436）

- **`show_in_folder` Windows 路径兼容修复**：
  - `src-tauri/src/cmd/app.rs` 使用 `dunce::canonicalize` 替代 `std::fs::canonicalize`，避免 Windows `\\?\` UNC 扩展前缀干扰资源管理器定位并补充回归单测。
- **SSRF 边界分级与深链确认弹窗防重入**：
  - `utils/network/ssrf.rs`、`utils/network/mod.rs` 与 `config/prfitem/remote.rs` 区分 `Strict`/`AllowUserPrivate` 策略：用户界面手动输入的私网/局域网/环回自建订阅服务（如 `Sub-Store`/`subconverter`）允许正常拉取，`clash://` 深链与公网 URL 重定向/DNS-Rebinding 继续严格拦截；受控端口（`10801`/`10802`/`10803`/`9098`/`33335`/`33336` 及运行时端口）与云元数据地址（`169.254.0.0/16`、`100.100.100.200`、`fe80::/10`、`0.0.0.0/8`）全路径阻断；
  - `utils/resolve/scheme.rs` 为深链二次确认框增加 `SCHEME_CONFIRM_IN_FLIGHT` 原子防重入守卫。
- **YAML 解析保护与订阅白名单微调**：
  - `universal_parser/containers.rs` 与 `prfitem/mod.rs` 移除脆弱的人工别名计数扫描，依赖 `serde_yaml_ng` 原生递归深度与跳转预算防护，并将 `MAX_YAML_SIZE` 收紧至 `20MB`；
  - `enhance/field.rs` 将 `SUBSCRIPTION_ALLOWED_TOP_KEYS` 由 9 项扩充至 12 项，放行 `global-client-fingerprint`/`keep-alive-interval`/`keep-alive-idle`。
- **供应链校验补齐、Rust 依赖漏洞修复与 CI 收敛**：
  - `scripts/prebuild.mjs` 为 `NSIS_Simple_Service_Plugin_Unicode_1.30.zip`（`SimpleSC.dll`）补充 SHA-256 固定校验；
  - 升级 `zip` 至 `9.4.1`（`default-features = false, features = ["deflate"]`，同步适配 `core_updater/mod.rs`）并执行受控 `cargo update`，修补 `rustls`/`rustls-webpki`/`webpki-roots`/`h2`/`tokio`/`serde_json`/`url`/`anyhow`/`cookie`/`crossbeam-epoch`/`rkyv`/`clipboard-win`/`quick-xml` 等已知 CVE，同步更新 `deny.toml`；
  - 移除冗余 `cross_check.yaml` 与过严字符串检查 `clash-verge-logging-check`，将 `cargo-audit.yml` 迁至 `ubuntu-latest` + `cargo-deny-action@v2`（`--locked`）并统一工作流 `concurrency`/Rust `1.95.0` 工具链，简化 `verify.py` 易碎文案正则并同步更新 `clash_mini_agreements.md`。

---

## v3.7.4

### 🛡️ TUN/服务模式内核更新一致化、外部控制器 CORS 收敛、本地配置分流与 CI/发布防线加固（BUG-435）

- **TUN/服务模式内核热升级一致化与校核对齐**：
  - `core_updater` 与 `cmd/core_update.rs` 在 TUN/服务模式下拦截独立热升级，前端帮助菜单与更新弹窗联动禁用并提示随客户端更新；
  - `validate.rs` 在 TUN/服务模式下同步锁定使用内置内核，消除校验内核与运行内核分裂。
- **外部控制器 CORS 收敛与本地配置过滤分流**：
  - `clash.rs` 模板与 `clash.yaml` `v2→v3` 迁移关闭 `allow-private-network` 并移除 3 个第三方公网 WebUI 源（保留既有固定控制密钥）；
  - `enhance` 区分 `remote`/`local` 来源，本地 `type: local` 配置放行 `hosts` 等非高危键并继续剥离高危运行时键。
- **凭据外置、CI 质量门禁与发布清单强校验**：
  - `release.ps1` 与文档移除仓库根目录明文 `github_token.txt`/`tauri-key` 依赖，`.husky/pre-commit` 新增暂存凭据防泄露拦截；
  - 新增 `rust-test.yml`、恢复 `cross_check.yaml`、接入 `cargo deny check bans sources`、关闭 Renovate 自动合并，并在 `release.yml` 打包前执行 Rust 单元测试与 `latest.json`/`updater/app-update.json` 一致性校验。
- **预构建校验与文档对齐**：
  - `prebuild.mjs` 为 `Country.mmdb`/`geosite.dat` 增加格式/体积校验与离线缓存兜底；
  - 统一校准中英文文档中的受支持协议清单、F4 纯刷新延迟语义与未签名开源安装包 SmartScreen 说明，并在 `verify.py` 固化防漂移断言；归档历史已确认条目 `BUG-411`–`BUG-434`。

---

## v3.7.3

### 🛡️ 安全边界全面加固（BUG-431）

- **单实例控制面鉴权与深链二次确认**：
  - 将 `server.rs` 单实例路由 `/commands/scheme` 与 `/commands/visible` 改为 `POST`（JSON 载荷）并强制校验 `Host: 127.0.0.1:<port>`、`X-Clash-Mini-IPC: 1`，拒绝携带 `Origin`/`Referer`/`Sec-Fetch-Site`/`Sec-Fetch-Mode` 的跨站请求；为 `/commands/pac` 增加本机 `Host` 过滤；
  - `scheme.rs` 导入远端订阅前弹出置顶 Win32 原生确认弹窗，明示来源主机名、脱敏 URL 及覆盖/追加生效方式。
- **订阅解析与运行期配置沙箱**：
  - `enhance/field.rs` 与 `enhance/agreements.rs` 对外部订阅强制执行顶层键白名单，拦截 `type: file` proxy/rule provider 并将其 `path` 锁定至 `./proxy_providers/` 与 `./ruleset/` 子目录；
  - `enhance()` 末尾剥离 `authentication`/`skip-auth-prefixes`/`profile.store-selected` 等高危运行期键，并无条件将 `mode: script` 降回 `rule`；YAML 解析增设 `MAX_YAML_ALIAS_REFS = 2000` 展开预算校验。
- **服务提权边界与配置持久面收敛**：
  - `service.rs` 锁定服务模式仅拉起与 `current_exe()` 同级目录的核心二进制，`pe_verify.rs` 拦截自定义核心路径上的符号链接与重解析点；
  - `core_updater` 使用 30 分钟已核验 Release 缓存与 `expected_tag` 一致性/防降级校验，不再信任 IPC 传入下载地址或摘要；
  - 禁止通过 `patch_config` 写入 `startup_script`、禁止持久化 `danger_accept_invalid_certs`，关闭 `assetProtocol` 与 `shell:allow-open` 并迁移帮助菜单链接至 `openWebUrl`/`showInFolder`。

### 🔄 默认开启软件自动检查更新与启动残留代理自愈（BUG-432）

- **客户端自动检查更新（`verge.yaml` `v3→v4` 迁移与菜单开关）**：
  - `IVerge::template()` 默认开启 `auto_check_update: Some(true)`，`migrate.rs` 将版本升级至 `v4` 完成存量配置平滑迁移（升级后若用户在界面手动关闭，后续启动尊重选择）；
  - 前端启动延迟 15 秒执行一次 24 小时节流静默检查并记住用户忽略版本，可在「设置 → ? 帮助菜单」中随时开关。
- **启动失败残留系统代理安全清理**：
  - `resolve/mod.rs` 在内核 `NotRunning` 启动分支探测 OS 系统代理与 PAC 配置，仅当确认指向本程序自身失效混合端口/PAC 端口时自动调用 `reset_sysproxy()` 恢复网络连接，避免误伤第三方代理。

### 🧹 前端配置写安全与并发收敛（BUG-433）

- **快捷分流防误清空与防假成功**：
  - `cmd/profile.rs::read_profile_file` 显式区分 `PROFILE_FILE_NOT_FOUND` 与 IPC 超时/其他读取失败；`quick-routing.ts` 仅在文件确实缺失时初始化空对象、其余异常向上抛出，四条写路径在 `applied === false` 时直接中止并移除 `enhanceProfiles()` 误兜底。
- **全局串行队列、端口校验统一与失败反馈**：
  - 新增模块级 `createSerialQueue()`（`async-queue.ts`），全面替换 `use-verge`/`use-clash`/`use-profiles` 中按实例隔离的 `useLockFn`；
  - 前后端端口合法范围统一至 `1000–65535`（同步更新 13 语种 `invalidPort` 文案）且端口保存改为先写内核再写配置；补全首次引导 `await patchVerge`、`handleSelectProfile` 失败早退、节点/连接操作错误提示及全局异常 `frontendLog` 上报。

### 🔧 构建供应链、CI/Clippy 收敛与目录边界加固（BUG-434）

- **供应链校验与字体清理**：
  - `prebuild.mjs` 锁定 `mihomo v1.19.33`、`clash-verge-service-ipc v2.3.3` 与 `enableLoopback.exe` 官方 Release SHA-256 摘要，移除工作区 `SF-Pro.ttf` 并在 `verify.py` 纳入 3 文件版本一致与字体禁入检查；
  - `bump_version.py` 停止本地预写 `updater/app-update.json`，`release.ps1`/`.husky/pre-commit`/`Makefile.toml` 与 GitHub Actions 工作流移除 `--no-verify`、`http.sslVerify false` 并补充权限与冻结依赖约束。
- **代码质量、`show_in_folder` 边界与文档同步**：
  - 移除 `lib.rs` 全局 `collapsible_if`/`cognitive_complexity` 放行并收敛全部 `collapsible_if`/`useless_let_if_seq`；为 `cmd/app.rs::show_in_folder` 补充 `app_home_dir`/`app_logs_dir`/`app_resources_dir` canonicalize 目录边界约束；消除前端非测试源码全部 `as unknown as` 强转、补充 `pagehide`/键盘无障碍属性并同步中英文指南。

---

## v3.7.2

### 🛡️ 根治冷启动 `Platform` 竞态 Panic、NSIS 升级误删自启与全链路启动/退出加固（BUG-430）

- **消除冷启动 `Platform` 状态未就绪竞态 Panic**：
  - 调整 `lib.rs` `.setup(...)` 初始化顺序，确保 `init_platform(app)` 与 `resolve::init_signal()` 严格先于 `setup_deep_links`、`resolve_setup_sync` 与 `resolve_setup_async` 同步完成；
  - 将 `sysinfo.rs` 中 `set_app_core_mode` 与 `is_current_app_handle_admin` 改用 `try_state::<RwLock<Platform>>()` 非 panic 兜底（未就绪时 `is_current_app_handle_admin` 直接回退实时权限检测），避免异步初始化协程意外中止导致开机自启对账、后台监测与定时器全部跳过。
- **修复 NSIS 安装/升级误删自启注册表项及卸载循环缺陷**：
  - 移除 `installer.nsi` `Section Install` 与 `Section Uninstall` 中无条件删除当前有效 `HKCU\...\Run\Clash Mini` 的历史清理残留（仅保留旧名 `clash-mini` 与 `HKLM` 遗留清理，真正非升级卸载仍由 `$UpdateMode <> 1` 守卫分支清理）；
  - 修正手动安装包升级/降级（`$R0 <> 0`）调用旧卸载器时透传 `/UPDATE` 参数以保留开机自启与快捷方式固定，并修复 `LegacyUninstallLoop` 中跳转偏移错误的 `StrCmp` 判断。
- **同源启动屏障与退出生命周期加固**：
  - 为 `resolve_setup_async` 增加 `scopeguard::defer! { resolve_done(); }` 异常兜底与 `core_init` `JoinError` 显式日志，在单实例 `/commands/visible` 路由补充退出守卫与有界 `wait_for_resolve_done()` 等待；
  - 在 `RunEvent::Exit` 首行设置 `Handle::global().set_is_exiting()` 降低系统关机退出期 `tao` 窗口销毁竞态风险，并在 `delete_log()` 读取 `logs/service` 前补充存在性检查；同步补齐相关 Rust 回归单测。

---

## v3.7.1

### 🛡️ 订阅持久化、边界安全与前/后端一致性加固（BUG-429）

- **订阅与深链导入落盘原子化**：
  - 新增 `profiles_append_and_save_item_safe`，在 `import_profile` 与 URL Scheme 深链导入中将节点追加与 `profiles.yaml` 写盘合并为同一原子事务；落盘失败时自动拒绝提交内存状态并向上明确报错，消除“界面可见、重启丢失”的幽灵配置隐患。
- **SSRF 防护与本地 Provider 路径边界补全**：
  - `ssrf.rs` 补充拦截 `0.0.0.0/8`、CGNAT `100.64.0.0/10`、`240.0.0.0/4`、组播/广播地址与 `fec0::/10`，同时显式豁免 TUN Fake-IP 网段（`198.18.0.0/16` 与 `2001:2::/64`）以保障 TUN 模式下远端订阅正常拉取；
  - `get_proxy_addr` 对 `proxy-providers.*.path` 执行 `canonicalize` 校验，严格限定仅读取应用数据目录内文件。
- **前/后端共享契约互测与假节点判定对齐**：
  - 新增共享契约测试集 `tests/contracts/fe-be-parity.json`，由 `vitest` 与 `cargo test` 同步互测节点过滤、半输入态、地区识别、广告/说明假节点识别、测速阈值（30 ms/5000 ms）、切点旧连接清理及深链订阅解析，并统一修复空名称/纯空白节点此前仅前端拦截、后端未拦截的分叉。
- **日志容错、前端并发一致性与静态门禁收紧**：
  - `get_clash_logs` 不再静默吞错，前端 `useLogData` 在 WebSocket 建连初始化阶段通过 `try/catch` 隔离瞬时失败以免中断实时日志流；
  - `closeStaleProxyConnections` 统一复用 `closeConnectionsByIds`（16 并发上限），修正端口校验提示文案为 `65535`，为 `showInFolder` 补齐 IPC 超时保护；
  - 抽取自愈复位与服务安装/启动公共流程，清理 `chain_logs`/`ScriptSyntax`/`ScriptMissingMain` 等历史死代码，补齐 `clash-verge-draft`/`clash-verge-logging` 的 workspace lint 继承并收紧 `Draft::with_data_modify` 锁作用域。

---

## v3.7.0

### 🛡️ 根治轻量唤醒期 UI 主线程死锁与全链路防卡死加固（BUG-428）

- **关闭默认/正式构建中的 `tauri/tracing` 同步阻塞特性**：
  - 将 `src-tauri/Cargo.toml` 中的 `tauri-plugin-devtools` 改为 `optional = true` 并收口至 `tauri-dev = ["dep:tauri-plugin-devtools"]` 特性门控，彻底消除 Cargo 特性统一导致正式 Release 产物意外启用 `tauri/tracing` 与 `tauri-runtime-wry/tracing`、使 `eval_script` 退化为同步阻塞等待主线程回包的隐患，并在 `notification.rs` 增设清单防回归单测。
- **全仓后端事件派发与窗口事件锁序加固**：
  - 将 `NotificationSystem::send_event`、内核升级进度推送（`core_updater`）与 `crates/tauri-plugin-mihomo` 全部 `.emit()` 调用统一经 `run_on_main_thread` 投递至 UI 主线程执行，消除后台线程持 `webviews_lock` 与主线程 `WindowEvent` 派发之间的 AB-BA 死锁竞态；
  - 清理 `lib.rs` `.on_window_event` 回调中冗余的 `get_webview_window` 查询，直接复用 `&tauri::Window`；将 `show_in_folder`/`open_antivirus_guide`/`open_web_url`/`get_auto_launch_status` 与 `get_confirmed_fake_proxy_names` 等含 Shell/注册表/磁盘读取的同步命令迁入 `async fn` + `spawn_blocking`，防止阻塞 UI 主线程。

### 🎯 路径控制过滤态自适应「断开匹配」（BUG-427）

- **按实时筛选子句精确断开匹配活跃流，避免误断未匹配连接**：
  - 在 `search-matcher.ts` 新增 `hasActiveFilterClauses` 与 `path-control.ts` 新增 `collectMatchingActiveConnectionIds`，复用 `matchesPathControlSearch` 精准提取匹配当前筛选条件且排除合成行/已关闭行的活跃连接 ID；
  - 路径控制操作按钮在输入有效筛选词后动态切换为「断开匹配」并经 `closeConnectionsByIds`（16 并发上限与逐 ID 容错）仅断开命中连接，无过滤条件时维持「断开全部」语义，并补齐 13 语种文案与单测。

---

## v3.6.9

### 🚀 自动更新端点切换为 GitHub Release 原子公开清单（BUG-426）

- **消除发版编译窗口期的更新清单提前暴露竞态**：
  - 将 `src-tauri/tauri.conf.json` 中的 `plugins.updater.endpoints` 从 `dev` 分支 `updater/app-update.json` 切换为 `https://github.com/qiu-yuxiao/clash-mini/releases/latest/download/latest.json`，并保留本地四处版本号同步校验；
  - 调整 `.github/workflows/release.yml` 编排顺序为 `publish -> update_dev`：在 `publish` 阶段先基于 Draft Release 中的安装包与 `.sig` 生成 `latest.json` 并上传至 Draft Release，随后调用 `draft=false` 将安装包与更新清单原子公开；公开后再于 `update_dev` 阶段将已发布的 `latest.json` 回填同步至 `dev` 分支 `updater/app-update.json`，确保 `<= v3.6.8` 旧版本客户端仍可平滑升级。

### 🛡️ 订阅解析与节点聚合边界加固（BUG-425 复核修复）

- **sing-box 容器与多形态 WireGuard / 链式路由补全**：
  - `containers.rs` 新增 sing-box 1.11+ `endpoints` 数组中的 WireGuard 端点解析；新增 `sanitize_singbox_detours` 清洗 `"direct"` / 策略组等非代理节点的悬空 `dialer-proxy`（同时保留有效节点间链式引用）；显式尊重 `utls.enabled: false`、在常驻 TLS 协议上于 `tls` 省略时默认补全 `tls.enabled`、`hysteria2` 省略 `server_port` 时由 `server_ports` 推导 `port`，并兼容 `headers.Host` 大小写及 WebSocket `max-early-data` / `early-data-header-name`。
- **URI 解析参数解码与端口跳跃兼容**：
  - `universal_parser/mod.rs` 拒绝空主机名（如 `hy2://pw@:443`、`vless://uuid@[]:443`）并扩展 WebSocket early-data 字段传递；`uri_modern.rs` 支持 Hysteria2 官方 `host:20000-30000` / `[IPv6]:443,20000-30000` 端口跳跃语法，并对 `vless` `flow`/`pbk`/`sid`/`fp`、`hysteria` `up`/`down`、`tuic` `congestion_control`/`udp_relay_mode` 执行百分号解码。
- **跨订阅 `proxy-providers` 聚合与直接粘贴持久化一致性修复**：
  - `enhance/agreements.rs` 与 `enhance/mod.rs` 合流为 `merge_profiles_proxies_and_providers`，共享节点重命名映射表：当 `proxy-providers.*.proxy` 指向具体节点时同步改写为防冲突新名称，并对跨订阅碰撞的相对缓存路径去重为 `./proxy_providers/<final_key>.yaml`；
  - `prfitem/mod.rs` 的 `from_url_direct` 在首次直接导入且尚无 `L_Direct_Imports.yaml` 时同样经 `merge_direct_import_mapping` 过滤，防止 `dns`/`rules`/`port`/`external-controller` 等控制字段落盘；
  - `prfitem/remote.rs` 增加单行校验防止多行文本被 WHATWG URL 解析拼接，前端 `use-profile-actions.ts` 增加无空白字符限制与规范化 `URL.href` 匹配以准确激活远端导入配置。

---

## v3.6.8

### 🌐 全面扩展订阅容器与节点协议兼容矩阵（BUG-425）

- **新增 sing-box JSON / SIP008 JSON 订阅容器支持与直接粘贴全格式打通**：
  - 统一订阅解析管道 `parse_subscription_payload` 在既有 Clash/Mihomo YAML、Base64 YAML 与多行 URI 列表基础上，原生支持 **sing-box JSON（`outbounds`）** 与 **SIP008 Shadowsocks JSON（`servers`）** 及对应 Base64 编码内容；
  - 订阅导入框、新手引导及剪贴板嗅探同步支持直接粘贴 **`clash://` / `clash-mini://` / `clash-verge://` 深链**、Clash YAML、sing-box JSON、SIP008 JSON、节点 URI 列表及 Base64 密文并自动激活。
- **补全 14 种 URI 分享链接与高频传输/安全参数**：
  - 所有 URI 协议头改为大小写不敏感匹配，新增 **`hy2://`**、**`ssr://`**、**`wg://`** 与 Shadowrocket/AEAD 格式 `vmess://` URI；
  - 修正 `vless://` gRPC 优先读取标准 `serviceName=` 并补齐 `xhttp`/`splithttp`/`httpupgrade`/`h2`/`http`/`allowInsecure`/`encryption`；补齐 `hysteria2://`/`hy2://` 端口跳跃 `mport`/`ports`、`hop-interval`、`pinSHA256`、`alpn`、`up`/`down`、`allowInsecure`；补齐 `trojan://` `ws`/`grpc`/`httpupgrade`/`reality`/`alpn`/`fp`、`ss://` SIP002 `plugin=`（`obfs`/`v2ray-plugin`/`shadow-tls`/`restls`/`gost-plugin`）与 `uot`、`anytls://` `fp`、`tuic://` `insecure`、`socks://` Base64 userinfo/TLS 及 `wireguard://` IPv6 `::/0` 双栈路由。
- **链式代理 `dialer-proxy` 与跨订阅 `proxy-providers` 规范化增强**：
  - `get_merged_proxies` 在节点重命名防冲突时同步改写引用节点的 `dialer-proxy` 字段；
  - `get_merged_proxy_providers` 跨订阅聚合 `proxy-providers` 并隔离键名冲突，`normalize_proxy_providers` 在保留 `health-check.lazy: true` 的同时自动清理指向已裁剪策略组的悬空 `proxy:` 字段。

---

## v3.6.7

### 🔍 全仓搜索框统一支持多关键词与/或/排除过滤（BUG-424）

- **统一前端多关键词检索解析真源，消除路径控制/日志页提示与行为不一致**：
  - 重构 `search-matcher.ts`（`parseFilterClauses`、`compileStringMatcher`、`extractPositiveSearchTerms`）并与 `node.ts::matchNodeFilter` 及后端 `match_node_filter` 收口为同一实现，统一支持空格 `AND`、`|`/`｜` `OR` 与 `-`/`!`/`！` 排除语法；
  - 路径控制 `matchesPathControlSearch` 改为整行拼接可见地址、原始 `host`、真实目标 IP 与 `process` 后匹配（支持跨字段 `AND` 与纯 `-` 排除），且继续严格隔离代理节点 `remoteDestination`；
  - 日志弹窗检索同步支持与/或/排除，并按正向关键词做多词高亮（自动忽略排除词）。

---

## v3.6.6

### 🎯 修复路径控制 `remoteDestination` 串扰导致的搜索误命中与纯 IP 代理目标错显（BUG-423）

- **统一路径控制真实目标 IP 真源，消除纯 IP 代理连接错显代理节点 IP**：
  - 在 `path-control.ts` 新增 `resolveConnectionDestinationIp`：严格优先读取 `metadata.destinationIP`，仅在出站叶节点明确为 `DIRECT` 时兜底 `metadata.remoteDestination`，避免 Mihomo 代理连接的代理节点服务器 IP 污染业务目标；
  - 新增 `formatPathControlAddress` 与 `formatPathControlCopyAddress`（同步支持 `[IPv6]:port` 格式与 `DOMAIN-SUFFIX` 精确复制），统一路径控制表格「链接目标」列、右键「复制连接地址」及左键详情弹窗的「主机」/「目标地址」展示。
- **对齐搜索过滤与规则目标匹配，防止无关连接串扰与误断活跃流**：
  - 新增 `matchesPathControlSearch` 接入路径控制搜索框：过滤范围与表格可见内容对齐（支持 `:port` 与 `*.根域名` 检索），不再无条件匹配代理连接的 `remoteDestination`；
  - 同步收口 `extractConnectionTarget`、`matchesConnectionTarget`、`findMatchingManagedRule` 与 `createDisconnectedRecordFromConnection`，防止代理域名连接在无 `destinationIP` 时因代理节点 IP 撞上自定义 `IP-CIDR` 规则而被误判或误断，并补齐前端回归单测。

---

## v3.6.5

### 🔗 修复 URL Scheme 冷启动吞链、轻量模式导入无反馈与 HKCU 注册表路径未加引号（BUG-420 / BUG-421 / BUG-422）

- **修复冷启动经 URL Scheme 拉起时吞掉订阅导入（BUG-420）**：
  - 在 `setup_deep_links` 同步采集 `std::env::args().skip(1)` 与 `app.deep_link().get_current()` 中的 `clash:` / `clash-mini:` / `clash-verge:` 深链并去重暂存，待 `resolve_setup_async()` 完成配置与核心初始化（`resolve_done()`）后顺序消费导入，同时对静默启动深链冷启动抑制泛化静默提示；
  - 公共 `resolve::resolve_scheme` 入口统一等待 `wait_for_resolve_done()` 消除早到热启动与 `on_open_url` 初始化竞态，`server.rs` 转发逻辑同步支持多参数遍历与大小写无关协议匹配。
- **轻量模式与无可见窗口下补齐 13 语种 Win32 原生托盘气泡反馈及入口日志（BUG-421）**：
  - 将脱敏后的深链入口日志由 `debug` 提升至 `info` 并记录导入成功 `uid` 与订阅名；
  - 当主窗口处于轻量模式、未就绪、隐藏或最小化态时，通过原生 `Shell_NotifyIconW(NIF_INFO)`（支持 `NIIF_INFO` / `NIIF_ERROR` 与 13 语种文案，错误详情经 `mask_url` 脱敏及长度收敛）向用户即时反馈导入成败。
- **修正运行期 HKCU URL Protocol 注册表引号与规范值（BUG-422）**：
  - `init_scheme` 写入 `HKCU\Software\Classes\{clash-mini,Clash}\Shell\Open\Command` 时为可执行路径统一加上双引号（`"<exe>" "%1"`），并将 `URL Protocol` 键值规范为空字符串 `""` 与安装包 `HKLM` 保持一致。

---

## v3.6.4

### 🎯 代理方式升级为「添加规则」（支持直连/封锁）& 路径控制右键支持整站根域名切换（BUG-419）

- **「添加网址」正式更名为「添加规则」并支持三态目标选择**：
  - 设置页左侧「代理方式」第三档由「添加网址」更名为 **`添加规则`**（13 语种全量同步，保持既有配置文件 `'addurl'` 兼容）；
  - 弹窗顶部新增 **`[ 代理 | 直连 | 封锁 ]`** 3D 三选一滑块，提交后自动即时断开匹配的新规则存量活跃连接；
  - 新增 `extractRegistrableDomain`（支持 `.co.uk` / `.com.cn` / `.co.jp` / `.github.io` 等多级后缀并拦截裸公共后缀）与 `buildQuickRuleFromInput`：输入 **裸根域名**（如 `oracle.com`、`oraclecloud.com`）或 **`*.` 通配前缀** 自动生成整站 `DOMAIN-SUFFIX` 规则，而具体子域名（如 `play.googleapis.com`）继续严格生成精确 `DOMAIN` 规则。
- **路径控制右键菜单顶部新增「仅此域名 / `*.根域名`」二选一开关**：
  - 右键任意域名连接时默认锁定 **`仅此域名`**（彻底保护 `play.googleapis.com` 等单点封锁绝不扩散）；
  - 需要对多子域名站点（如 Oracle）整站直连/代理/封锁时，轻点顶部 **`*.根域名`** 后再选对应动作即可一键下发 `DOMAIN-SUFFIX`、自动合并清理下方零散子域名历史规则，并立即断开重连所有匹配子域连接。

---

## v3.6.3

### 🔀 路径控制「链接目标」表头内嵌活跃/已关闭开关与封锁项独立归档（BUG-418）

- **「链接目标」表头同行右侧新增 3D 二选一开关（`活跃 / 已关闭`）**：零额外占用纵向行高，点击开关自动隔离表头排序事件，并在空列表或空搜索状态下始终保持表头与开关可用，方便随时在两视图间切换。
- **活跃连接彻底纯净，封锁规则（`REJECT`）与历史死链归入「已关闭」并固定置顶**：
  - **活跃 (`Active`)**：仅展示此时正在联网的实时 `直连 / 代理` 连接；
  - **已关闭 (`Closed`)**：固定置顶所有 `Merge` `封锁 (REJECT)` 规则（即使重开软件也可一眼定位并右键「恢复默认路由」解封），其后依次展示手动 `已断开` 记录、当前无流量的闲置自定义规则，以及按目标去重的近期自然结束连接。
- **完善 13 语种翻译与前端回归单测**：补齐日/韩/德/西/土/印尼/阿/波斯/鞑靼语等 9 语种的「活跃 / 已关闭」本地化标签，并更新 `path-control.test.ts` 分区与置顶断言。

---

## v3.6.2

### 🛡️ 备用测速防替考、服务模式自动对账、客户端升级断点续试与订阅失败多语种收口（BUG-416 / BUG-417）

- **封堵备用测速 URL 误赦免死节点与冷启动伪宽限期（BUG-417）**：
  - 修复主测速 URL 全超时后仅同组其他节点通过备用测速 URL（`gstatic`）时，原断流活跃节点被误判为 `NoAction`“替考免死”的缺陷：`is_active_excused_by_primary_distortion` 严格要求当前活跃节点自身在备用 URL 取得有效延迟方免于判死，否则同步向 UI 标红并照常推进切点裁决；
  - 守护首次观测到活跃节点（`None -> Some`）不再开启伪 `20s` 节点切换宽限期，且冷启动 `select=false` 纯测速实证持久节点超时而同组另有可达候选时立即预置第 1 次失败并按 `3s` 间隔二次复核（恢复即保活、再败即切换）；
  - 为 `start_with_existing_service` 的 `start_clash` IPC 补充 3 次短退避重试，并在 `CoreManager` 新增 `reconcile_running_mode_if_needed`，探测到系统服务与内核管道已在线而运行态仍为 `NotRunning` 时自动对账恢复 `RunningMode::Service`。
- **加固客户端自升级下载链路与可观测性（BUG-417）**：
  - `checkClientUpdateWithFallback` 优先经本地混合端口代理检查更新，失败时自动回退直连/系统代理；`downloadAndInstallClientUpdateWithRetry` 在 `Finished` 前发生断流自动退避重试最多 3 次，全部重试与失败详情均通过 `frontendLog` 持久化写入 `latest.log`。
- **统一订阅失败多语种通知、独立 TUN 网卡事件窗口及消除监视子模块互引（BUG-416 / BUG-417）**：
  - 修复订阅三阶段下载全败的错误返回与前端消费路径：后台定时更新失败发送 `update_failed_even_with_clash` 通知并触发 `timer.rs` `2` 分钟快重试，手动更新直接复用 13 语种 `withClashProxyFailed` 前缀呈现脱敏错误详情（消除硬编码中文与死代码）；
  - 为 `[TUN] default interface lost/changed` 设立独立 `300s`（`TUN_EVENT_MAX_AGE_SECS`）有效回溯窗口与 `60s`（`TUN_INTERFACE_CHANGED_TTL_SECS`）待复核信号自动过期上限，并将 `NodeStatus` 上收至 `module/monitor/mod.rs`，彻底消除 `observer` 与 `verdict` 的双向循环依赖；同步校准前端/架构文档及 `Changelog.md` 模块命名记录。

---

## v3.6.1

### 🛡️ 代理建连握手超时盲区自愈、网卡切换免测突破与订阅/诊断/观测性收口（BUG-415 / BUG-416）

- **代理建连/握手超时突发即时突破免测缓存 & 补齐稳态观测摘要（BUG-415）**：
  - 在 `monitor` 守护链路新增零常驻 WebSocket、零管道占用的代理建连失败突发追踪器（`Service` 模式按字节偏移增量读取 `service_latest.log` 并兼容截断轮转，`Sidecar` 模式由标准输出/错误流直喂），精准识别 `dial PROXY ` 握手/会话/超时错误；当 `30s` 窗口内累计 `>= 3` 次失败（`60s` 冷却）时，立即突破 `Flowing`（`1800s`）/ `Idle`（`900s`）免测缓存发起一轮 `probe_metrics_group` 体检复核（切点仍遵循连续 2 次判死 / 间歇黑洞统一裁决）；
  - 补齐启动期 `select == false` 纯测速完成的 `info` 级摘要日志与后台守护线程每 `600s` 一次的零额外 IPC 稳态健康摘要日志，并校准 `PROXY__METRICS` 与 `HISTORY_FALLBACK_MAX_AGE_MS` 相关注释。
- **修复订阅更新失败误判成功与快重试失效、补全崩溃转储采集范围及 TUN 网卡切换/断网即时复核（BUG-416）**：
  - `perform_profile_update` 与 `update_profile` 在三阶段下载全败或配置校验失败时严格返回 `Err`（仅后台非轻量定时触发时发送后端通知，前端手动更新不再误弹成功提示或重载未变配置），恢复 `timer.rs` 的 `2` 分钟失败快重试闭环；
  - `diagnostics.rs` 采集 Windows WER Application 崩溃事件与 `%LOCALAPPDATA%\CrashDumps` 转储清单时统一覆盖现行 `clash-mini`、`mini-mihomo`、`clash-verge-service`、`verge-mihomo` 与 `msedgewebview2`；
  - 后台守护日志解析识别 `[TUN] default interface lost/changed by monitor`：发生物理断网或默认网卡切换时立即清零 `LAST_FLOWING_TRAFFIC_AT` 并跳过 `60s` 在线免探窗口，`changed` 额外在 `60s` 冷却外触发一次活跃节点实拨复核。

### 🧱 全栈核心大模块内聚化拆分重构（零行为变更）

- **Rust 后端模块化拆分**：将超长单文件按职责拆分为高内聚子模块——`module/monitor/`（`daemon`、`verdict`、`probe`、`auto_select`、`connections`、`observer`、`tests`）、`enhance/`（`agreements`、`dns`、`tests`）、`utils/node/`（`filter`、`fingerprint`、`verify_store`、`tests`）、`utils/network/ssrf.rs`、`config/prfitem/`（`remote`、`tests`）、`core/core_updater/`（`pe_verify`、`tests`）与 `utils/resolve/window/`（`resize`、`tests`）。
- **React 前端布局、引导与皮肤样式解耦**：瘦身 `_layout.tsx` 主外壳并拆出 `useProfileActions`、`useProxyModeActions`、`SettingsDrawer`、`ProfileContextMenu`；提炼三处输入框共用的 `<InputContextMenu>` 组件；将首次运行引导拆分为 `first-run-guide-dialog/` 子步骤组件、弹窗组拆分为 `dialogs/` 独立弹窗文件、控件皮肤样式拆分为 `utils/button-styles/` 子模块。

---

## v3.6.0

### 🛡️ 内核缺管秒级自愈重启、间歇性黑洞节点滑窗逃生与故障旧死链精准清理（BUG-411 / BUG-412）

- **根治内核进程意外消失时自愈空等近 4 分钟问题（BUG-411）**：在 `tauri-plugin-mihomo` 新增零句柄侵占的 `is_named_pipe_server_missing`（精准区分 `os error 2` 管道缺失与繁忙阻塞），结合 `CoreManager::should_expect_core_pipe_alive()` 与 `500ms` 二次确认防抖后立即触发 `restart_core()` 秒级恢复；同时 `ApiChannelDown` 通道复核仍不可达时跳过无效 30 秒 `wait_for_clash_ready()` 空等，稳态 `NoAction` 恢复时同步清零告警计数。
- **根治间歇性黑洞节点长流卡死不切点及切后死链滞留（BUG-412）**：`evaluate_failover` 全阶段在同组已有 `>= 3` 个真实节点通过主测速 URL 时跳过冗余备用 URL 复核，避免单点坏节点借第 3 次压线逃生；新增 `600s` 间歇黑洞滑动窗口累计裁决（窗口内 `>= 2` 次独立 `ShouldFailover` 故障周期直接切离），并在确认切离故障旧节点后精准断开滞留其上的 `PROXY` 存量长连接，让 HTTP/2 / gRPC 长流即时在新健康节点重建恢复。

### 🔒 全项目验收安全加固、生命周期防覆盖与工程清理（BUG-413 / BUG-414）

- **诊断包敏感字段补齐与内核热更新强制 SHA-256 校验及沙箱收口（BUG-413）**：
  - 诊断导出（`diagnostics.rs`）在 `SENSITIVE_KEYS` 与日志正则 `LOG_SENSITIVE_KV` 补全 WireGuard `pre-shared-key` / `preshared-key`、`private-key-passphrase`、`short-id`、`obfs-param`、`protocol-param` 等协议凭据脱敏与单测；
  - 内核在线升级（`core_updater.rs`）消费 GitHub Release API 原生 `asset.digest`（`sha256:...`）及 `size` 字段实行 **Fail-Closed** 校验（无有效 SHA-256 摘要或哈希不符一律拒绝升级，移除 `stop_core` 前冗余启动分支），强制锁定 `https://github.com/MetaCubeX/mihomo/releases/download/` 下载源并限制 `100 MiB` 下载上限与 `150 MiB` 解压上限；
  - `IVerge::get_valid_clash_core` 与 `patch_config` 在运行期强制收敛 `clash_core` 为白名单 `"mini-mihomo"`；Tauri `desktop.json`/`migrated.json` 平台收口为 `windows`，`fs:scope` 收紧至 `$TEMP/**` 并显式拒绝 `$APPDATA/cores/**`。
- **自启计划任务双态迁移、单实例独占校验、选点任务托管与构建净零告警（BUG-414）**：
  - `autostart.rs` 结合 `%SystemRoot%\System32\Tasks\` 存续检测写入 `done`/`pending_admin` 双态标记避免永久跳过管理员计划任务，并在 `installer.nsi` 安装/卸载段静默清理历史计划任务；
  - `server.rs` 修正 Windows 单实例独占绑定注释、新增 `--silent` 专用 `/commands/ping` 探活路由并校验响应状态，遇瞬时释放窗口执行 `3 × 150ms` 短退避重绑；
  - `lifecycle.rs` 托管 `SELECTION_ENSURE_HANDLE`（新派发与停核时即时 `abort()`）并联动 `current_manual_switch_epoch()` 手动切点退让，`monitor.rs` 为 `ALERT_DIALOG_OPEN` 补齐 `scopeguard::defer!` 复位守卫；
  - 清理孤立失效的 `Twemoji.Mozilla.ttf` 字体引用告警，校准 `ipc.rs` 默认连接池注释与 `config.rs` 陈旧 TODO，并完成历史版本 `BUG-392` ~ `BUG-410` 的人工确认归档。

---

## v3.5.9

### 📈 宽窄窗统一自适应实时流量曲线 & 彻底清理遗留大盘/Worker 管线（BUG-410）

- **根治宽窗口流量曲线图消失并升级三层随宽自适应表现（BUG-410）**：移除跨 `285px` 断点卸载重建的大盘组件切换分支与重复 `useVisibility()` 订阅，宽窄窗口统一复用单一高灵敏分段对数实时曲线 `TrafficGraph`（彻底根除双异步可见性闭包丢数据、`2500ms < 3000ms` 过期门闩跳过首绘与固定留白挤压）；同时兼顾**手动拖拽边框**与**点击最大化/还原**两种改宽路径，窄窗（`≤285px`）呈极简 `30s` 双参考线，宽窗（`>285px`）经同帧非中断重绘平滑延展为 `30s → 60s` 时间跨度并自动叠加垂向渐变面积填充、`1M`/`10K`/`100B` 对数网格刻度与 `10s` 纵向时间网格，修复矮窗拉宽底栏伸缩退让。
- **清除上游遗留图表与后台 Web Worker 冗余代码**：彻底移除 `enhanced-canvas-traffic-graph.tsx`、`use-traffic-monitor.ts`、`traffic.worker.ts`、`traffic-sampler.ts` 及死类型/常量，前端源码净削减近 2,000 行并实现零后台流量 Worker 开销。

---

## v3.5.8

### 🛡️ 根治重载/重启命名管道假死、消除主锁同步阻塞与 TUN 服务三连启停风暴（BUG-406 ~ BUG-409）

- **根治跨双 Tokio 运行时命名管道连接池错位与超时句柄泄漏（BUG-406）**：`IpcConnectionPool` 升级为按 `tokio::runtime::Id` 物理分桶隔离（杜绝 `DAEMON_RUNTIME` 与 `tauri::async_runtime` 跨 IOCP 交叉借用管道句柄），`conn_driver` 严格同源绑定当前运行时并在 `IpcConnection::drop` 时自动 `abort()`，确保请求超时、异常与清池均在 `0ms` 释放底层 Win32 命名管道句柄；`reload_config` 补齐前后双向清池，`disconnect` 在本地命名管道下 `0ms` 即时释放，`stop_core_inner` 停核前同步清理全部常驻 WebSocket 管道句柄。
- **选点对齐移出排他命令锁 & 错峰平抑重载瞬间 IPC 洪峰（BUG-407）**：`ensure_proxy_group_selection` 改为带代际号 `SELECTION_ENSURE_EPOCH` 自取消的后台异步收敛（`120ms` 稳态缓冲、`250ms` 轮询、`12s`/`10s`/`15s` 有界预算），彻底消除 `apply_config` / `restart_core` / `core_updater` 持锁同步长等待；去重 `Handle::refresh_clash()` 冗余代理刷新与外层重复广播，移除 `restart_core` 抢跑拨测唤醒，并将前端多路 WebSocket 重连错峰至 `400ms + 45ms × N`。
- **消除首次开启 TUN 三连内核重启风暴与 Session 0 孤儿抢占（BUG-408）**：系统服务安装/启动就绪后若当前处于非 Service 模式立即清理服务自启残留的 `LocalSystem` 内核进程；前端 `installServiceAndSync` 仅负责提权装服务并刷新状态，交由 `patchVerge` 一次性原子完成 `Sidecar -> Service` 切换；NSIS 安装/卸载脚本改为优先通过 `SimpleSC::StopService` 优雅停服，消除 SCM Event ID `7031` 异常终止日志。
- **修复全局 `Merge.yaml` 二次合并与快捷路由保存重复热重载（BUG-409）**：`enhance` 仅在配置显式指定非 `"Merge"` 专属合并项时加载局部合并文件；`save_profile_file` 对全局 `"Merge"` 恒判生效，前端快捷路径控制仅在保存未直通生效时兜底调用 `enhanceProfiles`。

---

## v3.5.7

### 🔒 根治内核启动/重启/重载后排除地区节点短暂落位并残留连接 & 全栈瘦身精简（BUG-404 / BUG-405）

- **根治 `select` 组无静态 `now` 导致过滤排除节点短暂接管与连接滞留（BUG-405）**：
  - **0ms 合规落位与禁旧缓存复活**：全链路将运行时 `profile.store-selected` 收敛为 `false`（以 `profiles.yaml` 与过滤配置为唯一真源，阻断 `cache.db` 复活过滤前旧选点）；在 `enforce_mini_agreements` 与 `generate_file(Run)` 落盘前自动调用 `promote_preferred_proxy_first` 将符合用户过滤词（如 `-香港 -台湾`）的持久选点或合规子集首节点提前至 `PROXY.proxies[0]`，使内核启动/重启第 0 毫秒直接命中合规出口而非订阅原始首节点。
  - **全生命周期统一保障与越界连接精准清理**：抽取共享 `resolve_desired_proxy_selection` 与 `ensure_proxy_group_selection` 统一覆盖 `start_core`、`restart_core`、`apply_config`（`reload_config`）与内核升级全路径（即使快照为空或目标被排除仍自动落回合规子集并同步持久化），并在收尾及后台守护 `NodeMigration` 迁出后立即调用 `close_excluded_proxy_connections` 清理任何滞留在已排除节点上的代理长连接；`evaluate_failover` 同步补齐活跃出口越界即时迁移检测。
- **全栈死代码剥离、编译器 `dead_code` 门禁开启与设计书去历史化精简（BUG-404）**：移除 `#![allow(dead_code)]` 永久开启 Rust 全仓静态死代码检测，清理零消费 IPC（`get_runtime_config` / `uninstall_service`）与冗余前端 `visibilitychange` 主动拨测器，并将代码注释与《开发设计书》精简为现态工程契约，净削减代码与文档冗赘逾 1,300 行。

---

## v3.5.6

### 🪶 全面削减后台与唤醒冗余探测信号（BUG-399 ~ BUG-403）

- **关闭内核自治盲测定时器并拉长被动证活免测窗（BUG-399）**：`PROXY__METRICS`（`url-test`）与订阅自带 `proxy-providers.*.health-check` 统一收敛为 `lazy: true`（`interval: 1800`），彻底消除无人用网时 Mihomo 每 5 分钟后台自治全组拨测；`monitor.rs` 结合被动流量证活（`Flowing`）免测上限延展至 `30 分钟`（`1800s`，同步调整前端 `HISTORY_FALLBACK_MAX_AGE_MS = 45 分钟`）、空闲期 `15 分钟`（`900s`），大幅降低后台握手指纹与功耗。
- **后台定期 HTTPS 验真排除普通死节点且“够用即止”（BUG-400）**：`HTTPS_VERIFY_INTERVAL_SECS` 由 `180s` 放宽至 `600s`（10 分钟）；新增 `should_run_periodic_https_verify` 门控，过滤掉普通离线/超时节点，不再让全组健康节点每 3 分钟陪跑；且当活跃节点已验真且当前过滤子集已有 `≥ 3` 个已验真 `Alive` 备用节点时自动跳过后台周期探测（选点缺候选时仍由「选点前置验真」即时兜底）。
- **单节点目标主 URL 正常时智能免打备用 URL（BUG-401）**：单点延迟点测及后台首次体检失败时，若同组已有 `≥ 3` 个真实节点通过主测速 URL 正常响应（证实主测速地址与全局通路未失真），不再对全组重打第二轮备用 `gstatic` URL 复核（二次判死前确认及多节点全灭场景完整保留备用地址防失真能力）。
- **消除窗口关/唤冗余拨测、传递过滤子集复用缓存并移除 10 秒二次补测器（BUG-402）**：关窗进入轻量模式不再触发额外的健康体检唤醒；轻量化唤醒及切回前台（`visibilitychange`）时若当前活跃出口已具备新鲜有效延迟则实现零拨测秒开展示，仅在延迟缺失或过期时传过滤子集复用后端 30s 快照缓存发起单次静默更新；移除历史遗留的 `10s` 前端二次补测定时器。
- **物理网络 `TCP:53` 探针结合活跃流量证活与单路优先（BUG-403）**：`60s` 内观测到活跃代理连接存在真实下行回包（`Flowing`）时直接证实物理在线并跳过公网 `TCP:53` 探针；需探测时优先单路直连 `223.5.5.5:53`（`250ms`），仅失败或超时后再并发回退其余目标。

---

## v3.5.5

### 🛡️ 轻量模式防误杀指南直链 `.txt` 文档并补齐 360 双引擎 3 文件白名单（BUG-398）

- **补齐 360 高内存/智能加速二次清理白名单**：经对 360 性能引擎（`360perfoptm2.dll`）实证分析，除监控关窗残留的机制一（`DoOptmGroupResidual` → `netmon\whiteinternal.ini`）外，高内存占用或智能加速/游戏模式触发的机制二（`FastOptm` / `DoOptm` / `FastOptmForGameMode`）即使在主窗口开启时也会强行清理进程，且仅读取同目录 `netmon\useroptm2.ini` 与 `netmon\useroptm_game2.ini` 中的 `check=0` 标记。指南现已完整覆盖在 Windows 安全模式下一次配齐上述全部 **3 个底层 `.ini` 白名单文件**（`[clash-mini.exe]`、`[clash mini_0]`、`[mini-mihomo.exe]`）的根治步骤。
- **帮助菜单直开随包 `轻量模式防误杀指南.txt`（移除自绘二级弹窗）**：将完整指南随安装包/便携包同步释放至程序同级目录（`轻量模式防误杀指南.txt`）；点击顶栏 `?` 帮助菜单中的「🛡️ 轻量模式防误杀指南」时不再弹出应用内二级对话框，而是直接调用系统默认文本查看器打开该 `.txt` 文档，既精简前端体积又方便重启前保存对照。

---

## v3.5.4

### ⚡ 闪电图标与 F4 纯测速免打扰升级（BUG-397）

- **看延迟不换节点、不断长连接**：将节点列表顶部闪电图标 `⚡` 与 `F4` 快捷键调整为「仅刷新当前可见列表各节点的毫秒延迟」模式——不再顺带切换当前正在使用的节点，也绝不会中断任何正在进行的下载或 HTTP/2 长连接。
- **完整保留主动优选与清连接能力**：在顶部过滤框输入关键词（停止输入 700ms 或按 `Enter`，如 `-香港` / `日本|新加坡`）自动择优切换、按 `F1` 执行全量优选切换，以及点击节点卡片或顶栏节点胶囊切换时，仍按用户主动切点策略优选并即时清理旧节点上的存量代理连接。

---

## v3.5.3

### 🎯 前台手动切换立即切转存量代理连接 & 路径控制详情直显「代理节点」（BUG-396）

- **前后台分离：前台显式切点立即生效、后台自愈继续零断流**：保持后台 15 秒健康监测自愈与冷启动热切换“不断任何存量长连接”的不变式（保护下载与长流不被后台打断）；同时全面升级全部 4 类前台用户主动操作入口（节点列表点击、顶栏活跃节点胶囊点击轮换、过滤框输入 / `F4` / `F1` 自动选点、顶栏异常胶囊在线重测），切换成功后即时精准清理 `PROXY` 组中仍挂在非当前目标节点（含多跳前历史节点）上的存量代理长连接，彻底解决 Antigravity 等 HTTP/2 长连接软件粘滞在受限地区旧节点的问题，同时零误伤国内 `DIRECT` 直连与同节点连接。
- **路径控制左键详情直显实际出口节点与「旧节点连接」标示**：在设置面板右侧「路径控制」表左键点击任意条目的详情弹窗中，紧接「主机」正下方新增 **「代理节点」** 一行（13 语种全覆盖），直白展示当前连接实际走的节点名称（直连显示 `DIRECT`、封锁显示 `REJECT`）；若该连接仍驻留在后台切换前的历史旧节点上，还会醒目标注 `（旧节点连接）`，搭配底部「关闭连接」按钮一眼排查与精准处置。

---

## v3.5.2

### 🔒 物理隔离后台守护运行时与根除高负载轻量唤醒连环死锁（BUG-394）

- **守护任务物理隔离出 Tauri 默认线程池**：在 `async_handler.rs` 新增独立的 2 线程守护 Tokio 运行时 `DAEMON_RUNTIME`（`spawn_daemon` / `spawn_daemon_supervised`），将 `monitor.rs`（15 秒健康监测与断流自愈）与 `server.rs`（`127.0.0.1:33335` 单实例/PAC 本地服务）全面迁入守护运行时（同步将单实例客户端探测超时放宽至 `1500ms`），即使 CPU 长期 100% 满载导致前端 UI 建窗饥饿，后台自动切点与单实例通信依然独立推进。
- **原子 `HWND` 管理、12 秒建窗超时回滚与零阻塞 Win32 直查**：`resolve/window.rs` 引入原子窗口句柄 `MAIN_WINDOW_HWND`（`WM_NCDESTROY` 及 `destroy_main_window` 自动复位），并将无边框样式剥离、外框校准与 `SetWindowSubclass` 钩子安装统一收拢至 `run_on_main_thread`（带 `12s` 异步超时与 `cleanup_timed_out_main_window` 销毁回滚）；`window_manager.rs` 全面以 Win32 原生直查（`IsWindow` / `IsWindowVisible` / `IsIconic` / `GetForegroundWindow` 叠加 `tray/mod.rs` 原子焦点缓存、`EnumDisplayMonitors` + `GetMonitorInfoW` + `GetDpiForMonitor`）替代会跨线程阻塞等待主线程的 Tauri Getter，彻底切断线程互锁死链，并为 `NotificationSystem::send_event` 增设 `is_main_window_ready()` 守卫。

### 🛡️ 新手引导瘦身、「轻量模式防误杀指南」重构与「静默启动」全场景静默进托盘（BUG-395）

- **全场景静默启动免露窗防误杀闭环**：新增 `lightweight::should_enter_silent_tray_on_launch()`（配合纯函数 `has_real_profile_items()`），只要已启用「静默启动」且存在真实订阅/本地配置，无论开机自启（`--silent`）、手动双击图标冷启动还是轻量态/运行态再次点击图标唤醒（`/commands/visible`），一律直接维持轻量模式驻留系统托盘而不创建或弹出主窗口，从根源避免被 360 记录为“开窗→关窗残留”（仅首次无配置仍开窗引导；手动启动时通过 `Tray::notify_silent_running()` 弹出原生 Win32 `NIF_INFO` 托盘气泡提示，左键点击托盘图标随时打开主界面）。
- **新手引导精简化与「轻量模式防误杀指南」双方案重构**：移除 `FirstRunGuideDialog` Step 2 冗余的安全软件引导卡片；将顶栏 `?` 帮助菜单条目升级为「🛡️ 轻量模式防误杀指南」，同步重构 `AntivirusWhitelistDialog`、全部 13 语种 `layout.json` 与 `docs/antivirus-whitelist.md`——阐明 360 在高负载下清理曾露窗进程的原因，并提供「一键开启静默启动（全程不露窗 + 误杀重开静默恢复，附日常避开开窗提示）」与「Windows 安全模式修改 `whiteinternal.ini` 硬白名单（附路径与追加条目一键复制）」两条清晰方案。

---

## v3.5.1

### 🎯 根治节点过滤框输入排除词（如 `-香港`）时的输入法抢跑与在途竞态漏切（BUG-392）

- **中文 IME 组词缓冲与半输入算子防抢跑**：`BaseSearchBox` 新增 `isComposingRef` 与 `composingText` 本地缓冲，在中文输入法组词期间（`onCompositionStart` ~ `onCompositionEnd`）平滑维护输入框显示而不向外派发拼音中间态（如 `"-x"`）；`src/utils/node.ts` 新增 `hasEffectiveFilterTerm` 与 `isIncompleteFilterInput` 供 `ProxyHead` 跳过孤立算子或末尾悬空算子（如 `"-"`、`"!"`、`"日本 -"`、`"日本|"`），彻底消除敲入 `-` 后选词停顿误触发全量 5 秒拨测的抢跑源头。
- **头部过滤同步落盘、在途尾部重测队列与后端切换前过滤门检**：`use-head-state.ts` 导出 `flushHeadStatePersist` 在 `F4` / `Enter` / `F1` 选点前立即冲刷 `filterText` 至后端；`ProxyGroups::handleCheckAll` 新增过滤词变更尾部重测队列（`pendingRecheckGroupsRef`）与有限次 `AUTO_SELECT_BUSY` 自动续试，确保在途探测期间提交的新过滤子集绝不被静默丢弃；后端 `monitor.rs` 抽出 `select_fastest_candidate` 在执行 `select_node_for_group("PROXY", ...)` **切换之前**实时重读最新 `filter_text` 淘汰越界候选（整批越界时安全中止过时切换），并补齐双端回归单测。

### 🛡️ 新手引导与安全软件白名单指引明确信任区目标路径及 13 语种文案对齐（BUG-393）

- **明确列示信任区目录与双可执行文件**：全部 13 个语种的 `layout.components.antivirus.brief`（新手引导第二步）与 `antivirus.how`（白名单说明弹窗）及 `docs/antivirus-whitelist.md` 均明确写明将安装目录（默认 `C:\Program Files\Clash Mini\`）或其中的 `clash-mini.exe` 与 `mini-mihomo.exe` 加入信任区，并为 `FirstRunGuideDialog` 与 `AntivirusWhitelistDialog` 正文补充 `overflowWrap: 'anywhere'` 防止 `271px` 窄窗长路径溢出。
- **清理 10 语种历史残留看门狗文案**：同步将 `ar`、`de`、`es`、`fa`、`id`、`jp`、`ko`、`ru`、`tr`、`tt` 的安全软件说明更新至现行「轻量模式销毁 WebView2 + 托盘与内核后台驻留」真实架构描述，并完成已验收 `BUG-388` ~ `BUG-391` 的历史归档。

---

## v3.5.0

### 🩺 后台测量组自然周期激活与连续性自愈防竞态边界加固（BUG-388）

- **激活测量组自然保鲜与有流量免打扰防线**：`enhance/mod.rs` 为隐藏 `PROXY__METRICS`（`url-test`）组显式注入 `lazy: false`，确保无直连流量经过时测量组仍按 300 秒周期持续更新测量结果；`node.rs` 新增 `HTTPS_VERIFY_MIGRATE_MIN_FAILS = 2` 收紧活跃节点验真迁移门槛，并将 `has_colon_quota_or_date` 空白判断对齐全 Unicode（支持全角空格 `\u{3000}`）；`monitor.rs` 新增 `should_allow_https_migration`（`ActiveTrafficState::Flowing` 有真实下行流量期间严禁切节点或发起即时 HTTPS 验真）与 `HTTPS_VERIFY_ALL_FAILED_BACKOFF_SECS = 600`（主/备 HTTPS 验证地址全灭时进入 10 分钟退避冷却），同时复用 `constants::timing::NODE_DELAY_MAX_MS` 消除重复常量并清理冗余 `INTERNAL_CONTROL_TIMEOUT_MS`。
- **逃生通道、API 恢复保活、手动切点防覆盖与子集边界锁死**：`monitor::self_heal_subject_to_switch_rate_limit` 对确证已死的 `ConfirmedDead` 豁免切换速率上限截断（避免卡死在死节点）；`should_keep_alive_on_api_recovery` 在 `ApiChannelDown` 触发自愈前若发现内核 API 已恢复且现出口仍健康（`Alive`），直接保活现状并复位双失败计数；引入 `MANUAL_SWITCH_EPOCH` + `AUTO_SELECT_MANUAL_PREEMPTED` 与 `AUTO_SELECT_BUSY` 一同作为良性让路，杜绝后台选点结束后覆盖用户期间手动切换的新节点；`lifecycle::pick_subset_fallback_node` 限定仅当 `filter_text` 为空时才允许全局兜底，彻底杜绝非空过滤下越界切出筛选子集。

### ⌨️ 输入焦点测速快捷键直达与新手引导全协议导入支持（BUG-389）

- **过滤框等编辑焦点直通 F1 / F4 测速**：调整 `disable-webview-shortcuts.ts` 调度顺序，在无弹窗遮挡、非 IME 组词及非长按连发前提下于 `isEditableTarget` 判断前优先响应无修饰 `F4`（测当前列表）与 `F1`（全量优选），同时继续严格保持 `Ctrl+F` 聚焦保护与 `Alt+F4` 系统零拦截。
- **新手引导全协议节点导入与重开偏好保护**：`src/utils/node.ts` 导出 `SUPPORTED_NODE_URI_SCHEMES`（涵盖 `vmess://` / `vless://` / `ss://` / `trojan://` / `hysteria2://` / `hysteria://` / `anytls://` / `tuic://` / `wireguard://` / `socks5://` / `socks://`）与 `isSupportedSubscriptionOrNodeInput` 统一校验单条 `http(s)://` 订阅及单/多行节点 URI（同步放通剪贴板自动识别），去除 GitHub Star 卡片及按钮的重复 `⭐` 前缀，并限定仅首次新手引导导入成功时自动启用系统代理（从帮助菜单重开导入不再覆盖用户既有代理偏好）。

### 🛡️ 订阅误删二次确认弹窗、物理断网防盲切与全界面 13 语种完善（BUG-390）

- **订阅操作防呆与断网保活交互**：`ProfileImportCard` 为行内刷新/删除图标按钮补充 `Tooltip` 与 `aria-label`；无论点击行内删除图标还是右键「删除配置」，统一接入 `LayoutDialogs` 窄窗 3D 二次确认弹窗（复用 `profiles.modals.confirmDelete`）防止误删唯一订阅；`ActiveNodeCard` 断网警示胶囊在物理断网（`network_health::offline`）点击重测时传 `select = false` 仅探活刷新延迟而不触发切点。
- **全语种文案收敛与残缺 Key 清理**：将 `_layout.tsx` 启动连续重试失败英文硬编码提示收敛为 13 语种 `layout.notices.profileActivationFailed`，同步优化全语种新手引导错误提示、`F4/F1` 测速提示与节点过滤语法占位符，并清理 `settings.json` 中 3 个零引用废键。

### 🧹 历史死代码/冗余依赖彻底清扫与六合一设计文档全量对齐（BUG-391）

- **前后端及仓库瘦身净化**：移除误追踪的 `src-tauri/.agents/` 审计中间产物、17 个零调用后端命令及辅助函数、4 个冗余 Rust 依赖（`network-interface`、`gethostname`、`tokio-rustls`、`rust_iso3166`）与 `src-tauri` 侧 `criterion` 开发依赖；清理前端 zero-usage IPC 封装（`openCoreDir`、`openLogsDir`、`uninstallService`）与废弃原型 `resize-geometry.ts`，并将 `BUG-386` 与 `BUG-389` 前端单测统一收敛至 `src/utils/window-resizing.test.ts`（13 个 Vitest 文件 / 123 项用例）。
- **设计书与架构 文档统一同步至 v3.5.0**：全面对齐 `clash_mini_agreements.md` 目录/正文/附录 A、`docs/ARCHITECTURE.md`（连接池与 `PROXY__METRICS` `lazy: false` 实况）、`docs/implementation-notes.md`（节号与 Win32 原子缩放实况）以及 `用户必读.txt`（连续保活与宽窗设置路径控制操作指引），并归档此前已通过用户验收的 `BUG-384` ~ `BUG-387`。

---

## v3.4.2

### 🩺 消除断流假绿与恢复后滞留假 Timeout 的双向延迟显示失步（BUG-387）

- **断流黑洞即时标红与全超时全量同步**：`monitor::evaluate_failover` 新增 `build_probe_ui_display`，在非测速地址失真（`!primary_url_distorted`）且整组实拨全超时返回空表 `{}` 时依然向前端下发全组 `0 (Timeout)` 并清空旧快照；当活跃流量呈「有上行发包、零下行回包」黑洞停滞（`ActiveTrafficState::Stalled`）且主/备测速均返回 `None` 时，在**不改变任何自愈切点判定**的前提下以 `from_probe = false`（`30s` 短保鲜）下发 `(active_node, 0)` + `refresh_proxies()`，第一时间消除顶栏假绿延迟，且 `AutoSelectOutcome.covers_all_group_nodes` 门控避免子集/失真测速污染全组已上报状态。
- **根除恢复失声与前端缓存遮蔽**：后端将 `LAST_SYNCED_ACTIVE_HISTORY_TIME` 升级为 `LAST_UI_ACTIVE_SYNC`（`UiActiveSyncState { node_name, history_time, reported_alive }`）并配套 `compute_next_ui_active_sync` / `should_sync_alive_ui`，推送 `Timeout (0)` 时绝不记录旧成功 `history_time` 而标记 `reported_alive = false`，确保节点恢复 `Alive` 时哪怕时间戳未变也立即回传绿色延迟；`primary_url_distorted = true` 时仅同步真正测得有效延迟的节点，严禁把未响应节点漆成 30 分钟 `Timeout`。前端 `DelayManager.getDelayFix` 在 `proxy.alive === true` 且最新有效 `history` 时间戳严格新于缓存 `Timeout` 时立即淘汰旧 `0` 缓存回显新延迟，同时 `injectBatchResults(..., { fromProbe: false })` 对 `Timeout` 一律封顶 `30s`（`REUSED_METRICS_MAX_TTL_MS`）。

### 🪟 原生原子化窗口拖拽缩放，根治边缘震荡与跨断点卡死（BUG-386）

- **消除正反馈震荡与双 IPC 撕裂**：Rust `utils/resolve/window.rs`、`cmd/app.rs` 与 `lib.rs` 实现原生原子 Win32 缩放管线（`begin_window_resize` / `step_window_resize` / `end_window_resize`），基于 `GetCursorPos` 全局屏幕坐标与不变起始锚定矩形经 `PENDING_SWP_RECT` + `RESIZE_SWP_QUEUED` 合并派发单次 `SetWindowPos(..., SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOOWNERZORDER | SWP_NOCOPYBITS)`，同时将 `sizing_subclass_proc` 扩展至全 8 向 `WM_SIZING` 宽高钳制与 `WM_ENTERSIZEMOVE`/`WM_EXITSIZEMOVE` 落盘，彻底解决左上角及斜角拖拽抖动。
- **拖拽期冻结断点重组件风暴**：`ResizeHandles` 引入单调递增 `gestureSeq` 与 `rAF` 节流门控，`WindowProvider` 在 `isWindowResizing()` 期间仅记录最新物理尺寸而不触发 `285px`/`126px` 布局断点拆装，待松手触发 `RESIZE_ENDED_EVENT` 一次性精准对齐。

### 🧹 不可见组件彻底卸载、30 秒缓存闭环与中途关闭设置防混乱加固（BUG-385）

- **不可见视图卸载与 30 秒回收闭环**：打开设置抽屉或处于紧凑迷你态时卸载被遮盖的 `ProxyGroups` 虚拟列表（配合 `ProxyHead` 60ms 定时器清理）；将 `useConnectionData` / `usePathControl` / `<ConnectionDetail />` 内聚迁入 `ConnectionsPanel`，收起或缩窄至 `≤ 285px` 后立即注销订阅并随 React Query `gcTime (30s)` 回收连接缓存、消除每秒整页重绘；`TrafficWorkerClient` 闲置销毁延迟同步由 5 分钟收敛为 `TRAFFIC_WORKER_DESTROY_DELAY_MS`（`30s`）。
- **中途关闭设置面板状态防护**：将 `AddUrlDialog` 提升至外层弹窗区并收口设置关闭按钮层级（`SETTINGS_CLOSE_BUTTON_Z_INDEX = 250`），关窗统一复位辅助菜单锚点；为 `BasicSettingsCard` 新增 `shouldSkipMixedPortBlurSave`，支持 `Esc` 撤销未提交端口或直接点叉跳过误保存。

### 🎨 Monochrome 皮肤基础设置小开关对齐直角方形几何（BUG-384）

- 重构 `src/components/base/base-switch.tsx`（`getSwitchSkinStyle`），将 `Monochrome` 皮肤开关对齐 `Cyberpunk` 的小巧直角方形尺寸（`28×14`、`sizeSmall` `18×10`、`borderRadius: 0`、滑块 `0px`）与高反差黑白纯平配色，修复「基础设置」四枚 `size="small"` 小开关误呈圆角胶囊的问题；同步对齐 GitHub `README` / `ARCHITECTURE` / Wiki 与仓库描述至「优先保证连接不断流（Continuity-First）」宗旨。

---

## v3.4.1

### 🛡️ 非穷举指纹拓扑连坐与结构化语法识别，根除借壳真节点的广告横幅漏网（BUG-383）

- **全量原始指纹连坐与寄生归真**：`enhance/mod.rs` 在剔除伪节点**前**先对全量有效 `proxies:` 按规范化连接指纹执行拓扑解析（`resolve_proxy_clone_topology`）。当 `>= 2` 条同指纹克隆组被任一伪节点（或全员冒号键值结构）污染且组内**无**带地区暗示（`has_region_hint`）的非伪节点时，判定为专用横幅展示端口并**整组 `0` 保留全灭**（同步登记内存 `RUNTIME_TAINTED_BANNER_FPS` 在全链路隐藏，解决绑定真实香港出口的广告节点通过真 HTTPS 验真后漏网的问题）；若横幅挂靠在真实地区节点（如 `香港1`）上，则吞掉全部横幅并按地区名优先保留真实节点名称，确保 `-香港` 等地域排除过滤精准生效。
- **前后端 1:1 非穷举结构形态识别**：`node.rs` 与 `node.ts` 同步新增 `is_structural_banner_name` / `isStructuralBannerName`，在不含地区暗示的前提下自动拦截内嵌常见后缀裸域名（如 `永久官网:xxx.com`）与冒号键值配额/日期/倒计时横幅（如 `距离下次重置剩余：24 天`、`剩余流量：167.26 GB`、`套餐到期：2027-02-09`），无需穷举广告词即可覆盖单端口横幅，同时严格放行纯域名节点、带宽规格与地区冒号节点。

---

## v3.4.0

### ⚡ 后台监测被动流量证活，终结 60 秒全组盲测风暴（BUG-379）

- **本地活跃下行增量证活**：`monitor.rs` 引入基于本地命名管道 `/connections` 的无发包被动流量观测（`sample_active_node_traffic` / `classify_active_traffic_delta`）。当活跃节点存在真实下行回包增量（`delta_download > 0`）时直接证实远端存活，免拨测保鲜上限放宽至 `480s`（严格小于前端 `600s` 历史回落窗口），稳态后台全组拨测频率直降 **87.5%**。
- **有出无回停滞秒级复核与空闲降频**：当观测到仅有上行发包而无下行回包（`delta_upload > 0 && delta_download == 0`）时，突破新鲜度缓存在本轮 15s 周期内立即触发 `probe_metrics_group` 复核（配 `60s` 单向流防抖冷却），将使用中突发黑洞感知耗时从最慢约 `63s` 压缩至 **`~18s`**；完全空闲挂机态保鲜窗口放宽至 `300s`（直降 **80%**），非 `Alive` 状态仍强制实拨以保持异源隔离。

### 🔄 真 HTTPS 验真 24 小时软隔离自愈与手动更新解封（BUG-380）

- **24 小时 TTL 自动解除拉黑**：`node.rs` 废除假节点「终身死刑」，利用持久化时间戳实行 **24 小时软隔离**（`HTTPS_VERIFY_BAN_TTL_SECS = 86_400`）。隔离期满自动恢复观察，重新失败则重计一轮 6 次宽限期，通过则单向粘滞升级为已验真白名单，避免机场短暂维护或验真源抽风造成永久误杀。
- **手动更新订阅立即解封**：`profile.rs` 在用户手动点击更新订阅（`is_mannual_trigger == true`）时调用 `clear_unverified_https_failures()`，立即清空未验真节点的历史失败计数与软隔离标记（保留已验真白名单），随配置重载即刻恢复节点可见性。

### 🦀 内置配置守卫原生 Rust 化并退役 `boa_engine`（BUG-381）

- **原生守卫替代内置 JS 脚本**：`enhance/mod.rs` 新增 `apply_builtin_guards` 原生实现 `mode: script` 纠偏与 `hysteria` 字符串 `alpn` 数组归一化，彻底移除重型 JS 引擎 `boa_engine`、`enhance/script.rs` 及内置 `.js` 脚本，同时对存量 `profiles.yaml` 中的历史 `script` 条目保持 100% 向后兼容放行。

### 🧹 剥离不可达模块与重复网络栈，收敛权限与体积（BUG-382）

- **移除不可达流媒体检测与 `tauri-plugin-http`**：清理无 UI 入口的 `/unlock` 页面、`cmd::media_unlock_checker` 模块、废弃多语言词条及未使用的 `@tauri-apps/plugin-http` / `tauri-plugin-http`（消除 `Cargo.lock` 中重复的 `reqwest v0.12.28` 依赖树），外部网络请求统一收口至受 SSRF 防护的 Rust `NetworkManager`。
- **权限白名单收敛与编译瘦身**：精简 `capabilities/migrated.json` 冗余窗口/打印/Shell 权限并移除空置的 `desktop-windows.json`；配合死代码清理与编译符号优化，进一步缩减二进制体积与攻击面。

---

## v3.3.4

### 🛡️ 修复测速失真误判自愈与周期性清连接导致的长流硬断（BUG-372）

- **测速失真结论进入健康裁决**：`probe_metrics_group` 改为返回结构化 `MetricsProbeOutcome`，当主测速地址整体失败、备用地址成功时明确标记「主测速地址失真」；`evaluate_failover` 在保留 UI 延迟同步与记账副作用后据此直接返回 `NoAction` 并清零连续失败计数，终结「日志判定节点侧正常、后台仍累加失败触发自愈」的自相矛盾。
- **快照复用门控纠偏与失效字段清理**：`try_reuse_probe_snapshot` 与 `1500ms` 短窗合并统一改为「目标节点全灭一律禁止复用」，移除 `dual_url_verified` 字段及其为残缺单地址快照开绿灯的分支，同步更新对应单测断言。
- **故障转移默认不再清理存量连接**：新增默认关闭的 `DEAD_CONN_CLEANUP_ENABLED`，自愈切换成功后仅执行干净热切换、不再按 `chains` 无差别关闭旧节点连接，HTTP/2 / gRPC 长连接应用（如 Antigravity）不再因后台每 2–5 分钟一次测速切点被硬断；清理实现与单测保留待后续迟滞状态机评估。
- **规范同步**：`clash_mini_agreements.md` §4.2 / §5.1 / §5.2 / §5.3 / §5.8 与 Sync-13 / Sync-16 / 附录 A BUG-368 补齐修订标注，新增 Sync-18 记录根因链与 S3~S6 未处理清单。

### 🔁 三条自愈入口收编统一裁决器（BUG-373）

- **网络恢复不再一次判定即切点**：物理网络离线转在线后改为「安静等待 + 重新测量」，删除一次 `evaluate_failover` 即自愈的分支与 `dead_node` 传参，并消除该周期主路径重复拨测造成的双拨测；恢复后首次体检即使判死也只累计第 1 次失败，3 秒后第二次独立拨测确认才可能自愈。
- **自愈触发统一裁决**：新增 `SelfHealTrigger` / `SelfHealDecision` / `decide_self_heal` 纯函数与 `FAILOVER_CONFIRM_FAILS` / `API_ERROR_HEAL_THRESHOLD` 常量，主路径、网络恢复、API 异常三条入口全部先经裁决器，仅 `Allow` 才进入 `self_heal_with_accounting` 记账执行。
- **内核 API 通道故障增加存活复核**：`get_active_node_name()` 失败与 `evaluate_failover` 异常两处达到连续 3 次阈值后先 `is_clash_api_alive()` 复核，API 已恢复则跳过切点并清零计数，仅复核仍不可达才自愈；BUG-318 的重启内核与连续 5 次告警链路不变。
- **规范与单测同步**：§5.1 明确「节点侧故障连续 2 次」与「内核 API 通道故障独立门控」两类边界、消除规范内部矛盾，§5.3 改为统一裁决，新增 Sync-19 与附录 A BUG-372 / BUG-373 映射；新增 `test_decide_self_heal_unifies_all_three_triggers` 覆盖三条分支与阈值边界。

### 🧰 修复 pre-commit hook 静默拦截合法提交（BUG-374）

- **根因**：husky 9 的 `.husky/_/h` 以 `sh -e` 执行 `.husky/pre-commit`，脚本前两行 `VAR=$(git diff --cached --name-only | grep ...)` 的退出码等于 grep 的退出码，而 grep 无匹配返回 1 会触发 errexit 立即终止整个 hook。因此「纯文档提交」「只改 agreement」「只改代码未带 agreement」等组合全部被静默拦下，`cargo make pre-commit` 与第 9~21 行「修改顺序铁律」提示都不会执行，该提示分支沦为死代码；实测五种暂存组合中仅「代码 + agreement 同时暂存」能走到第 9 行。
- **修复**：两条赋值末尾补 `|| true`，把「有没有匹配」交还给后续 `if` 判断；纯文档提交恢复正常，仅改代码未带 agreement 时现在能真正打印铁律提示并 `exit 1`。未改动 husky 自动生成文件 `.husky/_/h`，未使用 `--no-verify`，未放宽「修改顺序铁律」本身。

### 🩺 三态健康迟滞、自愈门检与切换速率上限（BUG-375）

- **一次拨测失败不再判死**：`NodeStatus` 新增 `Suspect` 档并抽出纯函数 `classify_node_status`；Mihomo 对失败节点只写 `alive=false`、不追加 `history`，故当 `history.last()` 仍是 30 秒内有效成功记录时判为疑似抖动，`evaluate_failover` 返回 `NoAction`、不累计失败；超过 `SUSPECT_WINDOW_SECS` 或时间戳不可解析才判 `Dead`。真死节点自愈最多推迟 30 秒，由既有 20 秒宽限 + 25 秒冷却覆盖。
- **自愈回归「仅兜底」**：新增「原节点确已死」门检，切点前重读同一权威来源 `get_proxies() + node_status()` 复核原节点，非 `Dead` 一律放弃切点；「别的节点更快」不再构成自愈理由。实施中发现「假/拉黑节点重选」与「真 HTTPS 验真失败迁移」两条既有路径也走同一自愈链，新增 `ShouldMigrate` 裁决与 `SelfHealOrigin` 三类来源显式隔离，门检仅对 `ConfirmedDead` 生效，避免误挡验真迁移。
- **切换速率上限**：新增 120 秒最小实际切换间隔与 600 秒内最多 3 次的滑动窗口约束（纯函数 `auto_switch_permitted`），主循环维护 `recent_auto_switches`，仅真正换到不同节点时计入；与 25 秒「发起选点冷却」互补，压住周期性切点。
- **边界与规范同步**：`DEAD_CONN_CLEANUP_ENABLED` 仍保持关闭（缺少 age / 流量过滤，清连接能力不恢复）；F1/F4 手动选点与冷启动初始化选点完全不受影响。§5.1 / §5.3 补三态与速率契约，新增 Sync-20 与附录 A 映射，新增 4 组纯函数单测。

### 🎯 初始化自动选点遵守「连续性优先」最高方针（BUG-376）

- **持久出口不再被无条件覆盖**：`triggerAutoSelectAndRefresh` 在轻量模式唤醒、Profile 切换、首次启动时先由新增的 `hasUsablePersistedExit` 判断 `PROXY.now` 是否仍结构性有效（非空、非伪节点、仍在当前过滤子集内）；有效时改以 `select=false` 只做全组测速刷新延迟、不换节点，仅当出口失效才允许重选建立可用出口。10 秒兜底定时器同步收紧，不再以「当前节点没有健康延迟」为由选点——冷启动时内核尚未拨测，该条件必然为真，等于固定再切一次。
- **纯托盘启动同源门检**：后端 `is_first_run` 先 `restore_profile_selected_nodes` 再无条件 `select=true` 的自相矛盾已修，改由纯函数 `persisted_exit_is_usable` 与 `has_usable_persisted_exit` 裁决。判定刻意不读 `alive` / `history`，把「节点是否真死」交给 S1–S4 已收口的连续 2 次确认 + 死节点门检自愈，不在初始化阶段抢占；读取异常 fail-open，保证仍能建立出口。
- **选回同一节点不再写入**：`trigger_backend_auto_select_inner` 在切点前比对当前出口，一致时跳过 `select_node_for_group` 并输出「保持现状」日志；`profile.selected` 回写与前端刷新照常执行（幂等），`AutoSelectOutcome` 语义不变。
- **规范与单测同步**：§5 最高方针新增「初始化场景的具体约束」条款，Sync-21 登记的第 1、2 项标注已收口，新增 Sync-22 与附录 A BUG-376 映射；新增 Rust 纯函数单测与前端 `profile-coordination.test.ts`（5 个用例）。F1/F4 手动选点与后台故障自愈完全不受影响。

### 🔬 统一后台测量源，隔离异源验真对健康裁决的污染（BUG-377）

- **根因**：S1 修完「备用测速地址可用、节点侧正常却仍累加失败」后仍有残余误判入口。真 HTTPS 验真（180s 定期 + 60s 即时）以独立 URL 与 **6000ms** 超时、且未取 `METRICS_PROBE_LOCK`，对同一 `PROXY__METRICS` 组发起全组拨测，与 `probe_metrics_group` 并发并互相覆盖共享的 `alive` / `history`。验真成功但延迟落在 `[5000, 6000)` 时 `classify_node_status` 判 `Dead`，而 `history.last().time` 又被刷成「刚测过」，恰好命中旧「`Dead` 且 `history` < 10 秒免拨测」去抖缓存：本轮没有主 URL 实拨就被判死、累加失败，连续 2 次后触发自愈切点。主测速日志此时完全正常，故与 S1 同源现象但不同污染源。
- **统一超时与互斥**：删除 `HTTPS_VERIFY_TIMEOUT_MS`，验真两次 `delay_group` 改用 `NODE_TEST_TIMEOUT_MS (5000ms)`，与判死阈值 `[30, 5000)` 对齐；两次拨测纳入 `METRICS_PROBE_LOCK`，全仓 5 处全组拨测全部串行化，消除背靠背握手与结果覆盖。验真结果仍只写 `node.rs` 的 verify 状态机，假节点识别能力与 180s / 60s 周期不变。
- **判死只认本轮实拨**：删除 `DEAD_CONFIRM_MIN_INTERVAL_SECS` 与 `force_confirm_probe`（含其 3 秒无条件强制双拨测）；`should_probe_active_node` 收紧为「仅 `Alive` 且 `history` < 60 秒免拨测，其余状态一律实拨」，`evaluate_failover` 体检拨测一律禁用 1500ms 短窗合并。免拨测轮只能得到 `Alive` / `Unknown`（均 `NoAction`），异源测量写入的 `history` 不再有机会变成切点理由；连续 2 次失败天然来自两轮独立物理拨测，BUG-368 的独立复核契约不回退，稳态健康节点仍是零拨测。
- **规范与单测同步**：§5 最高方针「测量行为不得成为断流源」标注已收口，§5.1 探测降频条款按 60 秒新鲜度重写，§5.2 新增「单一权威健康源与异源测量隔离」条款，Sync-21 第 3 项标注已收口，新增 Sync-23 与附录 A 映射；改写 `test_should_probe_active_node_only_skips_fresh_healthy`，新增 `test_https_verify_tainted_history_can_never_skip_probe` 复现污染路径。三态迟滞、连续 2 次裁决器、死节点门检、切换速率上限与 `DEAD_CONN_CLEANUP_ENABLED=false` 全部保持不变。

### 📐 文档治理：消除规范内部矛盾与下层架构文档误导（BUG-378）

- **规范内部矛盾**：§5.5「离线转在线……必要时秒级触发故障自愈」与 S3 的 `NetworkRecovered` 恒判 `Wait` 冲突，已按 Sync-19 重写为「恒判 `Wait`、只放行一次统一体检、旧表述作废」；§5.2「全路径废除 history 退化兜底」与 §5.6 前端 10 分钟 `history` 回落补齐作用域澄清（后端测速取数 vs 前端展示取值）。
- **失实章节清理**：§5.1 标题「恒定 15 秒」补注为在线正常态基线，正文补齐 15 / 3 / 5 三档与 `check_interval_secs` 唯一裁决入口；§5.1.1 改为「已移除，本节仅保留溯源」——全局检索确认代码中已无任何 `[探针]` 前缀日志。
- **下层文档失效标注**：`docs/node-health-architecture.md` 是 v2.9.x「从零重写」草案，其中「app 完全不插手测量」「删除 `monitor.rs` 守护线程」「移除 `DelayManager` 自测回写」与现行实现直接冲突。文件头追加「历史设计草案 / 非现行规范 / 禁止作为改代码依据」状态声明与四项「草案主张 ↔ 现行实现」对照，明确 `clash_mini_agreements.md` §5 为唯一上位主文件；草案正文作为史料原样保留。
- **收口与边界**：Sync-18/19/20/21 中「S5 / S6 未处理」的历史快照补收口标注，新增 Sync-24 与附录 A 映射。v3.3.3 review 提出的 S1–S6 六项至此全部完成；本次为纯文档改动，运行期代码、参数、配置项与发版流程零变更。

---

## v3.3.3

### 💬 全面恢复流量接管与基础设置开关操作过程/结果/失败反馈弹窗（BUG-371）

- **过程提示最短停留与层级提升**：`NoticeManager` 将顶部反馈提示 `zIndex` 提升至 `2200` 并补足内边距，防止紧邻开关的悬浮提示（Tooltip）遮挡通知内容；`notice-service` 新增 `markLoadingNotice` / `settleLoadingNotice` 最短停留（`320ms`）机制，即使极快完成的 IPC 切换也能清晰呈现「正在调整」过程提示后平滑过渡到结果提示。
- **全开关反馈闭环与报错去重**：「流量接管模式」（手动/系统代理/TUN）、「代理方式」（全局代理/GFWList/添加网址）、「Allow LAN」「IPv6」「开机自动启动」（含写入注册表对账异常告警）、「启动时最小化」「TUN 域名嗅探」（含未开启 TUN 时点击提醒）及端口保存（含 `1–65535` 合法性校验）全面落实「进行中 → 成功/警示 → 失败单弹窗」闭环；修正 `patchVerge` 并发防抖丢弃误报成功与内外层双错误弹窗问题。

### 🩺 修复部分测速失真与前后端同步断层引发的全屏假 Timeout（BUG-370 / BUG-369）

- **堵住主测速地址“部分失真”盲区并禁止残缺单地址快照传染**：`probe_metrics_group` 在主测速地址返回有效映射时，若当前目标节点均未取得 `[30ms, 5000ms)` 有效延迟（例如主地址仅被少数非目标节点或假节点放行），自动切换备用测速地址 `gstatic.com` 复核并合并主备有效延迟；`LAST_METRICS_PROBE` 与前端子集历史复用均新增 `dual_url_verified` / 有效延迟门控，防止单地址残缺结果污染后续自愈选点或覆写前端 30 分钟超时缓存。
- **补齐“免拨测恢复 / 周期测速刷新”的前端同步闭环**：后台监测线程在活跃节点拨测获取新鲜结果、`force_confirm_probe` 复检恢复、健康状态复位及内核 `PROXY__METRICS` 自然周期更新时，非轻量模式下均主动推送最新可用延迟快照并刷新 `['getProxies']`，消除「断流推 Timeout、恢复却静默」同步断层。
- **解除前端过期缓存清理后回落僵死与顶栏卡片冻结**：`DelayManager.evictExpiredCache()` 在清理过期条目时主动向订阅者推送重置通知驱动回落重算（并严禁驱逐进行中的 `-2` 测试态）；`useProxyDelayState` 与顶栏 `ActiveNodeStatusCard` 在底层 `activeNodeRecord` 更新及缓存重置时实时重算延迟，断网重连及自愈恢复后不再卡在 `-` 或 `Timeout`。

### 🛡️ 代理节点真 HTTPS 验真状态机与同配置克隆去重（BUG-369）

- **规范化连接指纹去重与组头过滤单例化**：对同配置借壳克隆节点按标准化连接字段计算 SHA-256 指纹自动折叠去重；重构 `useHeadStateNew` 为模块级共享状态库，根除跨组件并发覆写过滤关键词（如 `-香港`）竞态。
- **真实 HTTPS 数据包验真状态机**：后台周期与冷启动前置并发拉取真实 HTTPS 内容（非 `204`），通过 1 次即单向粘滞标记为真节点优先选用；在同批至少 1 个参照节点通过的前提下连续失败超过 5 轮永久判定为假节点并全链路隐身隔离。

### 🧹 彻底清理遗留看门狗与历史无用代码

- **架构精简净化**：彻底移除残余伴生看门狗 `guardian` 及其无用互锁、隐形哨兵窗、Session-0 拉起残件与跨端 dead code，轻量模式回归干净简洁的单主进程 + 静态托盘守护模型。

---

## v3.3.2

### 🎨 设置面板三态开关视觉统一与纵向对齐

- **主题设置三态开关对齐 TUN 域名嗅探**：将主题模式三态开关（`系统 / 浅色 / 深色`）由 `100 × 18px` 放大至 `118 × 20px`（字号 `11px`），与「TUN 域名嗅探」三态开关严格实现左右垂线上下对齐，并完善多语种文本省略号与完整悬浮提示。

### 🩺 后台断流自愈加固与并发拨测风暴抑制（BUG-368）

- **3 秒重试复核改为强制二次独立真探测**：修复重试模式下误命中 10 秒死节点缓存导致跳过第二次独立探测的缺陷，确保「连续 2 次失败」严格源自两次物理独立的 `PROXY__METRICS` 全组拨测。
- **全局拨测互斥与确认快照复用，抑制背靠背握手风暴**：引入测量组拨测互斥锁、`1500ms` 并发合并窗口及近期完整拨测快照复用机制——故障转移直接复用数毫秒前二次确认刚测出的延迟结果（不再重打第二轮全组握手，缩短故障切换耗时约 5 秒），同时修补死节点不刷新 `history` 引发的批量子集重测退化；显式单点测速继续严格执行实时拨测。
- **故障转移精确断死留活**：当后台确认原活跃节点失效并自愈切换至新节点后，精确清理仍挂死在原故障节点上的存量活跃连接（绝不触碰 `DIRECT` 与其他健康节点连接），使 HTTP/2 / gRPC 长连接应用（如 Antigravity、终端长流等）在节点切换后立即重建恢复，告别长期僵死等待。

### 🔍 节点过滤支持多关键词包含与排除语法（BUG-368）

- **前后端全链路同源升级多关键词与排除过滤**：统一替换前后端节点过滤引擎为 `matchNodeFilter` / `match_node_filter`，现支持 `|` / `｜` 分隔多关键词「或」匹配（如 `日本|新加坡|台湾`，兼容符号两侧空格）、空格分词「与」组合以及 `-` / `!` 前缀排除特定地区或倍率节点（如 `-香港`、`日本|新加坡 -倍率`），在 UI 节点列表、过滤自动优选、轻量模式恢复与故障转移全链路严格一致生效。

---

## v3.3.1

### 🎨 窄窗专属弹窗锁定与全局浮层视觉风格统一

- **全量弹窗与通知锁定左侧 271px 窄窗区域**：所有模态弹窗（帮助一/二级弹窗、添加网址、安全软件白名单、新手引导、设置与日志弹窗等）及顶部通知栏（`NoticeManager`）均严格锁定宽度为 `271px` 并固定对齐左侧窄窗主视图区域，自动让出自定义标题栏（`30px`）高度；即使窗口拉伸至宽屏模式，弹窗也不会居中漂移或横向撑满。
- **全局弹窗与右键菜单 3D 卡片视觉统一**：抽离共享样式体系 `popup-styles.ts`，统一全部弹窗、下拉选择框、输入框/全局右键菜单，以及宽窗右侧「路径控制」表左/右键弹窗的 3D 实体拟物卡片外观与 6 套皮肤对比度配色（保留跟随鼠标右键菜单及宽窗连接弹窗原有尺寸定位）。

### 🎯 路径控制单表融合与自定义路由备份/恢复

- **移除「活跃 / 历史」二选一开关，近期链接单表融合展示**：取消路径控制顶栏分段切换与「清空历史」按钮，将近期已关闭连接按目标去重后直接合入单张路径控制表（速率置零并置于实时流与置顶规则之后，且对已关闭/虚拟行禁用断开动作），短连接一闪而过后亦可直接在主表右键调整路由策略。
- **新增「保存路由」「导入路由」（统一紧凑 3D 按钮风格）**：在「路径控制（右键点击链接）」右侧新增样式与「断开全部」完全一致的「保存路由」「导入路由」按钮，支持将所有自定义 `Merge` 路由规则导出为 `.yaml` 备份文件保存到指定位置，并在全新重装后一键导入合并、自动重载配置恢复规则（13 语种全量同步）。

---

## v3.3.0

> [!IMPORTANT]
> 本版为**守护架构收敛版**：删除审计认定的「叠加上去却没有作用」的防误杀机制，收敛为最小必要机制集，并落地「安全软件白名单说明」用户引导。防误杀的真正根因解是把 `clash-mini.exe` 加入安全软件信任区（环境配置），代码层守护只能推迟「消失」。

### 🛡️ 守护架构收敛（审计 P0 项落地）

- **关闭「同 Job 降级」通道（P0-1）**：三级跨树逃逸（WMI / Task Scheduler / Breakaway）全部失败时不再退回同 Job 运行——该降级恰好复现 360 按应用组连坐强杀的死因，且随后被上层误报「守护已就绪」。现改为 fail-closed 干净报错，与复活判决的 fail-closed 哲学一致。
- **删除 WMI / Task Scheduler COM「代启动」代理块与场景六自证测试（P0-4）**：两块 COM 通道只做到「代启动」不做到「常驻托管」，解决的是 Job Object 而非 360 按应用组连坐，属无效复杂度；场景六测试测的是 Job 机制而非真实死因，属自证测试。`spawn_isolated_process_with` 收敛为 `CREATE_BREAKAWAY_FROM_JOB` 单一跨树脱离通道，`guardian.rs` 从 4187 行收敛至约 3500 行，并修正「broker 恒等比较导致每次成功拉起误刷 WARN」的失效判断。
- **复活判决 fail-closed（P0-6）**：复活状态缺失且非干净冷启动时，拒绝拉起主进程，杜绝在未知状态下盲目复活。

### 🌐 DNS / 配置增强与 IPv6 流量防偷跑修正

- **合并 DNS PROXY 双注入点（B-1 / F-2）**：消除同一注入逻辑的两处分叉，收敛为单一真源；修正 fragment 标记串味（D-1）。
- **删除 `use_tun` 两参死壳（C-1）**：生产路径零调用的死壳移除，调用链唯一真源收敛到 `use_tun_with_sniffer`。
- **GFWList 模式移除 `IP-CIDR6,::/0,PROXY` 兜底（BUG-366）**：去除 `MATCH,DIRECT` 前对未命中 GeoIP CN 的 IPv6 全量强制代理规则，防止国内 CDN/通讯/下载工具 IPv6 与非名单域名 IPv6 流量偷跑进机场节点计费（「代理全部流量」模式保持 `MATCH,PROXY` 不变）；同步清理审计检出的 `Clippy` / `TOCTOU` 与更新元数据说明对齐（`Clash Mini v3.3.0`）。

### 🎯 路径控制精确分流与四态可逆闭环（BUG-367）

- **精确规则生成（禁止扩域）**：在「路径控制」表右键执行 `全局直连 / 代理分流 / 封锁它` 时严格按目标类型生成精确规则（域名 `DOMAIN,<exact_host>`、IPv4 `IP-CIDR,<ip>/32`、IPv6 `IP-CIDR6,<ip>/128`、进程 `PROCESS-NAME,<proc>`），彻底修复封锁 `play.googleapis.com` 被擅自改写为宽泛 `DOMAIN-SUFFIX,googleapis.com,REJECT` 误伤兄弟/子域名的问题；「添加网址」亦改为普通域名精确生成 `DOMAIN`，仅显式 `*.domain`/`.domain` 生成 `DOMAIN-SUFFIX`。
- **四态展示与表内就地恢复**：下发 `DIRECT / PROXY / REJECT` 后先重载配置再精确关闭对应存量活跃连接；`路由` 列完整呈现 **直连 / 代理 / 封锁 / 已断开** 四态并将已封锁（`Merge` 覆写规则）与手动断开的链接保留在表内，支持右键重路由或一键「恢复默认路由」（13 语种全量同步）。

### 🩺 稳定性

- **回退 `HEALTH_DATA_FRESH_SECS` 至 60s**：消除健康数据新鲜窗口过短引发的拨测风暴。

### 📖 用户引导：安全软件白名单说明

- **新增「🛡️ 安全软件白名单说明」**：帮助菜单常驻入口 + 新手引导卡片 + 五段透明说明弹窗（为什么会被清理 / 加白名单有什么好处 / 可以不加 / 不加会怎样 / 如何加），如实说明进程守护机制触发安全软件误判的原因，明确「加不加是用户的自由选择」，后果如实描述并强调「重开即恢复、非程序损坏」；13 个语种全量同步，配套文档 `docs/antivirus-whitelist.md`。

---

## v3.2.9

### 🛡️ 轻量守护架构重构与 Session-0 隔离（BUG-365）

- **Session-0 Broker 隔离看门狗**：在拉起 `clash-mini-guard.exe` 时引入 WMI / Task Scheduler Broker 通道以脱离父进程受限 Job Object，避免随主进程所属应用组被联动强杀，并补充场景六（Job 强杀脱离）端到端测试（`test_scenario6_job_termination_wmi_broker_escape`）。
- **双阶段退出证明与非静默守护日志**：完善主动退出与看门狗核验的双阶段退出证明（Exit-Proof）联动，补充基于系统启动指纹与会话纪元（Boot/Epoch）的累计熔断器（取代时间归零计数）、`MoveFileExW` 原子落盘更新及非静默 `guardian.log` 诊断日志。
- **360 进程与 WER 诊断过滤（A4）**：在诊断模块补充 360 相关进程探测、豁免状态识别与 WER 记录过滤辅助函数，提升现场失踪问题的可观测性。

### 🌐 TUN 三态域名嗅探与 DNS 统一清洗（BUG-364 / BUG-362）

- **三态 TUN 域名嗅探开关（Auto / On / Off）**：新增 `enable_tun_sniffer` 三态配置及前端基础设置交互，按“自动 / 开启 / 关闭”统一强制同步权威 `sniffer` 必需字段与 HTTP `override-destination` 策略。
- **DNS 策略统一清洗**：在配置增强管线中统一清洗 `nameserver`、`fallback` 与 `nameserver-policy`，剥离尾缀 `#DIRECT` / `#PROXY` 标记，并确保 `fallback` 代理策略跳过国内公共 DNS。
- **规范与代码注释对齐（BUG-362）**：补充 `src-tauri/src/constants.rs` 订阅 User-Agent 设计依据说明，并与 `clash_mini_agreements.md` / `bug_list.md` 台账同步对齐。

## v3.2.8

### 🌐 TUN Mode Domain Sniffing & `nameserver-policy` Hygiene

- **修复 TUN 模式下后台常驻浏览器（如 Edge）缓存真实/投毒 IP 绕过 Fake-IP 导致无法代理出境，及订阅 `dns.nameserver-policy` 触发 `SERVFAIL` 的问题（BUG-364）**：
  - **TUN 模式默认注入并补全 `sniffer` 域名嗅探**：`enhance::tun::use_tun` 在启用 TUN 时强制开启 `sniffer.enable: true` 并按缺补全 `force-dns-mapping: true`、`parse-pure-ip: true`、`override-destination: true`、`HTTP`/`TLS`/`QUIC` 嗅探端口与 `Mijia Cloud` / `+.push.apple.com` / 私网保留网段 `skip-dst-address` 免误伤列表；即便浏览器持有了切换前残留或路由器 IPv6 DNS 投毒的裸 IP 连接，也能由 TLS SNI / HTTP Host / QUIC SNI 还原真实域名并覆写目标地址命中 `PROXY` 规则；
  - **新增 `dns.nameserver-policy` 卫生清理流水线**：`enhance` 尾部新增 `sanitize_nameserver_policy`，针对机场订阅自带的不可达海外公共 DNS 策略（如 `+.google.com: https://dns.cloudflare.com/dns-query` 或明文 `8.8.8.8`），在未开启 `respect-rules` 时自动剔除直连被墙/投毒项并回落至 Fake-IP 与国内可达 `nameserver`（保留国内/内网/`system` 策略）；在 `respect-rules: true` 时复用 `BUG-308` 原则将境外明文 UDP 上游改写为 DoH 并自动补齐前置 `PROXY` 规则。

---

## v3.2.7

### 🛡️ Four-Pillar Anti-Kill Isolation, Mutual Guardian Supervision & Workarea Sentinel

- **根治高负载下第三方清理软件按应用组连坐双杀导致的轻量模式托盘与进程静默消失（BUG-363）**：
  - **现场取证定因**：定位 `v3.2.6` 在轻量模式运行 2 小时 30 分钟后（整机负载达 `CPU 100% / 内存 94%` 触发 `360tray.exe` / `360perfoptm2.dll` 高强度清理），主进程与同名同目录无窗口 `--guardian` 看门狗遭应用组连坐双杀（或看门狗被先行单杀后主进程裸奔）且原屏外 `(-32000, -32000)` + `Alpha=0` 哨兵窗被穿透的复合根因；
  - **第一重｜看门狗异名异目录物理隔离**：看门狗按需经 `.staging` 原子同步至 `%LOCALAPPDATA%\io.github.clash-mini.clash-mini\guard\clash-mini-guard.exe`（锁占用时自动回退 `clash-mini-guard-alt.exe`），通过 `--target-exe` 指向安装目录主程序并脱离父作业组（`CREATE_BREAKAWAY_FROM_JOB`）独立驻留，彻底免疫按 `clash-mini.exe` 应用组批量强杀且零安装目录文件锁占用；NSIS 安装/卸载脚本同步补齐前置停机与隔离目录清理；
  - **第二重｜主进程与看门狗双向互锁监督**：主进程新增零 CPU 内核态阻塞监督线程（`WaitForMultipleObjects([child, exit_event], INFINITE)`），正常退出 `0ms` 即时退场，若看门狗在运行期遭外部误杀则自动回收退出码、留存诊断日志并带退避重建守护；
  - **第三重｜主进程与看门狗双端工作区哨兵窗**：双端常驻哨兵窗迁入主显示器工作区左上角 `1×1` 像素、非空窗口标题、`LWA_ALPHA = 1`（`1/255` 肉眼不可见、`WM_NCHITTEST -> HTTRANSPARENT` 100% 鼠标穿透、隐藏 Owner 不占任务栏与 Alt+Tab），看门狗采用 `MsgWaitForMultipleObjects(..., QS_ALLINPUT)` 泵送消息确保 `IsHungAppWindow` 恒为 `FALSE`，并将普通隐藏至托盘态一并纳入守护信号闭环；
  - **第四重｜120s 稳态存活代数自动复位**：主进程稳定运行满 `120s` 后若遭外部强杀，自动将自愈拉起代数重置为 `1`，兼顾启动期连续崩溃 3 次熔断保护与 7×24 小时无限次零断流托盘自愈。

---

## v3.2.6

### 🛡️ Deep Stability Hardening, Probe Semantics Overhaul & Subscription UA Decoupling

- **远程机场订阅请求 `User-Agent` 与客户端 UI 版本号彻底解耦（BUG-362）**：
  - **固定同代纯净单段兼容标识**：在 `constants::network` 设立单一事实源 `SUBSCRIPTION_COMPAT_USER_AGENT = "clash-verge/v2.5.10"`（对齐内置 `Mihomo v1.19.x` 协议代际），彻底取代原先动态拼接 `CARGO_PKG_VERSION` 的做法，根除「外壳虚高、内核未升」诱发机场超前下发不兼容新协议、未来涨破 `v10.0.0` 字典序比较归零、偏离上游 `v2.x` 白名单遭反代拦截及暴露私有版本指纹四大隐患；
  - **单订阅自定义逃生阀闭环**：完整保留 `option.user_agent` 覆盖能力，空串自动回退兼容标识，并修复 `PrfItem::from_url` 导入时漏持久化自定义 `user_agent` 的问题。
- **测速数据来源语义重建、废除陈旧兜底与自愈记账加固（BUG-317 / BUG-318 / BUG-321 / BUG-322 / BUG-344 / BUG-345 / BUG-349 / BUG-357 / BUG-359）**：
  - **彻底废除 120s 陈旧历史延迟兜底**：后端重建 `DelayResultSource`（`LiveProbe` / `FreshMetricsCache` / `NotExecuted`）并经 `fromProbe` 标记透传前端，杜绝历史旧延迟冒充实时结果参与选点或虚增 30 分钟缓存 TTL；测速未执行或异常时经 `restoreDelaySnapshot` 精确回滚 `-2` 占位且保留原始时间戳；
  - **并行竞速物理网络探针与自愈告警闭环**：三路公网 DNS `TCP:53` 探针改为 600ms 并行竞速 + 域名解析兜底（10~30ms 快速判活）；解耦内核 API 失活重启计数与全节点断流告警计数，确保跨重启或重启失败终态均可靠触发系统告警；超时 `0ms` 节点在延迟升序下恒定置底；节点卡片延迟徽章支持独立点击单点测速（不切换当前出口），顶栏新增断流/离线警示胶囊与一键重测恢复。
- **系统服务、TUN 持久化锁盘与退出孤儿进程清理加固（BUG-319 / BUG-326 / BUG-328 / BUG-331 / BUG-346 / BUG-352）**：
  - **会话临时回退锁盘保护与 SCM 三态核验**：冷启动服务瞬时繁忙触发临时回退时通过 `SESSION_TEMP_TUN_FALLBACK` 锁住磁盘 `enable_tun_mode` 原值不被后续 `save_file` 覆写；新增非阻塞注册表 SCM 核验区分「未安装 / 已禁用或二进制缺失 / 正常启用」；
  - **提权优先退出清理与内核升级原子替换**：服务模式/TUN 退出优先经 `stop_core_by_service` 提权停止 Session 0 内核并无条件执行 `kill_all_mini_cores` 兜底清理；内核在线升级改为 `.staging` 原子暂存 + PE32+ AMD64 COFF/节表深度校验，严格区分文件损坏与杀软瞬时占用锁。
- **协议解析、IPC 韧性、安全防护与交互细节全面打磨（BUG-320 / BUG-323 ~ BUG-325 / BUG-327 / BUG-329 ~ BUG-343 / BUG-347 ~ BUG-361）**：
  - **通用协议解析与 Deep Link 修复**：统一 9 类代理 URI「先剥离 `#fragment` 与 `?query`、再按末尾 `@` 拆解 `userinfo@host:port`」预处理管道，补齐 VMess `sni` 映射并修复 `clash://install-config` 多参数截断；
  - **连接期 SSRF 防护与 IPC 管道自愈**：远程订阅拉取直连挂载连接期异步 `SsrfSafeDnsResolver`（消除 DNS Rebinding TOCTOU）并对 `30x` 重定向逐跳校验；命名管道引入 `WaitNamedPipeW` 与幂等只读请求陈旧连接透明单次重建；
  - **前端交互与低开销体验优化**：WebSocket 指数退避重连严格封顶 `15s` 并支持内核重载 250ms 防抖即时重连；统一 `F4` / `F1` / `Ctrl+F` 快捷键编辑态与全弹窗遮挡守卫；手动切点 `0ms` 乐观高亮并即时唤醒后台宽限期；特色皮肤双滑块 60fps 渲染与多路失焦持久化解耦；系统托盘左键单击支持唤醒与隐藏双向切换；解封常规屏幕高度下的顶栏帮助与诊断菜单。

---

## v3.2.5

### 🛡️ Anti-360 External Kill Immunity & Zero-Drop Guardian Self-Healing

- **根治 360 加速球等第三方清理软件在轻量模式下误杀 `clash-mini.exe` 导致托盘与防断流守护消失（BUG-316）**：
  - **真凶实证**：定位 `v3.2.3` / `v3.2.4` 进入轻量模式十余分钟后零日志猝死的根因——本机开启 360 加速球「智能自动加速」（`switch_smart_mode=1`、`cpu_exception=80`）后，其 `360perfoptm2.dll`（`DoOptmGroupResidual` / `FastOptm`）仅通过 `EnumWindows` 检查 `IsWindowVisible` 且非 `WS_EX_TOOLWINDOW` 的顶层窗口而不识别系统托盘图标；当轻量模式销毁 `Tauri Window` 主窗口且整机高负载触发自动清理时，进程被判定为「关窗残留进程」并遭 `TerminateProcess(hProcess, 99)` 内核级强杀；
  - **常驻零渲染哨兵宿主窗口（源头免杀）**：主线程常驻创建纯 Win32 原生零 WebView 哨兵窗口对（隐藏 Owner + 屏外 `1×1` 全透明鼠标穿透 `WS_POPUP | WS_VISIBLE` 归属窗口，开销 `< 4 KB`，不显示在任务栏与 Alt+Tab，严守 `BUG-082` 不触碰工作集修剪），轻量模式销毁 WebView2 后依然满足第三方清理引擎的合法运行期应用窗口判据，从源头杜绝误杀。
- **超轻量 `--guardian` 伴生看门狗：外部强杀必留遗言 + 轻量态零断流秒级自愈（BUG-316）**：
  - **内核事件阻塞零开销**：在 `main.rs` 入口初始化 Tokio / Tauri / WebView2 之前分流纯 Win32 事件阻塞的 `--guardian` 伴生进程（内存 `< 1.5 MB`，CPU `0%`）；点击托盘「退出」或系统关机信号时 `0ms` 同步退场，绝无残留；
  - **外部强杀同步取证留痕**：一旦主进程被任何外部程序暴力 `TerminateProcess`（如手动一键深度清理或 `taskkill /F`），看门狗立即向 `logs/latest.log` 同步补写精确的 `ERROR [System] [Guardian]` 死因日志（记录 `PID`、`ExitCode` 强杀特征码与轻量态标记），彻底告别“死无对证”；
  - **纯静默托盘自愈与内核无感重挂**：若主进程在轻量模式下遭强杀，看门狗经 `1.5s` 安全避让窗口（自动避让系统关机、覆盖安装与卸载流程）后，以 `--guardian-respawn` 纯静默托盘轻量态拉起主进程——跳过主窗口与 WebView2 创建（零弹窗闪烁），自动检测并无缝挂载已在运行中的系统服务内核（`mini-mihomo`），不断网、不断流即刻恢复系统托盘与后台防断流守护。
- **后台监测异常恢复日志闭环与 Panic 捕获增强（BUG-316）**：
  - **异常复检恢复闭环**：`monitor.rs` 在 `consecutive_fails > 0` 经快速复检恢复正常时补齐一行事件闭环日志（正常稳态零额外输出）；
  - **Panic 载荷完整解析**：修复 `logger.rs` 中 `std::panic::set_hook` 仅解析 `&str` 而遗漏 `format!` 动态 `String` 载荷的问题。

---

## v3.2.4

### 🛡️ Stealth Mode Lifetime Protection & Flow-Guard Failover Acceleration

- **根除隐身轻量模式下进程异常自杀与托盘图标消失（BUG-315）**：
  - **Tauri 事件循环退出拦截铁律**：在 `src-tauri/src/lib.rs` 的 `RunEvent::ExitRequested` 建立无条件阻止退出防护机制，除非用户在托盘菜单明确点击「退出」（`Handle::global().is_exiting()`），否则一律执行 `api.prevent_exit()`；
  - **杜绝误退与守护失效**：彻底移除此前在隐身轻量模式下容易被系统 session/窗口销毁事件绕过的有条件拦截代码，确保窗口关闭并销毁 WebView2 后，后台 Rust 主线程与防断流葛优守护常驻不灭，托盘图标稳定可见。
- **物理网络连通性探测重构，打破断流死锁（BUG-315）**：
  - **直连公网高可用 DNS IP（TCP:53）**：将 `is_physical_network_online` 从域名解析（`lookup_host`）重构为毫秒级直连公网高可用 DNS IP（`223.5.5.5:53`、`119.29.29.29:53`、`1.1.1.1:53`），避开 TUN 模式下的代理回环与 DNS 投毒/解析死锁；
  - **彻底解除自愈死锁**：彻底根除在当前代理节点断流时，因操作系统域名解析失败导致应用误判「物理网络已断开，暂停健康检测与自愈」而永远无法自动切点的死锁 Bug。
- **大幅缩短断流自愈感知与响应延迟（BUG-315）**：
  - **健康数据新鲜度阈值加速**：`HEALTH_DATA_FRESH_SECS` 从 60 秒缩短至 20 秒，对突发断流在 15~20 秒内即可迅速捕获并介入；
  - **节点切换宽限期加速**：`SWITCH_GRACE_PERIOD_SECS` 从 60 秒缩短至 20 秒，在兼顾新节点状态稳定的同时，大幅缩短切到异常节点时的二次自愈等待；
  - **自愈失败冷却保护提速**：`self_heal_with_accounting` 冷却保护从 60 秒缩短至 25 秒，既防止测速风暴，又极大提升了连续异常时的网络自愈恢复时效。

---

## v3.2.3

### ⚡ Auto Speed-Test & Node Activation on Filter + 271px Logs Dialog + Topmost Installer

- **节点列表输入过滤条件完成后自动多路测速与择优切换（BUG-314）**：
  - **停止输入 700ms 自动触发**：在主界面节点列表顶部的搜索/过滤框中输入条件（如 `HK`、`专线`、`01`）停止 700ms 后，自动对当前匹配到的可见节点子集发起多路并发测速与择优选择（`triggerAutoSelect`，`select: true`）；
  - **回车键即时生效与输入法保护**：支持按下 `Enter` 键立即跳过防抖等待、当场触发并发测速择优；内置对中文输入法（IME）组词的严格过滤（`!isComposing && keyCode !== 229`），避免选拼音候选词时的回车被误触发；
  - **最优节点自动成为当前活跃节点**：后端统一通过测量组高并发探测后挑出延迟最低节点，并调用 `select_node_for_group("PROXY", fastest_node)` 自动将其切换为当前活动出口节点，前端状态实时同步；
  - **边界防护**：清空过滤条件时仅重置列表，不误触发全节点测速；过滤结果为空时安全短路返回，杜绝无效网络请求。
- **系统调试运行日志弹窗宽度严格对齐最窄视口（271px）（BUG-314）**：
  - **尺寸锁定 271px**：移除原 800px 宽幅样式，直接绑定全局最小窗口常数 `MIN_WINDOW_WIDTH`（`271px`），在任何视口宽度下弹窗均锁定为 271px 居中展示；
  - **极窄排版美化**：优化日志窗口头部控件间距（`gap: 0.5`，紧凑型清空按钮与小图标），日志级别下拉框调整为 `95px`，为过滤框留出合理输入空间；日志条目保持 `overflowWrap: 'anywhere'`，在 271px 下无横向滚动条、自动折行整洁呈现。
- **安装程序全周期保持窗口最上层铁律（BUG-314）**：
  - **安装/卸载全程全局置顶**：在 `installer.nsi` 中全链路强化 `SetWindowPos(HWND_TOPMOST)` 与 `BringToFront`，覆盖 GUI 初始化（`myGuiInit` 与 `un.myGuiInit`）、安装前环境检查（`Section EarlyChecks`）、文件解压与部署（`Section Install`）以及卸载流程（`Section Uninstall`），确保安装程序在整个运行过程中始终位于最上层，绝不被任何杀毒软件提示或第三方窗口遮挡。

---

## v3.2.2

### ⚡ Instant Full-Node Auto-Select in Onboarding & Auto-Launch Switch Polish

- **修复基础设置「开机自动启动」开关首次点击必然没反应的问题（BUG-312）**：
  - **现象**：在基础设置中点击开机自启开关，第一次必然回弹无反应，必须点第二次才能开启；
  - **根因**：`BasicSettingsCard` 中的 `useEffect` 依赖了 `[verge?.enable_auto_launch]`。点击开关触发 `patchVerge` 乐观更新瞬时，`useEffect` 立即被触发并调用 `getAutoLaunchStatus()` 读取注册表。由于此时异步 IPC 写入 Windows 注册表尚未完成，回读得到旧值 `false`，瞬间将开关覆盖重置回关闭；点第二次时注册表已在前次异步完成，才能读到 `true`；
  - **修复**：增加操作互斥标志，仅在挂载时拉取真实注册表状态；用户点击时乐观更新 + 异步写入注册表完成后对账，彻底消除首次点击回弹。
- **新手引导 Step 2/2 改为 0ms 立即全节点并发选优，未完成前不挂死假「最优节点」（BUG-312）**：
  - **现象**：进入 Step 2/2 后界面首先显示了订阅自带的第 1 个默认节点作为「当前最优节点」，测速失败后才进行全节点选优，给用户造成“测速第一次必然失败”的困惑；
  - **从一开始就全节点并发选优**：取消等待，进入 Step 2/2 第 0 毫秒立即在后台触发全量并发测速择优（`triggerAutoSelect` `select=true`）；
  - **未测速前位置空置、真实跑赢才展示**：在并发测速选优未完成前，「当前最优节点」位置保持空置，状态明确提示「正在并发测速并自动选优最快节点…」；待后台实际跑赢并确认最低延迟后，才展示「🌐 当前最优节点」及精确延迟胶囊，体验顺畅自然。

---

## v3.2.1

### ✨ Proactive Node Benchmarking & One-Click Re-test in Onboarding

- **首次使用向导弹窗（`FirstRunGuideDialog`）Step 2/2 新增「🔄 重新测速并优选节点」主动引导闭环（BUG-311）**：
  - **一键重测并自动择优按钮**：当节点测速超时（`0 ms`）或等待超时未确认时，不再仅展示静态文字提示，而是在状态卡片内直接提供醒目的 **「🔄 重新测速并优选节点」** 按钮；点击后立即触发后端全节点并发测速（`triggerAutoSelect` `select=true`），从订阅全部节点中重新挑出延迟最低的可用节点并自动切换；
  - **建设性行动指引文案**：将超时提示升级为清晰的行动引导（「当前节点响应超时，可点击下方按钮自动重新测速并切换至最快节点；您也可以直接进入主界面手动选择其他节点」），彻底消除新手用户的困惑；
  - **进入 Step 2/2 自动兜底测速与 `DelayManager` 实时联动**：打通 `DelayManager` 测速缓存监听（无需等轮询即可毫秒级响应后端并发测速结果），并在进入 Step 2/2 后若 2.5 秒内尚无有效延迟自动后台触发一次全量并发测速优选。
- **修复首次导入订阅时 `isImportingRef` 门闩误拦截自动测速优选的时序竞态（BUG-311）**：
  - **现象**：`handleImportProfile` 在调用 `await mutateProfiles()` 更新 `currentProfileUid` 时，`isImportingRef.current` 仍处于 `true`（直到 `finally` 块才释放），导致新订阅触发的 `useEffect` 在首行检查 `if (isImportingRef.current) return` 时直接提前返回，跳过了首次导入后的自动并发测速优选；
  - **修复**：在导入与配置落盘完成、`await mutateProfiles()` 触发状态变更前即释放 `isImportingRef.current = false`，确保首次导入后自动测速优选 100% 正常执行。

---

## v3.2.0

### ✨ Zero-Download Rule Pruning & First-Run Guide Experience Perfection

- **剥离机场订阅未引用的残留 `rule-providers`，实现首次启动 100% 零外部规则下载（BUG-310）**：
  - **现象**：部分机场原始订阅 YAML 自带了额外的 `rule-providers`（如 `China-Site.mrs`、`China-IP.mrs`、`Local-IP.mrs`）；虽然 Clash Mini 在 `enforce_mini_agreements` 中已用内置精简规则覆写了 `rules:`（未引用那些规则集），但保留在 `rule-providers:` 中的残留定义仍会触发 Mihomo 内核在首次启动时联网下载数百 KB 无用规则文件；
  - **修复**：按最终生效的 `final_rules` 中 `RULE-SET,<name>` 实际引用的名称集合（默认仅有随包预置的 `gfwlist`）自动剔除未引用的 `rule-providers`，确保 Clash Mini 分流所需的 `gfwlist.yaml`、`Country.mmdb`、`geosite.dat` 100% 随安装包预置，首次启动零外部规则拉取。
- **首次使用向导弹窗（`FirstRunGuideDialog`）Step 1/2 回车直通导入与剪贴板联动（BUG-310）**：
  - **全窗口 `Enter` 监听兜底**：在弹窗 `Paper` 监听基础上新增 `window` 级 `keydown` 兜底监听（配合 `submittingRef` 防重入锁），解决首次启动延迟弹窗或异步剪贴板探测后焦点停留在 `document.body` 时按回车无响应的问题；
  - **剪贴板订阅一键回车直导**：当输入框为空且剪贴板中已存在订阅链接时，无需先点击横幅或手动粘贴，直接按 `Enter` 键（或点击「立即导入并开启」、点击输入框右侧 `↵` 图标）即可自动填入剪贴板订阅链接并立即开始导入；
  - **切回窗口自动重探测剪贴板**：监听窗口 `focus` 与 `visibilitychange` 事件，用户在打开软件后切去浏览器复制订阅链接再切回软件，即刻自动识别并支持直接按 `Enter` 导入。
- **修复首次使用向导弹窗（`FirstRunGuideDialog`）Step 2/2 误报「系统代理未开启」的问题（BUG-310）**：
  - **现象**：`getSystemProxy` 查询仅在打开设置抽屉时才启用，引导弹窗期间 `sysproxy` 恒为 `undefined`，且在 TUN 模式下 `sysproxy.enable` 本就为 `false`，导致旧逻辑 `!sysproxy?.enable` 在代理和节点已经正常工作时仍 100% 误报「⚠️ 系统代理未开启，请在设置中开启后再试」；
  - **修复**：改用 `verge.enable_system_proxy || verge.enable_tun_mode || sysproxy?.enable` 判定真实流量接管状态，并在 Step 1/2 导入成功时若检测到系统代理与 TUN 均未开启则自动开启系统代理，彻底消除误导提示。

---

## v3.1.9

### 🚀 Zero-Wait First-Run Routing & Onboarding Polish

- **GFWList 规则集随安装包预置 + 运行期 24 小时定时更新闭环（BUG-309）**：
  - **现象**：全新安装首次启动时，本地 `ruleset/gfwlist.yaml` 尚未存在，内核需等待后台节点并发测速完成并拉回规则文件后 `RULE-SET,gfwlist,PROXY` 才生效；在此之前用户若根据引导立即打开 GitHub 或 YouTube，会因规则集为空全部漏入 `MATCH,DIRECT` 直连超时（需等数分钟才通）；
  - **发版自动拉取最新打包**：`scripts/prebuild.mjs` 新增 `resolveGfwlist` 任务，每次构建/发版时主动从多镜像源拉取最新 `Loyalsoldier/clash-rules` 的 `gfw.txt`（约 `95 KB`，6,500+ 条境外域名规则）并校验打包进 `resources/gfwlist.yaml`；
  - **启动早期 0ms 释放到位**：`init_resources()` 在启动早期（内核拉起前）将随包 `gfwlist.yaml` 释放至运行目录 `ruleset/gfwlist.yaml`，使全新安装第 0 毫秒即具备完整境外域名分流能力，彻底省去首次启动拉取等待；
  - **保留 24 小时定时更新且不回退**：继续保留 `rule-providers.gfwlist` 的 `interval: 86400`（24 小时）经 `PROXY` 自动定时更新；日常重启时若运行目录规则已被内核更新（`dest_modified > src_modified`），自动保留最新规则不被旧随包文件覆盖。
- **首次使用向导弹窗（`FirstRunGuideDialog`）标题与步骤胶囊居中对齐**：
  - 将弹窗标题与 `STEP 1 / 2`、`STEP 2 / 2` 胶囊统一调整为水平居中排布，视觉重心更稳重协调。

---

## v3.1.8

### 🐞 DNS Hygiene & Code Quality

- **订阅 `dns.nameserver` 境外明文 UDP 上游自动改写为 DoH（BUG-308）**：
  - **现象**：部分机场订阅在 `dns.nameserver` 中自带明文 `8.8.8.8` 等境外公共 DNS，在 `respect-rules: true` 下内核自身 DNS 查询命中代理规则穿代理；当活跃节点为 `anytls` 等 TCP 承载协议时，UDP 查询需走 UDP-over-TCP 新建会话，建连速度慢于境内 DoH，在内核 DNS 并发竞速中必被取消并刷出 `failed to create session: dial tcp <node>: operation was canceled` 告警；
  - **修复**：`enhance` 管线新增 `sanitize_foreign_plain_dns_upstreams`，将 `dns.nameserver` 中 Google（`8.8.8.8` / `8.8.4.4`）与 Cloudflare（`1.1.1.1` / `1.0.0.1`）的明文 UDP 形式（裸 IP 或 `:53` 端口）自动改写为 `https://<ip>/dns-query` DoH，同时严格保留 `default-nameserver` 明文引导项、境内明文 DNS 及已加密上游不变。
- **清零 `clippy --all-targets` 测试与诊断模块存量告警**：
  - 清理 `diagnostics.rs`、`migrate.rs` 与 `enhance/mod.rs` 中的 `field_reassign_with_default` 及测试断言告警，确保 `pre-push` 静态检查门禁零告警全绿通过。

---

## v3.1.7

### ✨ Onboarding Vertical Hierarchy & Narrow-Window Aesthetics

- **首次使用向导弹窗（`FirstRunGuideDialog`）竖屏主从层级重构（BUG-307）**：
  - **主标题与步骤标识上下分行**：将弹窗顶部主标题（「🎉 欢迎使用 Clash Mini」/「🚀 订阅已就绪」）与从属步骤胶囊（`STEP 1 / 2` / `STEP 2 / 2`）由左右并列改为上下主从两行，消除窄窗口下主标题被挤压折行的问题；
  - **粘贴按钮与回车提示上下居中分行**：将订阅输入框下方的「📋 一键粘贴剪贴板链接」与「提示：按 Enter 键即可导入」改为上下两行居中排布，同时取消剪贴板智能探测提示条的单行省略截断，三大核心特性胶囊改为自适应均分撑满整行；
  - **「当前最优节点」标签与节点全称上下分行**：第一行展示「🌐 当前最优节点」标签与右侧「⚡ xx ms」实测延迟胶囊，第二行由节点完整名称独占整行宽度展示，彻底解决长节点名称被截断一半的问题；
  - **底部操作按钮双行居中满宽排布**：第一步与第二步底部操作区（`DialogActions`）统一改为纵向两行居中满宽布局（主操作按钮在上、「稍后手动配置」/「进入主界面」独立在最下方一行），彻底消除窄窗口下双按钮并列拥挤。

---

## v3.1.6

### ✨ Connections Table & Wide-Window Layout Improvements

- **宽窗口路径控制表格「路由」列支持点击循环排序（活跃 & 历史连接通用）**：
  - 为 `ConnectionTable` 的 `chains`（路由）列补齐 `accessorFn`（按实际展示的「代理 / 直连 / 阻断 / 其它」路由类别提取排序键），支持与「链接目标」列一致的点击切换 **升序（`▲`）→ 降序（`▼`）→ 取消排序**，并将列宽由 `50px` 拓宽至 `64px` 防止排序箭头折行截断。
- **修复连接表格无法上下滚动的问题（保持隐藏滚动条、鼠标滚轮丝滑滚动）**：
  - 修复 `ConnectionsPanel` 表格外层容器默认 `display: block` 导致内部 `flex: 1, minHeight: 0` 失效、虚拟列表被撑高至全量高度而被裁切的问题；补齐 `display: 'flex', flexDirection: 'column', height: '100%'` 纵向滚动链路，同时保持无滚动条的简洁视觉（`scrollbarWidth: 'none'`），活跃与历史连接均可通过鼠标滚轮顺畅上下滚动。
- **修复首次在设置界面将窗口拉至最宽时右侧路径控制面板偶发不出现的竞态（BUG-306）**：
  - **现象**：拖拽窗口边缘至最大宽度（`640px`）时，末帧 `onResized` 事件常在 `pointerup` 后的 200ms 冷却期结束前触发；旧逻辑在 `WindowProvider.checkMaximized` 中因 `isWindowResizing()` 直接丢弃该事件，冷却结束后又无新 `onResized` 触发，导致 `isMinimalWidth` 卡在 `true`，需来回调整窗口才显示右侧面板；
  - **修复**：移除纯内存计算函数 `syncGeometryAndLargeState` 前的 `isWindowResizing()` 拦截（0 次 IPC 调用），新增 `clash-mini-resize-ended` 收尾对账事件与 `toggleMaximize` 即时 `applyGeometry` 同步，确保首次拉宽或点击放大时右侧路径控制组件立即挂载显示。

---

## v3.1.5

### ✨ UI & Onboarding Layout Refinement

- **首次使用引导弹窗横向 100% 铺满默认窗口宽度（Full-Width Onboarding Dialog）**：
  - **现象**：初次启动默认窗口为 `330px` 窄竖条，此前 `FirstRunGuideDialog` 受 MUI `Dialog` 默认左右各 `32px` 外边距（共 `64px`）与内部 `px: 2.5`（共 `40px`）双重挤压，实际内容可用宽度仅剩 `226px`，在窄窗口中形成「窄条套窄条」的局促观感；
  - **优化**：显式声明 `m: 0, width: '100%'` 破除默认外边距挤压，并将内部横向内边距收紧为 `px: 1.5`，使可用内容宽度由 `226px` 拓宽至 `306px`（提升 +35%）；同时将底部主操作按钮设为 `flex: 1` 自适应撑满，大幅减少文本折行，视觉比例更加饱满舒展。

---

## v3.1.4

### ✨ Onboarding Experience & UI Consistency

- **首次使用向导全链路重设计与 GitHub Star 激励转化（First-Run Onboarding Redesign）**：
  - **两步式价值感知向导（`STEP 1 / 2` → `STEP 2 / 2`）**：新增顶部步骤胶囊徽章与三枚核心特性标识（智能优选低延迟节点 / 防 DNS 泄漏保护 / 轻量静默驻留）；
  - **剪贴板智能嗅探一键填入**：弹窗打开时自动静默检测系统剪贴板，若包含单行 `http(s)://` 订阅链接且输入框为空，展示可一键填入的横幅提示，实现零键盘输入导入；
  - **实时连通性仪表盘与开源支持卡**：导入成功后原地切换至第二步，实时展示当前最优出口节点名称与毫秒级延迟徽章，并新增暖金渐变 GitHub ⭐ Star 激励卡（含主按钮直达仓库测速点 Star 及次级 Wiki 指南入口）；
  - **顶栏帮助菜单常驻 Star 入口**：`?` 帮助下拉菜单首项升级为醒目的 **`⭐ 去 GitHub 点亮 Star`**（13 个语种资源全量同步对齐）。
- **顶部活跃节点栏与下方节点表格延迟颜色标准 100% 统一**：
  - **现象**：此前顶部活跃节点栏（`ActiveNodeStatusCard` / `getSignalIcon`）沿用了独立硬编码的旧分段阈值（`200 / 300 / 500ms` 及 `info.main`）与三分支胶囊底色，导致同一延迟数值在 `200 ~ 4999ms` 区间内顶部栏与下方节点表格（`ProxyItem`）呈现出截然不同的颜色；
  - **修复**：在 `src/services/delay.ts` 中收敛出共用颜色解析函数 `resolveSignalDelayColor`，使顶部活跃节点栏与下方节点表格 100% 共享 `formatDelayColor` 单一真源（`< 250ms` 绿色 `success.main`、`250 ~ 399ms` 主题色 `primary.main`、`400 ~ 4999ms` 橙色 `warning.dark`/`warning.main`、`0` 或 `>= 5000ms` 红色 `error.main`），同步修复胶囊背景色映射并补充深浅色主题全区间单测。

---

## v3.1.3

### 🐞 Fixed Bugs & Core Lifecycle

- **关闭 TUN 模式后彻底释放系统服务并切回用户态 Sidecar（BUG-305 / F-01）**：
  - **现象**：此前从 TUN 模式切回「系统代理」或「手动模式」时，仅执行 `UpdateFlags::CLASH_CONFIG` 热重载，Mihomo 内核仍继续驻留在高权限 Windows 服务（`RunningMode::Service`）中运行，未释放服务句柄也未切回普通用户态 `Sidecar`。同时前端开启 TUN 时在 `patchVerge` 之后又重复调用了一次 `restartCore()`，造成双重重启延迟。
  - **修复**：后端 `determine_update_flags` 对比修改前后的 `enable_tun_mode` 与当前 `RunningMode`，开启或关闭 TUN 时均自动附加 `UpdateFlags::RESTART_CORE`，在关闭系统代理时先清理注册表再重启切换运行模式，并在 `RESTART_CORE` 已执行时跳过冗余热重载；前端移除重复的 `restartCore()` 调用并统一刷新系统运行态。
- **Win32 `WM_SIZING` 防上边缘缩放下移钩子 100% 挂载生效（BUG-305 / F-02）**：
  - **现象**：`setup_wm_sizing_hook` 原先仅在 `RunEvent::Ready` 中调用，比异步创建主窗口早约 0.5 秒触发，导致首次冷启动时 `get_webview_window("main")` 返回 `None` 跳过安装；且旧的全局重入锁在轻量模式销毁并重建主窗口后阻止为新 HWND 重新挂载钩子。
  - **修复**：将 `setup_wm_sizing_hook` 迁入 `build_new_window` 窗口创建后立即执行，并改用 `HOOKED_HWND` 按窗口句柄原子判重，确保初次启动与轻量模式唤醒重建窗口后均 100% 生效。
- **单例唤醒补齐 `clash-mini://` 协议匹配并修复 Deep Link 参数截断（BUG-305 / F-03）**：
  - **修复**：`check_singleton` 新增 `clash-mini:` 与 `clash-verge:` 协议前缀识别，改用 `.query(&[("param", param)])` 自动对含 `&` 的订阅 URL 进行百分比编码，防止服务端查询参数截断；非 `--silent` 普通二次启动时正确唤醒已有实例主窗口。

### ⚡ Performance & Bundle Size Optimization

- **剥离未使用的 Monaco Editor 子系统与 16 个冗余依赖（BUG-305 / FE-01, FE-02, FE-04, FE-08, FE-09, FE-10）**：
  - 移除零引用的 Monaco 编辑器组件、YAML Worker 及 16 个未使用的 npm 依赖包（`node_modules` 净减 122 个包），前端 `dist/` 构建产物直降 **>4.4MB (>60%)**；
  - 清理 4 个无引用历史基础组件、约 560 行未使用的手动出站代理配置与 WebDAV 类型定义、以及后端 13 语种共 52 处孤立 i18n 键；`vite.config.mts` 移除遗留的 `safari>=14` 目标，进一步缩减 polyfill 体积。
- **前后端热路径与渲染生命周期优化（BUG-305 / F-04, F-05, F-06, F-07, FE-03, FE-05, FE-06, FE-07）**：
  - `get_proxy_addr` 改用强类型轻量结构体单次读取并反序列化 `clash-mini.yaml`，消除 fallback 阶段的二次磁盘读取与全量动态 AST 构建；
  - 残留核心清理改用 `System::new_with_specifics` 仅扫描进程列表，避免枚举磁盘/网卡/传感器带来的 50~150ms 阻塞；后台监控任务覆盖前显式 `abort` 旧句柄；系统服务管理命令统一解析 `%SystemRoot%\System32\sc.exe` 绝对路径并规范化安装器路径；
  - `useProxyDelayState` 改用 `useReducer` 惰性初始化消除节点卡片挂载时的首帧双重渲染；`FirstRunGuideDialog` 解耦为细粒度 Context 订阅；`ProxyRenderComponent` 移除无效的 `useVerge` / `useIconCache` 行级订阅；收敛 `useSkinControls` 与 `useCustomTheme` 的 `controlSkin` 状态为单一真源。

---

## v3.1.2

### 🐞 Fixed Bugs & Threshold Consistency

- **前后端判死阈值分裂修复：前端单一真源补齐 2000 → 5000 同步（BUG-304 收尾）**：
  - **现象**：v3.1.1 中后端 monitor.rs 判死阈值已放宽至 5000ms，但前端 `NODE_DELAY_MAX_MS` 仍停留在 2000ms——实测延迟 2000~5000ms 的「拥塞期慢而可用」节点，后端判定存活，UI 却照样红字 Time out 并沉底排序，BUG-304 的现象在显示层复发。
  - **修复**：前端延迟单一真源（`src/services/delay.ts`）、后端 timing 模块的第二处同语义常量（`src-tauri/src/constants.rs`）与两处注释口径统一同步为 5000ms，与 monitor.rs 单一真源完全一致。
  - **回归锁定**：新增 BUG-304 阈值同步用例——前端真源必须恒等于 5000、3000ms/4999ms 按有效延迟呈现、恰 5000ms 才判 Timeout，防止后续再漂移。

---

## v3.1.1

### 🐞 Fixed Bugs & Congestion-Tolerant Speed Test

- **链路拥塞期活节点被整组误判为断流，UI 全员 Time out（BUG-304，双路对照监控实证）**：
  - **现象**：节点列表频繁整批转 Time out，数分钟后自行恢复；同一时刻绕过内核从物理网卡直连同一节点服务器 TCP 握手仅 222~464ms，节点服务器与本地宽带均正常。60 秒周期双路对照监控（内核测速 vs 物理直连）捕获到链路拥塞簇：TCP 握手在 106ms ↔ 2149ms 之间以约 5 分钟为周期成簇波动，机场中转集群与 hy2（UDP）节点则确属机场侧故障/UDP QoS。
  - **根因**：节点判死阈值与批量测速超时共用 2000ms 单一真源。拥塞簇内 TCP 握手即需 1.1~2.1s，叠加 TLS 握手与 204 探测往返后，「慢而可用」的活节点总耗时稳定超过 2s 预算，被整组误判为断流；下一轮 300s 测速周期到来前 UI 一直显示全员 Time out。
  - **修复**：判死阈值与批量测速超时统一 2000ms → 5000ms（`NODE_DELAY_MAX_MS` 单一真源，同步驱动探针超时、判死阈值与有效延迟区间三处语义）。5s 预算可覆盖拥塞期「慢而可用」的节点；真死节点（机场集群故障）5s 内同样超时，不会产生误活。

### 📖 Engineering Standards

- agreements 新增 BUG-304，完整归档本次「双路对照抓现行」的诊断方法（内核测速与物理直连并行采样，异常组合自动标注 KERNEL-FAULT / LINK-CONGESTION），供后续同类「是机场还是程序」争议复用。

---

## v3.0.10

### 🐞 Fixed Bugs & Accurate Status Display
- **已断流的节点在节点列表里仍显示绿色旧延迟（BUG-303，3.0.9 现场实证）**：
  - **现象**：活跃节点栏已显示 Time out，同一个节点在下方的节点列表里却是绿色的 106ms；点它重新测速依然 Timeout，列表里的数字纹丝不动。
  - **延迟取值改为三级真源**：内核拨测失败时只把节点标记为不可用、**不再追加 history**，history 会永久停在最后一次成功的那个值。此前前端查不到本次测速结论时会无条件回落到 history，等于把「过去的成功」当成了「现在的延迟」。现在回落前先校验内核存活状态与记录新鲜度——已判死、或记录早于测量组 2 个周期（10 分钟）的，一律按 Timeout 呈现。
  - **本次测速结论仍然优先于内核存活标记**：依《设计契约 5.8》，测速链路失真时内核会把全组置为不可用，若以它优先会让整个列表瞬间全红。因此已有真实测量结果时仍以测量结果为准。
  - **同一节点的延迟订阅改为支持多个订阅者**：活跃节点栏与列表项一直在监听同一个节点，旧实现里后注册的会顶掉先注册的，被顶掉的那个从此收不到任何更新、永久停在挂载时的旧值。现在两者并存，注销时也只摘除自己那一个。
  - **自愈失败同样刷新前端数据**：此前只有选点成功才通知前端重拉代理列表，失败时不发，前端于是长期握着陈旧的内核存活状态与延迟。现在失败分支也会刷新，界面延迟与真实连通状态保持一致。

### 🧪 Tests & Engineering Standards
- 新增 6 例延迟呈现回归用例：覆盖「内核已判死不得回落 history」「history 超期不再冒充当前延迟」「时间格式异常时保守回落」「本次测速结论优先于内核标记」，以及多订阅者的同时通知与精确注销。
- 修正缺陷编号：本条此前误用了已被占用的 `BUG-288`，顺延为 `BUG-303`，全表 59 条编号复核无重复。
- 修复 `package.json` 与 `src-tauri/tauri.conf.json` 的格式化偏差，避免 CI `pnpm format:check` 门槛误红。

---

## v3.0.9

### 🎨 UI & Minimalist Design
- **极窄隐匿模式窗框发光装饰移除（回归极简纯净边缘）**：
  - 用户在极窄且极小高度（≤126px）静置 10 秒后，标题栏依然自动平滑隐藏、内容区撑满 100vh 且全区域可按住无缝拖拽；
  - 彻底删除 `GlowBorder` 边框组件及关联的 6 套皮肤渐变分支、LocalStorage 读取与全局事件监听器，避免任何潜在渲染与计算开销，呈现无多余修饰的极简纯净边缘。

### 📖 Architecture & Standards
- **窗口模式设计契约与架构清单同步定型**：
  - 《设计契约 2.6》正式更名为「极窄隐匿模式（自动隐藏标题栏规范）」，同步更新为纯净无装饰定型说明；
  - 修正 `docs/window-mode-optimization-checklist.md` 中过期的 135px 阈值与 `GlowBorder` 行号引用；后端 `window.rs` 相应更新自绘注释。
- **新增附录 B《已知非缺陷（NOT A BUG）》日志判据规范**：
  - 基于现场日志实证，系统性归档境内直连抖动（`GeoIp/cn` i/o timeout）、核心退出批处理取消（`operation was canceled`）以及节点侧拨号超时（node-health）三大类常规日志现象；
  - 确立两点可复现通用判据，杜绝将正常生命周期与网络抖动误判为配置/规则缺陷而反复立项排查。

---

## v3.0.8

### 🐞 Fixed Bugs & DNS Reliability
- **DoH 上游辅 IP 漏入直连，`8.8.4.4:443` 超时刷屏（BUG-302，3.0.7 现场实证）**：
  - **主辅 IP 对偶补齐**：`dns.fallback` 里只写 `8.8.8.8` 时，内核解析 `dns.google` 得到的辅 IP `8.8.4.4` 此前没有任何规则接住，一路漏到 `MATCH,DIRECT` 直连失败（3.0.7 日志实证 29 条 `dial DIRECT (match Match/) mihomo --> 8.8.4.4:443 error: i/o timeout`）。现在 Google DNS（`8.8.8.8` ↔ `8.8.4.4`）与 Cloudflare DNS（`1.1.1.1` ↔ `1.0.0.1`）的主辅对偶会自动补齐走代理规则，只配了主 IP 也能覆盖辅 IP。
  - **域名型上游改为按域名直连代理**：`https://dns.google/dns-query` 这类域名上游过去不生成任何规则，只能靠解析后的 IP 碰运气命中；现在生成 `DOMAIN,dns.google,PROXY`，内核建连时按域名直接走代理，并同步补齐其固定落地 IP（`8.8.8.8` / `8.8.4.4`）。
  - **规则仍全部从真实 `dns.fallback` 推导**：订阅换上游自动跟随，没有配置这些 DNS 的用户不会凭空多出规则；插入位置保持在 `RULE-SET,gfwlist` 之后、用户 `append-rules` 之前，不抢用户自定义规则的最终决定权。

### 🧪 Tests & Engineering Standards
- 新增 DoH 上游规则回归用例：覆盖「只配 `8.8.8.8` 时自动补齐 `8.8.4.4`」「只配 `dns.google` 时同时生成 `DOMAIN` 与落地 IP 规则」两种现场形态，并锁定主辅对偶与去重顺序。

---

## v3.0.7

### 🎨 Architecture & Code Elegance
- **窗口首帧状态镜像对齐**：
  - `WindowProvider` 提取首帧常量 `initialIsMini`，确保 `isMiniStatus` 响应式状态与 `isMiniStatusRef` 镜像在第 0 帧绝对同步，消除异步微任务下可能存在的瞬态不一致隐患。
- **设计协议书全链路数值对齐**：
  - 《设计契约 2.6》正文全面同步定型为 126px 阈值与 189 物理像素描述，消灭历史重构遗留的数值漂移与表述分歧。
- **Rust 后端 Clippy 坏味道清零**：
  - 修复 `build.rs` if 折叠简化、`diagnostics.rs` 倒序 key 规整、`tun.rs` 优雅降级 `unwrap_or_default` 以及 `init.rs` match 逻辑分支优化，保持后端严苛的零警告零坏味道标准。

### 🧪 Tests & Engineering Standards
- **工程构建基底更新**：更新 `biome.json` 的 `$schema` 至 `2.4.13`，保持前端工程化规则库最新。

---

## v3.0.6

### 🐞 Fixed Bugs & Network Recovery
- **订阅占位假节点拦截与开机断网自愈修复（BUG-301）**：
  - **占位假节点精准拦截**：部分订阅将提示信息或广告伪装为节点（如 `server: '1'` 或纯汉字/无点域名），该类无效节点入选 `PROXY` 组首位会导致 TUN 模式下全系统流量打入死地址引起断网。引入严格的 `is_valid_node_server` 校验，仅允许合规的 IPv4/IPv6 或带点的有效 FQDN 域名，严禁无效占位节点入组。
  - **开机恢复自愈重试**：核心启动节点恢复逻辑增设 90 秒预算重试（3 秒间隔），解决开机瞬间内核尚未完全就绪导致恢复失败并落入 80 秒断流死循环的偶发故障。
- **极窄模式最小高度阈值终态定型（BUG-300 定型）**：
  - 门禁阈值由 121px 最终精确定型为 **`126px`**：在 Windows 最常见的 150% DPI 缩放下，$126 \times 1.5 = 189$ 恰为完全无余数的整数物理像素，彻底消除浮点舍入歧义，无需容差兜底即可实现像素级完美闭环。

---

## v3.0.5

### 🐞 Fixed Bugs & System Reliability
- **TUN 服务模式三层失效根治（BUG-298）**：
  - **服务就绪预算放宽**：SCM 首次启动等待预算从 5s 延长至 30s，消除高负载启动下的服务超时误判。
  - **预算与单次重试解耦**：将启动总预算（`timing::SERVICE_WAIT_MAX`）与单次请求重试（`max_retries`）拆分，杜绝重试耗尽导致虚假失败。
  - **锁外等待避免缓存踩踏**：内核重启引入锁外独立等待服务就绪，彻底避免读取到陈旧的 `Unavailable` 缓存而错误触发静默降级为 Sidecar 模式。
  - **状态事件保真同步**：降级与回退场景补发 `Handle::refresh_verge()` 事件，确保前端 TUN 状态开关与系统底层运行状态始终保持一致。
- **无框阴影消除与对称余量修正（BUG-300）**：
  - 修正无系统边框阴影后的垂直几何余量，窗口最小高度门禁从 135px 缩减调整为 121px，消除底部被吞噬的 14px 边距。
- **首次配置导入 Enter 键响应体验提升（BUG-299）**：
  - 订阅导入弹窗将 Enter 监听提升至 Dialog Paper 层，当输入框失去焦点后在弹窗任意位置按下回车键均可触发导入，并完善 IME 输入法及按钮聚焦防护。

### 🧪 Tests & Engineering Standards
- **工程质量与 Lint 治理**：清零 Biome 历史存留的 3 个 errors 与 15 个 warnings，代码合规率达 100%。

---

## v3.0.4

### 🐞 Fixed Bugs & Window Mechanics
- **极窄模式物理像素判定与空闲计时器自续期（BUG-297，标题栏自动隐藏失效修复）**：
  - **从视口粗估转向物理像素权威判定**：废除基于视口整数 CSS 像素的模糊比较（150% 缩放下 135px 高度对应的 203 物理像素换算为 135.33 CSS 像素被视口进位上报为 136，与 135 门禁永久冲突导致无法触发隐藏）。改由窗口内尺寸物理像素域权威判定：`物理像素 ≤ 阈值 × 缩放因子 + 1 物理像素容差`；提取 `src/utils/mini-window.ts` 统一计算与 69 项单元测试。
  - **空闲倒计时局部递归自续期**：将 `resetIdleTimer` 重构为局部递归函数 `arm()`，触发后无条件重新排程；彻底消除旧实现因条件不满足提前 `return` 导致计时器永久自杀失效的缺陷。
  - **窗口尺寸变动即时防抖续期**：在 `onResized` 事件入口每帧即时续期定时器，杜绝长拖拽窗口中途隐匿闪变。

### 🧪 Tests & Engineering Standards
- **工程构建与规范**：`biome.json` 排除外部插件 crate 与生成物，统一格式化与代码风格规则。

---

## v3.0.3

### 🐞 Fixed Bugs & Window Mechanics
- **极小窗口自动隐藏标题栏（极窄隐匿模式）DPI 容差修复**：
  - **消除高 DPI 缩放下亚像素浮点漂移**：在 Windows 125%/150%/175% 等非整数缩放屏幕下，物理最小高度经 WebView2 换算为逻辑像素时带有微小浮点量（如 150% 下为 135.33px），严格整数比较导致门禁判定失效。将所有宽度与高度阈值比对统一升级为 `Math.round()` 取整容差校验，严格落实《设计契约 2.6》中「极窄且极小高度静置 10 秒自动隐藏标题栏并呈现 GlowBorder」的规范；
  - **极窄模式退出行为对称**：在窗口 Resize 监听中增加高度退出判定，当用户将窗口拉高脱离 135px 极简高度时，立即退出极窄模式恢复标题栏；
  - **唤醒重置计时器**：在点击窗口或恢复标题栏时重新武装 10 秒空闲倒计时，支持无交互后再次平滑自动隐匿。
- **窗口几何状态恢复（Window State Restore）DPI 容差兼容**：
  - 后端窗口状态恢复机制同步引入 `is_geometry_valid` 容差校验与边界 `.clamp`，防止 150% 等缩放下记忆尺寸回算微小偏差导致保存的窗口几何被误杀重置。

---

## v3.0.2

### 🐞 Fixed Bugs & Window Mechanics
- **窗口无框缩放手柄精度重构（彻底消除 1px 浮点抖动与跳宽）**：
  - **物理像素全链路下发**：前端计算、暂存与落地全链路改为整数物理像素（`physW`/`physH`/`physX`/`physY`），落地直接构造 `PhysicalPosition` 与 `PhysicalSize` 下发，彻底剔除 `physical -> logical -> physical` 双重浮点舍入导致的边缘细微漂移；
  - **锚定边精确反推**：西/北方向拖拽位置改由固定的对边反推（`physX = startPhysX + startInnerW - physW`），在尺寸被 clamp 到最小/最大边界时右边缘与底边缘绝对锁定不动；
  - **未拖拽维度原样透传**：只对当前拖拽维度执行 clamp 约束，未变化维度直接沿用拖拽起始物理尺寸，修复停在最小宽度时拖动上下边缘导致宽度被顶大 1 物理像素的偶发跳动；
  - **最小尺寸与旧版排版对齐**：最小尺寸由 285×142 调整为 271×135，配合 `shadow(false)` 消除无框系统阴影内缩量（150% DPI 下 22×13 物理像素），使窄窗内容宽度与旧版视觉绝对一致。
- **窗口几何持久化稳定性与 I/O 调优**：
  - 节流策略优化为「1000ms 节流 + 尾随补写（Trailing Sync）」：拖拽过程每秒最多写入一次，拖拽停止后的终值无条件可靠落盘，杜绝拖拽完立刻退出导致最后位置丢失；
  - 引入递增序列版本号与锁判序机制，销毁前的即时写与后台节流写并发时自动丢弃过时旧值，消除并发竞态覆盖；
  - 尺寸守卫增加 1px DPI 容差，修复 150% DPI 下最小宽度回算为 270.67 时被判定为无效尺寸导致永不落盘的问题。
- **多显示器拔插脱屏自动居中保护**：
  - 窗口唤醒与激活阶段（`activate_window`）调用 `is_position_on_screen` 检查窗口坐标，当副屏断开导致窗口落入桌面可视区域盲区时，自动调用 `center()` 居中重置；
  - 排除最小化状态判定（跳过 Windows 最小化坐标 `-32000`），避免从任务栏恢复窗口时意外被居中重置原位置。
- **无框 1px 拟物微边框补齐**：
  - 布局主容器 `.layout` 增加 `box-shadow: inset 0 0 0 1px var(--theme-border)`，利用内阴影恢复无框模式下 1px 立体微边框，且完全不占用盒模型空间、不影响内部客户区与拖拽手柄几何计算。

### 🧪 Tests & Engineering Standards
- **窗口几何重算单测全覆盖**：新增 `src/utils/resize-geometry.test.ts`（18 个测试用例），完整覆盖四向拖拽、极值钳制、对边锁定、非拖拽维度透传、100 帧累积零漂移以及 125%/150% 等高 DPI 缩放场景。

---

## v3.0.1

### 🐞 Fixed Bugs & Reliability
- **开机自启改为注册表实现，并补上启动对账**（修复「开关显示关，开机却照样启动」）：
  - 自启介质由 Windows 计划任务改为注册表 `HKCU\SOFTWARE\Microsoft\Windows\CurrentVersion\Run`。旧方案的三处缺陷叠加导致该问题：卸载脚本从不清理计划任务（`installer.nsi` 全文无 `schtasks`），老版本建的「Clash Mini」任务会残留到新安装上；自启状态只在用户拨开关时才写入，启动流程没有任何对账；开关只绑配置值，真实状态是盲区；
  - 现在每次启动都以配置为准重写一次真实状态；新版首次启动会清理历史计划任务（不提权、不弹 UAC）；
  - 设置里的开关改为显示系统真实状态（读注册表），配置值仅作回退；写入失败时回滚乐观状态并重拉真实值，不会停在自相矛盾的状态上。
- **修复开启「静默启动」后手动启动被误判**：此前只判断配置项、不看启动参数，导致手动双击桌面快捷方式也被当成静默启动，直接进入轻量模式、主窗口不显示。现统一补上 `--silent` 参数判定，与开机自启通道口径一致。
- **DNS 防投毒规则排除内网地址**：为 `dns.fallback` 上游生成的「强制走代理」规则现在会跳过私网、环回、链路本地与 ULA 地址，避免误伤局域网网关和本地 DNS 服务。
- **全局代理模式不再插入 IPv6 直连分流**：IPv6 兜底规则（`GEOIP,CN,DIRECT` + `IP-CIDR6,::/0,PROXY`）仅在 GFWList 模式下生效；当用户选择「代理全部流量」时直接走 `MATCH,PROXY`，保持全局代理语义完整。

### 🧪 Tests & Engineering Standards
- **删除计划任务实现**：`utils/schtasks.rs`（497 行）整体移除，连带删掉仅为解析 `schtasks.exe` 中文输出而存在的 OEM/ANSI 代码页解码逻辑；自启改由已注册的 `tauri-plugin-autostart` 提供。
- 新增纯函数单测 `dns_fallback_upstreams_are_forced_through_proxy` 与 `extract_upstream_host_handles_all_mihomo_forms`（覆盖标量/列表、六种上游写法、内网过滤与去重）。
- 自启状态读取改用 `try_state`，避免插件注册失败时 `autolaunch()` 直接 panic。

---

## v3.0.0

### 🚀 New Features & User Experience
- **全新首次使用引导系统（Interactive Onboarding Guide）**：
  - **全新安装智能感知**：程序初始化时通过纯函数 `hasRealProfileItem` 判定是否存在有效订阅（精准过滤后端启动时无条件注入的内置 `Merge` / `Script` 配置），在全新安装环境下自动弹出新手向导，告别以往首次启动无提示、不知如何配置的困惑；
  - **渐进式导入向导**：
    - **Step 1 订阅导入**：清晰引导用户填入或粘贴机场/节点订阅链接，支持标准键盘快捷键及右键上下文菜单（剪切/复制/粘贴/全选/清空），具备严格的 `http/https` 协议校验；
    - **Step 2 连通性真实检验与就绪提示**：订阅成功导入并激活后，自动过渡至就绪验证状态。系统通过真实检测当前节点的有效延迟（`0 < delay < 2000ms`）确认代理可用性，并提供清晰客观的浏览器/系统代理使用引导，剔除不切实际的假定宣称；
  - **智能轮询与优雅降级**：
    - 连通性确认期间每 1.5 秒轻量刷新延迟状态；
    - 设 20 秒超时保护，超时若未测出延迟将诚实呈现温和降级提示，界面流程绝不卡死；
  - **防误触保护与随时重温**：
    - 弹窗拦截 Esc 键防止用户粘贴过程中误触关闭；
    - 左下角帮助菜单新增「新手引导」入口（该按钮位于底栏，窗口高度大于 830px 时显示），误关或老用户可重新打开，并重置回初始导入状态。

### 🐞 Fixed Bugs
- **全新安装默认关闭 Allow LAN / Allow IPv6**：`clash.yaml` 生成模板及兜底最小配置中的 `allow-lan` / `ipv6` 统一为 `false`，对齐 Mihomo 内核默认，确保初次启动时两个开关均处于关闭状态；既有用户配置不受影响。
- **新手引导弹窗文字反差修复**：retro-3d 皮肤下引导弹窗为金黄渐变底，原先的主题灰白次级文字几乎无法辨认；现按皮肤配套深棕系文字及深绿/深琥珀状态色，其他皮肤沿用主题色。
- **TUN 模式 IPv6 兜底断流修复（全新安装长时断流根因）**：
  - TUN 接管 IPv6 路由后，GFWList（纯域名规则集）无法匹配「纯 IPv6 真实地址」，此类流量全部漏到 `MATCH` 兜底；默认兜底为 DIRECT，境外/被投毒的 IPv6 目标直连即 `i/o timeout`，现场实测 375 条超时刷屏、表现为 TUN 长时间断流；
  - 现于 `MATCH` 之前固定注入 IPv6 兜底：`GEOIP,CN,DIRECT`（境内 IPv6 走随包携带、离线可用的 `Country.mmdb` 直连；mihomo 的 `GEOIP` 自动覆盖 IPv4/IPv6）+ `IP-CIDR6,::/0,PROXY`（其余 IPv6 经节点 IPv6 出站，实测可用）；
  - **两条兜底均不带 `no-resolve`**：带 `no-resolve` 的 IP 类规则对域名目标直接跳过（现场 85/375=22.7% 超时目标是域名），去掉后由内核先解析再判定，解析出 IPv6 的域名同样被接住；仅含 A 记录的域名行为不变。
- **DNS fallback 防投毒链路救活**：
  - `dns.respect-rules: true` 时，内核为解析域名发出的上游连接同样要过规则匹配；fallback 里的境外 DoH（1.1.1.1 / 8.8.8.8 / 8.8.4.4）会一路漏到 `MATCH,DIRECT`，在大陆直连被墙 → fallback 整链失效 → `fallback-filter.geoip` 防投毒能力等于关闭 → 投毒应答被采信后客户端反复连接不存在的地址，正是断流的深层根因（现场日志实证 `dial DIRECT --> 8.8.8.8:443 error`）；
  - 现由真实 `dns.fallback` 配置推导规则（不写死 IP，订阅换上游自动跟随），逐条生成 `IP-CIDR/<32 或 /128>,PROXY,no-resolve` 强制上游走代理；插入位置在 `RULE-SET,gfwlist` 之后、用户 `append-rules` 之前，不抢用户自定义规则的最终决定权；域名型上游无法静态表达、跳过。
- **节点选择快照/还原跳过内置出站**：冷启动「一个真实节点都没有」的窗口期里 PROXY 组以 `DIRECT` 临时兜底，此时照抄进快照、再在真实节点加载后还原必然报 `Selector update error: proxy not exist`；现快照与还原两侧均跳过 `DIRECT`/`REJECT`/`REJECT-DROP`/`PASS`/`COMPATIBLE` 内置出站，交由正常的自动选点流程。

### 🌐 Internationalization & Accessibility (i18n & A11y)
- **13 语种深度国际化收口**：
  - 覆盖全部 13 种支持语言（简体中文、繁体中文、英语、日语、韩语、俄语、德语、西班牙语、印尼语、土耳其语、波斯语、阿拉伯语、鞑靼语）；
  - 新手引导全部文案、帮助菜单、以及设置中心各模块（内核选择、系统代理、TUN 模式、自启动、网络协议栈等 75+ 个用户可见文本）全面收口至 i18n 资源文件；
  - `pnpm i18n:check` 实现 13 语种共 840 个键位 100% 对齐（0 缺失、0 冗余）；
- **无障碍访问（A11y）与语义规范**：
  - 修正节点列表 `aria-label` 国际化键名，移除掩盖类型的 `@ts-expect-error`；
  - 帮助图标补充 `aria-label`、`aria-haspopup` 与 `aria-expanded` 属性，读屏设备支持更加友好；
  - 导入弹窗与新手引导输入框的右键上下文菜单统一复用 `shared.actions.*` 国际化文案。

### 🧪 Tests & Engineering Standards
- **纯函数单测基线扩充**：
  - 新增 `src/utils/profile-items.test.ts` 纯逻辑测试套件，涵盖 6 组有效订阅判定的边界场景（空配置、内置项干扰、多协议项等）；
  - `enforce_mini_agreements` 规则断言随 IPv6 兜底更新（21→23 条）；新增 `dns_fallback_proxy_rules`（标量/列表混用、scheme、端口、h3 参数、去重）与 `extract_upstream_host`（mihomo 全部上游写法）纯函数测试；
  - 定时器与资源清理：引导组件卸载时严密注销所有超时与轮询计时器，杜绝内存泄漏；
  - 架构协议固化：在规范文档中沉淀有效订阅判定准则与用户可见文案 100% i18n 硬约束。

---

## v2.9.9

### 🚀 New Features & Engineering Enhancements
- **一键导出诊断包（Diagnostics Bundle）与交互体验升级**：
  - 「帮助」菜单新增「导出诊断包」功能，一键收集全量轮转日志（应用主日志 + `service`/`sidecar` 内核日志）、脱敏后的配置文件（`verge.yaml`、`profiles.yaml`、运行时 `clash-mini.yaml`）及系统与运行时状态摘要，自动打包至 `<app_home>/diagnostics/` 目录；
  - 导出成功后通过 `show_in_folder`（Windows 原生执行 `explorer /select,"<zipPath>"`，macOS `open -R`）在文件管理器中直接高亮定位选定生成的 zip 压缩包，免去翻找；前端导出过程提供 loading 交互通知反馈，防止重复触发。
- **配置格式版本迁移框架（`migrate.rs`）**：
  - `verge.yaml`、`profiles.yaml`、`clash.yaml` 统一纳入版本迁移框架，顶层维护独立于应用版本的 `config_version: u32`（缺失视为 v1）；
  - 启动时自动逐级纯函数迁移；迁移前自动备份为 `<文件名>.bak.v<from>`（备份失败则中止本次迁移，绝不在无备份时改写配置）；
  - `clash.yaml` 升级至 v2：自动将破坏性的 `tun.stack: "system"` 归一化为稳定可靠的 `"gvisor"`；
  - `enhance::merge_default_config` 在配置增强阶段显式跳过 `config_version`，保证生成的运行时配置 `clash-mini.yaml` 不混入非内核字段，杜绝潜在的配置校验失败隐患。
- **日志保留时长由 4.5 小时提升至 26 小时**：
  - 应用主日志 `app_log_max_count` 默认轮转数量从 8 个提升至 40 个（128KB × 40 ≈ 5MB），充分支撑过夜后反馈排查；存量用户旧默认值通过配置迁移 v2→v3 平滑升级，用户自定义值一律严格保留。
- **前端架构解耦与错误边界分级**：
  - 弹窗模块（`LayoutDialogs` / `ConnectionDetail`）补齐区域级错误边界，避免局部渲染异常导致全屏崩溃；
  - 将端口编辑态、allow-lan 与 ipv6 切换逻辑从 `_layout.tsx` 单体组件中抽离为独立的 `use-minimal-settings` hook。

### 🐞 Fixed Bugs & Reliability
- **前后端伪节点判定严格对齐，根除真节点误隐藏**：
  - **根因**：后端 `utils/node.rs` 采用「归一化 + 完全/前缀匹配」，而前端 `isDummyNode` 此前使用粗粒度 `includes` 子串匹配，导致 `日本群组-A`、`美国-网址专线`、`上海-群节点-01`、`HK-流量优化` 等真实节点被误判为伪节点从前端隐藏，引发「后端能选中、前端看不到」的高危不一致；
  - **修复**：前端逐条对齐后端逻辑，中文广告短语必须经归一化（多层剥外层包裹括号与通用前缀）后按完全或前缀匹配判定；英文广告词与 URL 协议头保留高置信度子串匹配；单测补充 31 项断言（含防误伤基线与有意漏判对齐）。
- **诊断包采集全方位安全与健壮性防护**：
  - **大日志尾部截断保护**：单文件设置 2MB 上限（`MAX_LOG_FILE_READ_BYTES`）与 60 个文件总数上限，日志超大时从尾部 seek 读取最新内容并扫描首个换行对齐完整日志行，防止内存或 zip 膨胀；
  - **修改时间优先级排序**：采集按 `mtime` 倒序截取，确保最新的应用日志与 service/sidecar 内核日志优先入包，不被老旧主日志占满上限；
  - **遍历安全与 ZIP 规范**：跳过目录符号链接以杜绝循环遍历环（并天然跳过 latest.log 软链去重），Windows 反斜杠统一转换为 ZIP 标准正斜杠；
  - **多层深度脱敏**：优先整行抹除 `Authorization: ...` 头与裸 `Bearer <token>`，再进行 URL userinfo 与通用敏感 KV 替换，杜绝 Token 泄漏；并将 CPU 密集正则任务放至 `spawn_blocking` 保护 tokio worker。

### 🧪 Tests & Engineering Standards
- **前端纯逻辑 Vitest 单测基线**：
  - 新建并扩充 Vitest 单测体系，涵盖「节点子集过滤」（`search-matcher.test.ts`）、「流量单位换算」（`parseTraffic.test.ts`）、「伪节点判定与防误伤」（`node.test.ts`）以及「延迟格式化与色值映射」（`delay.test.ts`），建立 31 项核心纯逻辑单测基线；
  - 清理后台监测模块中排障期的 18 处 `[探针]` INFO 打点，保持生产日志规范整洁。

---

## v2.9.8

### 🐞 Fixed Bugs & Reliability Enhancements
- **健康检查与测速地址全面 HTTPS 化**：
  - 默认测速 URL 从 `http://cp.cloudflare.com/generate_204` 升级为 `https://cp.cloudflare.com/generate_204`，未指定端口解析兜底由 80 改为 443；
  - 杜绝机场中间人、透明代理对明文 HTTP 80 端口测速请求的劫持、拦截或丢包，根除因此导致的虚假全超时（`all proxies timeout`）现象。
- **测速失真双重复核与误判抑制**：
  - 引入不同 CDN 体系的备用测速地址（`https://www.gstatic.com/generate_204`）；
  - 主测速地址整体失败时，自动调用备用地址复核；若主备双双失败，认定为测速链路异常，故障转移直接返回 `NoAction`，彻底抑制因测速链路异常引发的无效切点抖动与虚假判死。
- **失败服务器避让机制（宿主机级死循环防护）**：
  - 针对机场将数十个节点绑定在同一台物理宿主机的常见场景，节点被确认判死时，将其底层物理服务器记录入冷却表（10 分钟冷却）；
  - 自愈选点时优先剔除冷却表内的宿主机节点，彻底根除在单台故障物理机不同端口之间反复切换断流的打转死循环；
  - 配备防御安全阀：若剔除后无候选可用则自动回退全量；前端展示始终保留全量节点，不受避让机制影响。
- **自愈连续失败内核重启前增加 API 探活防线**：
  - 连续 3 次自愈失败后，在决定是否重启内核前先探测 Mihomo API 可达性；
  - 若 API 存活，识别为外部节点或国际出口故障，跳过内核重启并重置计数，等待节点网络自愈，彻底杜绝在外部波动期间反复重启内核撕裂本地 TUN 网络。

---

## v2.9.7

### 🐞 Fixed Bugs & Protocol Robustness
- **IPv6 本地与局域网直连规则全面补齐**：
  - 在路由规则中补齐 IPv6 本地回环（`::1/128`）、未指定地址（`::/128`）、唯一本地地址 ULA（`fc00::/7`）、链路本地地址（`fe80::/10`）、组播（`ff00::/8`）及 6 条 IPv4-mapped IPv6 私网直连网段，彻底杜绝在“代理所有流量”（`MATCH,PROXY`）下本机与局域网 IPv6 流量被误转到远端代理的问题；
  - IPv4 补齐链路本地地址 `169.254.0.0/16` 直连。
- **消除 dns.ipv6 脆弱耦合**：
  - 确立 `use_tun` 为 `dns.ipv6` 字段的单一真源，在 TUN / 系统代理 / 手动模式下均无条件把 `dns.ipv6` 同步为用户开关值，彻底解决原订阅缺少 `dns` 段时开关状态脱节的隐患。
- **DNS 劫持补齐 TCP**：
  - TUN 配置 `dns-hijack` 补齐 `tcp://any:53`，与 `any:53`（UDP）形成闭环，彻底堵死 TCP 53 端口的 DNS 旁路泄漏风险。
- **单节点测速实时性与准确性提升**：
  - 单节点显式测速强制绕过 30 秒缓存复用与 120 秒 history 兜底，确保点击即探活，彻底根除刚恢复网络时持续返回旧死状态的粘连假象。
- **系统设置开关乐观更新**：
  - 为 `patchVerge` 引入乐观更新与错误自动回滚，设置面板中的「开机自动启动」与「启动时最小化」获得 0ms 即时响应的原生丝滑手感。

---

## v2.9.6

### 🐞 Fixed Bugs
- **修复 Allow IPv6 开关在界面上点击后不切换状态的问题**：
  - **根因**：v2.9.4 为了防止 TUN 模式下 IPv6 绕过代理泄漏，在 TUN 模式下向运行时配置注入了强制顶层 `ipv6: true`（Mihomo 规范要求 `tun.inet6-address` 依赖顶层 `ipv6: true` 才会生效）。但前端设置界面的 Allow IPv6 开关此前直接绑定 Mihomo REST API 返回的运行时配置 `clashConfig.ipv6`，导致在 TUN 模式下无论用户如何点击关闭，页面读取运行时配置恒为开启，开关被强制弹回无法切换。
  - **修复**：
    - **UI 绑定与内核防泄漏二分解耦**：后端 `ClashInfo` 暴露用户在 `clash.yaml` 中持久化保存的真实设置字段 `ipv6` 与 `allow_lan`，前端界面开关统一绑定至 `clashInfo`，彻底解耦 UI 开关展示状态与底层 TUN 运行时防泄漏接管逻辑。
    - **乐观更新与即时响应**：前端切换开关时引入乐观更新与防抖同步，消除切换延迟，保证即点即响应并安全持久化。
    - **事件同步联动**：在 `verge://refresh-clash-config` 监听链中纳入 `getClashInfo` 重新拉取，确保配置热更新或外部变更时 UI 状态时刻与后端保持精准同步。

---

## v2.9.5

### 🐞 Fixed Bugs
- **修复 v2.9.4 引入的阻断性回归：TUN 模式下内核配置解析失败、节点列表完全不显示**：
  - **根因**：v2.9.4 的 IPv6 防泄漏修复将 `tun.inet6-address` 写为单个字符串，但 mihomo 内核要求该字段为前缀数组（`[]netip.Prefix`），YAML 反序列化直接拒绝，导致配置验证失败、内核无法启动、API 不可达，前端拿不到任何节点。
  - **修复**：`inet6-address` 改为按内核规范写入 YAML 序列，TUN 模式恢复正常启动与 IPv6 路由接管。

---

## v2.9.4

### 🐞 Fixed Bugs & Security Enhancements
- **修复 TUN 模式下 IPv6 流量绕过代理直连泄漏（防泄漏铁律）**：
  - **根因修复**：根据 Mihomo 官方规范，`tun.inet6-address` 必须在顶层配置中显式启用 `ipv6: true` 才会生效。此前当用户关闭「Allow IPv6」时，内核不具备 IPv6 收包能力，系统 `::/0` 路由仍指向物理网关，导致所有 IPv6 流量从物理网卡直连并 100% 绕过代理泄漏。
  - **路由全面接管**：TUN 启用时强制写入顶层 `ipv6: true` 并显式配置 ULA 地址 `tun.inet6-address`（`fdfe:dcba:9876::1/126`），使 TUN 网卡同时接管 IPv4 与 IPv6 默认路由，彻底杜绝 IPv6 旁路泄漏。
  - **开关语义二分与多模式统一**：
    - 顶层 `ipv6` 专职负责 TUN 路由接管与防泄漏；用户「Allow IPv6」开关专职控制 `dns.ipv6`（关闭时内核 DNS 不返回 AAAA 记录，应用自动回落 IPv4）。
    - 统一 `dns.ipv6` 在 TUN、系统代理与手动模式下的开关语义，关闭后非 TUN 模式下同样屏蔽 AAAA 解析，避免连接不通与无效重试。
    - 优化非 TUN 模式边缘行为：仅在订阅自带 `dns` 配置时同步开关值，不凭空生成冗余配置块。

---

## v2.9.3

### 🐞 Fixed Bugs & Performance Optimizations
- **后台监测与自愈探测策略重构（根治探测风暴与自激误报）**：
  - **按需降频探测**：`evaluate_failover` 改为依据缓存新鲜度决策，活跃节点健康且 `history < 60s` 时直接采信缓存，判死后 `10s` 内不重复拨测，消除稳态约 280次/分钟的探测风暴与自激误报。
  - **节点切换宽限期（60s）**：任何节点切换后 60 秒内为宽限期，期间失败判定只记录日志、不累计连续失败次数，防范新节点缓存未稳引发的频繁误判与乒乓切换震荡。
  - **自愈候选过滤加固**：选点兜底 history 严格过滤，仅接纳内核确认存活（`alive == true`）且 120 秒内新鲜的记录，杜绝不可达或陈旧死节点被选为最优节点。
  - **前端子集测速缓存复用**：前端发起的单点或子集测速，在测量组缓存数据新鲜（< 30s）时直接复用，避免单点测速频繁触发全组 70+ 节点拨测。
  - **自愈冷却日志升级**：自愈 60 秒冷却跳过日志级别由 debug 提升为 info，确保生产环境下自愈决策轨迹清晰可见。
- **子进程常驻与句柄泄漏彻底修复**：
  - **配置验证进程（`mihomo -t`）泄漏修复**：`validate.rs` 弃用内部丢弃子进程句柄的 `command.output()`，改为手动 `spawn` 与事件循环监听；超时（10s）后显式调用 `child.kill()` 并排空通道与残余输出，彻底消除孤儿验证进程常驻。
  - **启动脚本（`startup_script`）超时与泄漏防御**：启动脚本引入 30 秒超时控制（`STARTUP_SCRIPT_TIMEOUT_MS`），超时强行杀死脚本进程并排空管道，避免挂起脚本永久霸占系统资源。

### 🔍 Diagnostics & Telemetry
- **断流排障临时诊断探针注入**：
  - 在后台监测主循环与体检链路（主循环轮次、体检门控、`evaluate_failover` 各出口、全组拨测耗时、物理网络探活、自愈冷却等）注入前缀为 `[探针]` 的 INFO 级诊断日志，用于在实际应用中定位轻量模式下断流停滞与无法自愈的根因。

---

## v2.9.2

### 🐞 Fixed Bugs
- **单点测速 TUN 回环假死彻底修复（BUG-282）**：
  - 修复了在 TUN 模式下对当前活跃节点进行单点测速时，因流量回环导致测速必得 Timeout 的严重缺陷。将单点测速通道由直连内核 `/proxies/{name}/delay` 彻底重构为委托后端的统一测量组（`PROXY__METRICS`），与群发测速完全同源，彻底根除 TUN 回环。
  - 移除了前端自相矛盾的 1000ms 竞速超时截断，统一使用后端 2000ms 探针超时。
  - 确立单点测速三条核心契约（仅测量不切换节点、全组拨测换取无回环与数据源唯一、未真正执行禁止伪造超时）。
  - 补齐互斥抢占（`AUTO_SELECT_BUSY`）与未就绪（`AUTO_SELECT_NO_RESULT`）时的友好反馈与原值恢复，杜绝测速假死或谎报超时。
- **存量代码格式与 Lint 清理**：
  - 修复 `_layout.tsx` 中的 Biome 与 ESLint 格式警告，精简废弃的 `testUrl` 与 `urlMap` 状态管理。

---

## v2.9.1

### 🚀 Features & Architecture Optimization
- **工程全面收敛为 Windows x64 单一平台**：
  - 彻底精简并移除 macOS 与 Linux 平台的历史分支代码、构建脚本与资源配置，专注打造极致轻量稳定的 Windows x64 专用客户端。
  - 构建矩阵全面收敛，优化 GitHub CI 流程与构建产物配置。
  - 纯化 Windows 命名管道高并发通信、Win32 窗口生命周期与计划任务免 UAC 静默自启动。
  - 前端平台判定全面收敛为 Windows，纯化渲染原生 Windows 窗口控件。
- **构建体积深度瘦身**：
  - 移除 Alpha 测试内核支持，安装包体积减少约 13MB。
  - 生产打包关闭前端 sourcemap，进一步缩减壳体积并保护源码安全。
- **协议解析健壮性增强**：
  - 优化 `hysteria` 与 `anytls` 复杂 URL 拆分逻辑，先分离 query 参数再解析 userinfo，彻底解决账号密码或 query 含有 `@` 符号时导致的节点解析失败或截断问题。

### 🐞 Fixed Bugs
- **应用清单与单测套件健全**：
  - 修复 `cargo test` 二进制因缺失 Windows 应用清单导致通用控件库符号找不到的问题。
  - 修复单测在多线程并发执行时因共享全局 App handle 及草稿状态造成的偶尔崩溃或干扰，确保 143 项单元测试 100% 稳定通过。

---

## v2.6.8

### 🐞 Fixed Bugs
- **轻量模式唤醒后窗口尺寸恢复**：修复程序从轻量模式（托盘）唤醒后窗口一律回退到默认尺寸（285×680）的问题。退出轻量模式销毁窗口前先将当前 outer 尺寸写入 `window_state.json`，重建窗口时读取该尺寸恢复，不再丢失用户调整后的窗口大小。
- **兜底最小尺寸修正**：修复兜底最小窗口尺寸误用硬编码 200×200 的问题，改为使用极简窗口常量 `MINIMAL_WIDTH(285) × MINIMAL_HEIGHT(135)`，与小窗模式尺寸一致。

### 🚀 Features
- **窗口 resize IPC 并行化**：将自定义缩放手柄的 `setSize` 与 `setPosition` 合并为单次 IPC 往返，提升窗口拖拽调整大小时的流畅度。

---

## v2.6.5

### 🐞 Fixed Bugs
- **Tauri Window Activation Deadlock Fix**: Resolved a critical deadlock risk in `activate_window` where blocking mpsc channels held tokio worker threads. Rewritten to use async oneshot channels with a 5-second timeout.
- **Active Node Synchronization & Auto-Correction**: Fixed active node desync by snapshotting and restoring `PROXY.now` during core updater upgrades and config reloads. Frontend `activateSelected` now auto-corrects database config to match core node on failure or subset mismatch.
- **Subscription Dummy Node Normalization**: Normalization strips outer braces (e.g. `【】`, `[]`) and prefix markers before checking starts-with matching, preventing hidden advertising nodes from causing self-healing loops.
- **Warp visible Endpoint Logic Correction**: Fixed inverted logic check on `exit_lightweight_mode` which led to false-positive error logging.
- **Resize Handles rAF Leak Fix**: Added requestAnimationFrame cancel on component unmount in `resize-handles.tsx` to prevent memory/state leaks.

### 🚀 Features
- **Heartbeat Monitor Logging**: Added heartbeat logs to the background monitor thread for easier liveness diagnostics.
- **IPv6 Probe Target Parsing**: Added support for parsing IPv6 test URLs into `[addr]:port` format for host lookup probe.

---

## v2.6.4

### 🐞 Fixed Bugs (订阅伪节点混入 PROXY 组触发自愈死循环根治)
- **订阅源伪节点混入 PROXY 组触发自愈死循环根治**：修复了部分订阅源会在节点列表中塞入伪节点（如「网址：https://...」「官网」「剩余流量」「过期时间」「套餐到期」「续费」「公告」「购买」「群」等广告/资讯条目），这些伪节点进入 PROXY 组后，每次内核 `reload_config(true)` 会重置 `select` 策略组的 `now` 字段到列表首个节点（通常是伪节点），后台监测线程识别为异常节点后触发自愈切回真节点，下次 reload 又被重置回伪节点，形成无限死循环导致程序卡死的严重缺陷。本版本将伪节点识别函数 `is_dummy_node` 抽取到 `src-tauri/src/utils/node.rs` 共享模块，在配置生成 (`enhance::enforce_mini_agreements`)、节点恢复 (`lifecycle::restore_proxy_group_now` fallback 路径)、自愈判定 (`monitor::evaluate_failover`) 三个关键节点统一剔除伪节点，从源头到末端全链路根除伪节点进入 PROXY 组的可能，彻底斩断死循环。

---

## v2.6.3

### 🐞 Fixed Bugs (Resize 拖拽释放后尺寸乱晃根治)
- **拖拽释放后窗口尺寸无规律乱晃根治**：修复了在群发测速等高负载场景下进行窗口拖拽调整大小、释放鼠标左键后移动光标时，窗口尺寸依然会无规律乱晃的严重二次缺陷。根因是 Webview2 在繁忙期间会丢失 `pointerup` 事件，导致拖拽 Session 无法正常收尾。本版本在 `handlePointerMove` 顶部加装 `(e.buttons & 1) === 0` 鼠标按键掩码检测防线，并在所有 resize handle 元素上绑定 `onLostPointerCapture` 监听，双重保障一旦检测到左键已松开或指针捕获被系统强制释放，便立即主动触发 `handlePointerUp` 收尾重置，彻底斩断"假拖动"状态残留。

### 🚚 Docs
- **设计文档编码损坏修复**：修复 `clash_mini_agreements.md` 因错误编码保存导致整个文件中文全部变成乱码（2149 行变化）的严重问题，从历史提交恢复 UTF-8 内容并补录 v2.6.2 修订记录。

---

## v2.5.7

### 🐞 Fixed Bugs (唤醒首帧渲染根治)
- **从轻量模式唤醒后节点列表空白卡死修复**：修复了在从轻量模式（托盘）唤醒后，主窗口的代理节点列表偶尔出现彻底空白的严重逻辑缺陷。原逻辑将更新代理列表的 `refreshProxy` 动作挂起在 `waitForClashReady` 异步等待链之后，一旦唤醒时内核 API 响应延迟或返回超时，就会导致后续刷新被直接拦截跳过。本版本在唤醒分支的起点增加了无条件的优先刷新机制，在窗口显现的第一微秒发起 `refreshProxy({ forceFull: true })`，确保首帧列表瞬间呈现在界面上，彻底免除等待链阻塞的风险。

---

## v2.5.6

### 🐞 Fixed Bugs (轻量模式后台崩溃与断流根治)
- **轻量模式挂起断流与崩溃彻底修复**：由于轻量模式下主窗口被完全销毁，后台自愈测速结束后仍向失效的 Webview 窗口调用 `window.emit`，会在 Windows 平台上直接触发 Access Violation 内存段错误崩溃。这不仅会导致外壳进程悄无声息地暴毙，更会因命名管道（Named Pipe）异常中断 (Broken Pipe) 导致后台 Mihomo 内核进程直接挂死或退役，产生彻底断流。本版本在后端事件分发 `notification.rs` 头部以及自愈测速副作用分发处设立了双重轻量拦截防线 (`is_in_lightweight_mode`)，彻底熔断并禁止在轻量期间执行任何非法 emit，100% 杜绝了内存崩溃和连带断流，保障了常驻网络连接的持久稳健。

---

## v2.5.5

### 🐞 Fixed Bugs (专项死锁根治)
- **高负载群发测速下 Resize 结束死锁根治**：修复了在窗口可见且在群发测速期间，用户松开鼠标（退出拖拽）的瞬间窗口和托盘永久死锁冻结的致命缺陷。在前端 `resize-handles.tsx` 中引入了 200ms 的拖拽复位冷却机制 (Cool-down Reset) 以错开刷新 IPC 洪峰，并安全拦截丢弃了释放鼠标尾随抛出的最后一个系统级 `onResized` 垃圾事件，彻底净化了 EventPair 信道与 Windows 消息队列。
- **窗口初始参数获取并发化**：将用户开始拖拽瞬间串行执行的 3 个获取窗口尺寸参数 IPC 升级为 `Promise.all` 并发，大幅缩短首帧拖拽起步时的粘滞感。

---

## v2.5.4


### 🚀 Performance & Refactoring
- **单代理组架构极简化精简**：彻底清除了策略组下拉菜单 `GroupSelectMenu` 及其所有遗留残留状态。重构了后端 `calcuProxies` 数据服务，在源头直接获取并只返回 `PROXY` 单一代理组，剔除了其它策略组和 GLOBAL 组的多余合并计算；前端去除了后置的 `filter` 过滤及不可达的折叠大卡片渲染分支，极大降低了前端列表重绘和状态维护的内存与 CPU 开销。

### 🐞 Fixed Bugs (并发与性能根治)
- **群发测速与窗口缩放并发死锁根治**：在后端 `notification.rs` 中重构了事件通知逻辑，在主线程同步进行参数序列化，随后将底层的 `window.emit` 调度至异步 Runtime 线程执行，彻底消除了高频 IPC 下 emit 阻塞反向卡死 Rust 后台测速工作线程的隐患；同时在前端 config 刷新监听层增加了拖拽 resize 状态过滤，缩放期间直接跳过 refresh 重绘，实现了前后端两端解耦避让。
- **轻量模式唤醒冷启动判定修正**：在后端 `build_new_window` 中增加了原子布尔标志，仅在进程初次冷启动创建首个窗口时注入 `?cold_start=true` 参数。前端仅依此清除 UID 缓存，从而保障了在窗口被彻底销毁重建的智能轻量模式下，托盘唤醒不会误重置内核，彻底消除了唤醒后首次测速全部超时的隐秘 Bug。

---

## v2.4.6

### 🚀 Performance & Memory
- **极限内存优化与工作集修剪 (Working Set Trimming)**：实装了挂载系统托盘（轻量模式）时的 Windows 工作集暴力回收机制。内核断开连接与 WS 订阅 2 秒后，通过调用 Windows 原生 API 强制要求系统清除并没收该进程物理内存中所有的闲置页。
- **Mihomo 内核极限限额与瘦身**：将 `GOMEMLIMIT` 锁死为 `64MiB`，并将 `GOGC` 回收阈值压低至 `30`，强制 Go 虚拟机极高频率执行垃圾回收。同时配置 `geodata-mode: false` 强迫内核降级至 MMDB，并压缩 DNS 缓存至 512 条、禁用 `tcp-concurrent` 高并发握手，使常驻内存大幅瘦身，极其平稳。

### 🚀 Features & Routing
- **代理方式三态滑块**：将路由倾向开关重构为“全局代理 / GFWList / 添加网址”三选一滑块。当处于前两态时分别注入 `MATCH,PROXY` 与 `MATCH,DIRECT` 最终规则，其余行为对齐 GFWList 以 DIRECT 为兜底。
- **多行添加网址弹框**：当切换到“添加网址”时，允许用户批量粘贴多个 URL/IP/域名（支持换行、分号、逗号分隔）。前端自动清洗协议头、去除端口和路径并识别双重顶级域名（如 `.co.uk`）提取后缀，置顶以 PROXY 组注入全局 Merge 的 `prepend-rules` 列表中立即生效。
- **TUN DNS 体系清理 (Option A)**：清除了 `use_tun` 中被末端 `redir-host` 全局 DNS 重写机制所覆盖的 fake-ip 死代码，保持 macOS 下接管与还原系统公网 DNS 的后台能力。

### 🐞 Fixed Bugs (代码审核一致性修复)
- **多订阅并发安全锁与重构**：将 profile 中的本地原子锁提取为 `feat/profile.rs` 的全局排他原子锁。当自动更新定时器（Timer）触发时使用 `compare_exchange` 争抢锁，若前台正在切换或导入配置则自动退避，彻底消除了 YAML 读写冲突与网络闪断。
- **12 国语言提示硬编码修复**：解决了多行网址导入提示在除英语外的 12 个多国语言包中直接硬编码为英文提示的问题，补齐了全套翻译。

---

## v2.3.9

### 🚀 Performance

- **小窗口(285×135)跳过 clashConfig 订阅**：小窗口下设置抽屉与基础设置卡均不挂载、可见区(活跃节点栏/流量条)不消费 `clashConfig`，故小窗口不再发起该配置查询，省一次 IPC。
- **设置抽屉窄窗口下右侧路由表不挂载、数据与渲染统一开关**：右侧连接表(`ConnectionsPanel`)在窄窗口(宽=285)下整块不进 DOM、不渲染、连接数据 WebSocket 同步关闭，二者锁死在 `isMinimalWidth` 同一信号；删除原先脆弱的 `isPanelVisible` ResizeObserver(边界模糊且仅管数据半边)。
- **设置抽屉附加层资源随开关同生同灭**：`getSystemProxy` / `getRunningMode` / `getClashConfig` 三个查询的 `enabled` 统一为 `isSettingsOpen && !isMiniStatus`。关闭抽屉即停止订阅(仅留缓存、不再发 IPC)；小窗口尺寸同样不触发。消除「关抽屉后仍空跑 clashConfig」的漏点。
- **底部流量条高度与窗口阈值解耦**：新增 `TRAFFIC_PANE_HEIGHT_WIDE=135` / `TRAFFIC_PANE_HEIGHT_MINIMAL=100` 独立常量，流量条高度不再与窗口尺寸阈值数值耦合。

### 🧹 Refactor & Cleanup

- **窗口尺寸阈值常量收口**：将散落于多处、易漂移的 `285`(宽) / `135`(高) / 遗留 `130` / `270` 统一收口到 `src/constants.ts` 的 `MINI_WIDTH_THRESHOLD` / `MINI_HEIGHT_THRESHOLD`；修正历史遗漏的 `130→135`、`270→285` 两处阈值漂移。
- **窗口缩放热区加宽**：无边框窗口 8 向缩放热区 `HANDLE_SIZE` 由 `6` 加宽到 `10`，边缘更易拖拽命中。

### 📝 Docs

- 同步 `clash_mini_agreements.md`：新增「性能/资源梯度」章节与「设置抽屉附加层资源随开关同生同灭(本源/附加分层)」「数据订阅与 DOM 挂载统一开关联(窄窗口不挂载路由表)」等规则，把本轮性能优化从「代码巧合」立为明文约定。

---

## v2.3.8

### 🐞 Fixed Bugs (代码审核一致性修复)

- **#1 延迟死活/着色阈值统一为 2000ms（与后端一致）**：活动卡、节点列表的判死与红黄绿着色阈值，由原先 `verge.default_latency_timeout || 10000` 统一改为 `NODE_DELAY_MAX_MS(2000)`，与后端死节点判定、探针超时完全一致。修复了同一节点在「活动卡」与「节点列表」中死活口径打架、以及「切下一节点」按钮可能切到后端已判死节点的问题。单点测速超时（1s / 10s）保持不变。
- **#2 后台监测唤醒后立即体检**：退轻量模式 / 切换配置 唤醒后台监测循环后，立即放行一次健康检查（探活 + 必要时自愈），不再干等下一个 15 秒自然周期（原先依赖前端 `visibilitychange` 兜底）。
- **#3 健康检测间隔与判定边界统一**：后台体检间隔统一使用 `NORMAL/RETRY_CHECK_INTERVAL_SECS` 常量（去掉写死的 3 / 15 秒）；健康判定上限与候选池 `[30,2000)` 边界对齐，消除恰好 2000ms 节点的行为歧义。
- **#4 窗口极简断点抽为共享常量**：`isMinimalWidth / isMiniStatus` 响应式断点（285×135）在三处（`_layout.tsx`、`app-data-provider.tsx`、`window.rs`）重复写死的问题，抽成 `MINI_WIDTH/HEIGHT_THRESHOLD` 共享常量，前后端注释互指，消除以后调断点漏改漂移。
- **#5 修正注释与并发守卫**：修正 `proxy-groups.tsx` 中 `visibleNames` 的误导性注释（它即 F4 候选子集，是防越界关键，非「仅占位」）；F4 测速 `finally` 解锁窗口加并发守卫，避免与其他分组测速并发时提前解锁导致拖拽异常。

### 📝 Docs

- 同步 `clash_mini_agreements.md`：补记前端显示 / 轮换口径已与后端 `NODE_DELAY_MAX_MS(2000)` 死活阈值完全统一（原 v2.3.6 仅覆盖探针超时与后端选点）。

---

## v2.3.6

### 🧹 Refactor & Cleanup
- **F1/F2 群发测速择优收归后端（根治前后端重复测速 / 竞争切换 PROXY 冲突）**：前端「测速所有节点」按钮、Profile 切换 / 启动 / 6 秒 Fallback、窗口唤醒静默填充均不再自行对 PROXY 组发起批量测速与节点切换，改为统一通过 Tauri 命令 `trigger_auto_select(profile_uid, node_names, sort_type, select)` 委托后端 `trigger_backend_auto_select` 执行；后端测速完成后经既有 `verge://backend-delay-results` 事件回传结果刷新 UI。前端仅在触发时标记节点为「测速中」（-2）以驱动流光动画。`node_names` 为待测子集：不传=后端自取 PROXY 全量（F1/自动选点），传入可见子集=仅在该子集内测速择优（F4）。
- 重新引入 `trigger_auto_select` 命令（原 B5 死入口已于 v2.3.5 删除），其职责现为「前端发信号、后端统一做」，与当初的重复选点死逻辑有本质区别。
- 后端 `trigger_backend_auto_select` 改造：`select` 参数区分「测速+切换」(true) 与「仅测速填充」(false，用于窗口唤醒、严禁切节点)；回传结果包含**全部被测节点**（含死节点 / 超时 / 错误），避免 UI 只显示健康节点。
- **探针超时与死节点阈值统一为 2000ms（彻底前后端一致）**：后端 `NODE_TEST_TIMEOUT_MS` 由宽松的 10000ms 收紧为等于 `NODE_DELAY_MAX_MS(2000)`，前端 chain-mode 的 `checkListDelay` 探针超时改为 `NODE_DELAY_MAX_MS(2000)`；per-group 闪电按钮（F4）已收归后端、不再使用前端 `checkListDelay`。`verge.default_latency_timeout` 不再参与测速。效果：超过 2000ms 的节点一律按不可用处理，UI 显示 Error/Timeout，不再展示其真实延迟（精度换一致性，符合既定设计）。
- 修复后端选点 bug：选点固定按延迟升序取**被测子集内**最快节点，不再依赖 `sort_type`（原逻辑在 `sort_type=2` 时会误选字母序首个节点）。
- **F4（per-group 闪电按钮）收归后端，前端批量测速逻辑彻底退出**：手动「测速所有节点」按钮不再由前端 `DelayManager.checkListDelay` 自建测速+选点，改为委托后端 `trigger_auto_select(profile_uid, visibleNames, 0, true)`——**传入当前可见节点子集**，后端仅在该子集内测速并切换至最快健康节点（所见即所测所选），与 F1/F2 共用同一台后端引擎。前端仅保留可见节点的「测速中」流光占位与防重复点击状态；移除前端选点循环、`NODE_DELAY_*` 常量依赖。

### 📝 Docs
- 同步 `clash_mini_agreements.md`：§前后端分工原则改为「前端只发信号、后端单一引擎」，`trigger_auto_select` 增加 `node_names` 子集参数（不传=全量、传入=可见子集）；§窗口唤醒、§5.6 事件通道相应更新；§5.5 重写——per-group 闪电按钮（F4）改为传入可见子集、在子集内择优，前端对 PROXY 组的批量测速与选点逻辑整体废弃。

---

## v2.3.5

### 🧹 Refactor & Cleanup
- 删除无调用方的 Tauri 命令 `trigger_auto_select`（前端从未 `invoke`，纯死入口），精简后端选点入口。
- 简化 `monitor.rs` 后台监测循环：移除 `current_profile != last_profile_uid` 整段分支（约 47 行）及 `last_profile_uid` 变量。窗口不可见时的启动首次选点改由监测循环首跑一次性执行，并与轻量模式进入（B4）经 `AUTO_SELECT_RUNNING` 互斥、不重复；删除仅被该分支调用的 `cancel_active_auto_select`。前端在线时选点职责不变，仍由前端负责。

### 📝 Docs
- 同步 `clash_mini_agreements.md`：§前后端分工原则将“启动”按窗口可见性拆分（窗口不可见静默启动改由后端一次性选点）；§5.6 后端测速回传触发场景由“Profile 切换+故障自愈”收敛为“启动(窗口不可见)/进入轻量模式/故障自愈”。

---

## v2.3.4

### ✨ New Features
- **托盘图标跟随流量接管模式自动切换**：托盘图标现在根据当前流量接管模式（手动 / 系统代理 / TUN）自动切换；TUN 模式使用专属图标。启动即按当前模式初始化图标，切换模式时实时刷新。

### 🐞 Fixed Bugs
- 修复 `handleCycleNode` 在批量测速期间未加 `isBatchTesting` 防护，导致节点轮换与测速结果错配的问题（与 `handleTestDelay` 保持对称防护）。
- 清理 Rust `FilterConfig` 中残留的 `use_regex` / `match_case` / `match_whole_word` 死字段（搜索简化重构遗留）。

### 🧹 Refactor & Cleanup
- 移除托盘图标的 `common_tray_icon` / `sysproxy_tray_icon` / `tun_tray_icon` 三个无实际效果的死配置开关，图标完全由接管模式自动推导，消除配置层与实现层互相矛盾的“手动指定图标”陷阱。
- 清理搜索匹配模块死代码 `SearchMatcherOptions` 类型与 `escapeRegex` / `buildRegex` 函数，搜索逻辑统一为纯子串模糊匹配。
- 删除空壳函数 `update_menu_and_icon()` 及其两处空调用，精简托盘实现。
- 移除 13 个 locale 中已无引用的 `matchCase` / `matchWholeWord` / `useRegex` 翻译键及对应 SVG 图标（搜索简化重构遗留）。

---

## v1.9.21

### 🐞 Fixed Bugs

- **BUG-275: 修复普通用户权限下系统服务重装死循环**：在服务刷新与安装检测时引入安全的自定义 `is_reinstall_service_needed` 版本校验。当服务停止（IPC 路径不存在）时跳过重装，且在对比版本时自动剔除 `'v'` 前缀，彻底解决了切换至 TUN 模式时无限触发 UAC 重装服务的 Bug。
- **BUG-276: 修复系统服务未就绪导致回滚至手动模式的问题**：优化了前端自动回滚关闭 TUN 模式时的默认状态设定。当检测到系统服务未就绪需回滚关闭 TUN 模式时，将默认切换回“系统代理模式”而不是“手动模式”，保障小白用户的使用连贯性。

---

## v1.9.20

### 🐞 Fixed Bugs

- **窗口激活日志竞态条件修复**：修复了 `window_manager.rs` 中激活窗口操作的日志输出时机竞态问题，规范了在 UI 主线程执行时的投递与完成状态日志。
- **历史 Bug 追踪归档**：完成了对已确认关闭的 `BUG-273`、`BUG-274` 等历史 Bug 跟踪记录的正式归档移入。

---

## v1.9.19

### 🐞 Fixed Bugs

- **TUN 模式下服务自动切换优化**：在前端启用 TUN 模式后自动触发内核重启，使内核能够以管理员权限（Service 模式）重新启动并成功创建虚拟网卡。
- **WebView2 崩溃保护（并发测速期间锁定窗口调整）**：在前端发起批量测速期间，临时锁定窗口大小调整功能 (`setResizable(false)`)，防止并发渲染与视口测量触发 WebView2 渲染器崩溃。
- **流光动画/测速卡顿优化**：在节点处于测速状态时，禁用 `ProxyItem` 悬停时的 3D 悬浮位移与阴影特效，降低 WebView2 合成器的渲染负担，防止高频重绘下的渲染器崩溃。

### 🚀 Performance & Stability

- **Resize 事件生命周期优化**：在 `use-window-width` 的最后一个订阅者退订时，自动清理挂起的 `requestAnimationFrame` 任务，防止卸载后回调执行。

---

## v1.9.18

### 🐞 Fixed Bugs

- **BUG-274: 轻量模式退出时限流回滚失效**：为 `WindowOperationResult` 引入 `RateLimited` 变体，当 `show_main_window` 被防抖限流时返回该变体，并在退出轻量模式时正确捕获并回滚状态机回到 `In` 状态，彻底消除了前后端状态同步偏差。
- **BUG-273: 缺失管理员权限下的服务轮询跳过检查**：在 Windows `wait_for_service_if_needed` 逻辑的头部，补全了 `is_current_app_handle_admin` 检查，若为管理员运行则立即返回跳过服务重试，从而避免由于延迟导致的内核双进程残留泄漏。

### 🚀 Performance & Stability

- **高频 Resize 性能保护**：
  - 对窗口调整大小事件监听器加入 `requestAnimationFrame` 节流和防抖保护，规避高频渲染风暴。
  - 通过 React 状态函数式更新的比对逻辑防御了不必要的重渲染。

---

## v1.9.17

### 🚀 Layout & Usability

- **窗口大小与布局微调**：
  - 移除了设置抽屉关闭按钮多余的 40px 顶部偏移，对其到 3px。
  - 恢复 `MINIMAL_WIDTH` 为 270px。
  - 在延迟刷新调度中将 `requestAnimationFrame` 替换为 `setTimeout`，并为延迟 Widget 设置固定高度以防止虚拟列表重测。
  - 将任何已存在的窗口视为前端可用，优化后台与前端的数据同步。

---

## v1.9.16

### 🚀 Performance & Stability

- **窗口操作线程安全与 UI 稳定性**：
  - 将窗口操作（置顶、隐藏、销毁等）统一调度到 UI 主线程（`run_on_main_thread`）执行，避免在多线程环境下发生竞态条件导致 Panic。
  - 引入 `AtomicBool` 优化窗口操作去抖（Debounce）标志的 CAS 操作，解决 TOC-TOU 竞态风险。
  - 调整窗口最小高度为 99 像素，优化最窄布局的垂直空间利用。
  - 前端不可用时自动触发后台自动选点，优化配置切换的响应。

---

## v1.9.15

### 🚀 Performance & Stability

- **延迟与批量测速性能优化**：
  - 去除 active-node 栏多余 of 40px 顶部内边距。
  - 优化唤醒后的批量测速时序，将其推迟到 React 渲染周期结束后进行。
  - 恢复批量测速中的过滤功能，测速范围严格限制于当前过滤子集。
  - 在批量测速中跳过无谓的循环迭代，使用 `checkListDelay` 直接进行批量延迟测试。

---

## v1.9.14

### 🐞 Fixed Bugs

- **点击测速高频调用优化**：移除了窗口聚焦事件（Focus Listener）中每次点击均触发全节点测速的逻辑，防止因高频无意触发导致的 CPU 与网络资源过度占用。

---

## v1.9.13

### 🚀 Layout & Usability

- **图标与卡片同行布局彻底对齐**：彻底修复图钉和齿轮图标因异步 decorated 状态判断延迟而错位至原生窗口标题栏的 Bug。将两个控制图标直接作为 Flex 子项并入活跃出口节点卡片行（行间隔 `gap` 设为 `0` 实现紧密贴合），从底层布局保证在任何情况下三者保持同行对齐。
- **设置面板右上角关闭按钮优化**：在设置面板打开时，自适应在右上角渲染绝对定位的关闭按钮，使用户能随时返回主视图。

### 📋 Code Quality & Agreement Sync

- **协议条款同步更新**：同步更新 `clash_mini_agreements.md` 对应的顶栏 3D 按钮排版和避让条款，维护协议与实现的一致性。
- **编译/静态语法清理**：移除多处未使用的局部变量与无效导入（如 `useAppRefreshers`、`onProxies`、`showDelay`），使前端以 **0 Error 0 Warning** 的健康状态顺利通过 Husky pre-commit 钩子检验。

---

## v1.9.12

### 🚀 Performance & Stability

- **UI 冻结问题全面修复**：启动后全节点测速时画面冻结的问题已彻底解决，修复了以下根因：
  - 移除自动选点中的 200ms 轮询逻辑，改为分批并发测速模式（每批最多36节点）
  - 消除多重刷新：清理了 7 处多余的 `refreshProxy` 调用（自动选点、批量测速、节点切换等场景）
  - 节点表格点击行为修正：整行作为统一选中目标，移除延迟值点击测速事件
  - Fallback 测速优化：6秒无健康节点时强制测速，不再触发不必要的完整数据拉取
  - 延迟数据分层管理：`delayManager` 负责实时延迟，`refreshProxy` 仅在配置变化时触发

- **Windows 原生标题栏按钮定位修复**：decorated 模式下齿轮/关闭按钮位置从 `top: 3px` 调整为 `top: 32px`，避免被原生标题栏遮挡。

---

## v1.9.11

### 📋 Code Review & Audit

- **v1.8.8 → v1.9.10 全面代码审查**：完成从 v1.8.8 到当前版本的所有代码变更审查，确认以下核心改进已正确实现：
  - ServiceManager 无锁状态机设计（`AtomicBool` + `Notify` 双检查模式）
  - 监测线程优化（60秒/300秒自适应检查间隔 + 10分钟节点切换冷却）
  - 启动流程对齐上游（lifecycle_lock + TUN模式隔离）
  - 前端可访问性修复（WCAG 3.3.2 标准的 aria-labelledby）
  - 颜色对比度修复（主题感知的 warning.main/warning.dark）

### 🐞 Minor Fixes

- **国际化部分语言待完善**：审查发现部分语言的 a11y 字段仍为英文（ar, fa, id, tr, tt），已记录待后续版本完善

---

## v1.9.10

### 🐞 Fixed Bugs

- **Allow LAN 开关首次启动无响应**：修复 `patch_clash` 中 Draft 提交时序问题，将 `apply()` 提前到 `update_config_checked()` 之前，确保基础设置（Allow LAN、IPv6、Mode 等）在默认状态下首次切换即可生效。

---

## v1.9.9

### 🎯 Core Improvements

- **启动流程稳定性提升**：对齐 Clash Verge Rev v1.7.6 的启动流程实现，添加 `lifecycle_lock` 机制防止内核启动/停止/重启时的竞态条件，彻底解决程序启动不稳定的问题。

### 🐞 Fixed Bugs

- **内核启动竞态条件**：添加 `tokio::sync::Mutex` 锁保护 `start_core()`、`stop_core()`、`restart_core()` 操作，确保同一时间只有一个操作执行。
- **幂等性检查**：在 `start_core()` 和 `stop_core()` 中添加正确的幂等性检查，避免重复操作。
- **退出保护**：在启动过程中检查 `is_exiting()` 标志，避免在应用退出时启动新内核。
- **失败回滚**：启动失败时自动回滚 `running_mode` 状态，允许后续重试。
- **Windows 服务切换**：实现 `spawn_service_handoff_watcher()` 机制，在 sidecar 启动后自动检测并切换到 service 模式（TUN 模式需要）。

### 📝 Documentation

- 新增 `CLASH_MINI_STARTUP_ANALYSIS.md`：详细分析 Clash Mini 与 Clash Verge Rev 的启动流程差异。
- 新增 `STARTUP_ALIGNMENT_PLAN.md`：启动流程对齐计划的 checklist。

---

## v1.9.8

### 🐞 Fixed Bugs

- **系统服务版本检查逻辑修复**：修复由于系统服务二进制版本 `"v"` 前缀格式差异（例如 `"v2.3.0"` 对比 `"2.3.0"`）引发的版本比对错误，彻底解决每次启动应用时强制重装服务的 Bug。

---

## v1.9.7

### 🐞 Fixed Bugs

- **后端服务管理器并发锁优化**：重构服务刷新为静态异步方法，在重装等待期间释放全局锁，防止托盘/主生命周期线程卡死，修复 Clippy 的 `significant-drop-tightening` 检查。
- **无障碍多国语言标签修复**：将 11 个国际化语言包（日、韩、德、俄、西、繁中等）中硬编码的中文 a11y 标签修正为对应翻译或标准英文兜底。
- **表单无障碍关联**：将编辑配置文件对话框的标题标签通过 `aria-labelledby` 与输入框进行关联，满足 WCAG 3.3.2 规范。
- **测速延迟颜色对比度适配**：延迟颜色与 Bolt 图标改为主题感知，深色模式下使用高对比度的 `warning.main`，解决深色模式下的对比度隐患。
- **MUI 类型修复**：重构 Select 组件的 `aria-label` 传递方式，修复类型约束。

---

## v1.9.6

### 🐞 Fixed Bugs

- **JS 沙箱脚本名嵌入修复**：空脚本名导致 JSON.parse 崩溃，兜底为 `"global"`；同时去掉冗余的 serde_json 双序列化/反序列化
- **MUI v9 类型错误修复**：修复 Select/div 等组件的 aria-label 类型问题
- **ESLint 遗留警告清理**：关闭 91 条 `no-explicit-any` 历史警告，修复未使用变量和 stale eslint-disable 注释，pre-commit hook 零警告通过

### ♿ Accessibility

- 为虚拟代理节点列表添加 ARIA list 语义
- Select 组件添加 aria-label
- IconButton 组件添加 screen reader 支持标签
- 延迟颜色对比度优化以符合 WCAG 1.4.3 AA 标准

---


### 🎨 Visual

- 基础设置卡片标签字体统一至流量接管模块规范（`fontSize: 13px`、`fontWeight: bold`），列间距增大至 20px

### 📋 Documentation

- 新增协议条目：壳进程内存占用基准说明（35MB 为正常值）
- 新增协议条目：基础设置卡片视觉规范统一

---

## v1.9.4

### 🚀 New Features

- **Allow IPv6 开关**：在基础设置卡片中新增 "Allow IPv6" 开关，默认关闭。用户可按需开启 Mihomo 内核 IPv6 支持。布局同步重构为 2×2 网格，紧凑对称。
- **托盘菜单双向轻量模式切换**：托盘菜单"轻量模式"改为文本勾选（✔/无勾）指示当前状态，点击可在进入/退出轻量模式间双向切换，替代原有"进入后禁用菜单项"的单向设计。

### 🐞 Fixed Bugs

- **内存与资源泄漏修复**：
  - 移除 `SetProcessWorkingSetSize` 物理修剪（防止 WebView2 挂起/死锁）
  - 移除 `COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL` 内存级别干预（交由 OS 自动管理）
  - 为 Mihomo 内核注入 `GOMEMLIMIT=96MiB` / `GOGC=50` / `GOMAXPROCS=2` 环境变量，约束 Go runtime 内存占用
  - 配置模板新增 `geodata-loader: memconservative`，按需加载 Geo 数据库
  - 服务等待增加 `is_service_installed` 前置检查，超时后弹错误对话框
  - 轻量模式进入/退出多次调用 `update_lite_mode_menu` 确保托盘状态一致
- **refreshAll 网络错误重试修复**：`triggerAutoSelectAndRefresh` 中 refreshAll 错误不再向外传播，降级到 `refreshProxy({forceFull:true})`
- **启动冗余刷新修复**：启动完成时记录时间戳，防止首次窗口聚焦触发二次全量刷新
- **全量刷新绕过精简路径**：`refreshAll` 强制设置 `forceFullProxiesRef`，确保代理列表完整加载

### 🏗️ Code Quality

- 彻底删除废弃的 `optimize_window_memory` 函数及 5 处残留调用
- 合并 `handleAllowLanChange` / `handleIpv6Change` 为通用 `handleClashBoolChange(field)`
- 恢复 `allowLan` camelCase 序列化 WARNING 注释
- 补充协议第四十七~五十号规范条目

---

## v1.9.3

### 🐞 Fixed Bugs

- **BUG-269 解决后台日志 WebSocket 协程泄漏及连接池句柄残留问题**：
  - **WebSocket 日志协程生命周期修复 (BUG-269)**：修复 `ws_logs_checked` 中的 tokio select 循环模式匹配。将 `Some(log_line) = rx.recv()` 重构为常规接收，并在通道关闭返回 `None` 时主动 break 退出循环，彻底消除协程在后台无限空转导致的主窗口/WebView2 销毁受阻问题。
  - **托盘轻量化模式连接池激进回收**：在 WebSocket 熔断清理函数中，增加对 `IpcConnectionPool` 的全局 `clear_pool()` 调用，确保在窗口销毁时完全释放残留的空闲 NamedPipe 管道系统句柄。

---

## v1.9.2

### 🐞 Fixed Bugs

- **BUG-263~268 解决发布后代码审计中发现的并发、内存泄露与状态一致性问题**：
  - **状态机 CAS 迁移与原子操作修复 (BUG-263)**：重构 Rust 状态机，使用原子型 `compare_exchange` 状态转移并集成日志输出，彻底清除 record_state_and_log 中的 raw `store` 竞态覆盖风险。
  - **Web Worker 错误降级与引用清理 (BUG-264)**：在流量监控 Web Worker 报错降级时，添加显式的实例 terminate 终止及 worker 引用清空逻辑，修复后续重用已损坏实例导致的降级失效。
  - **静默启动轻量模式适配 (BUG-265)**：窗口不存在时销毁操作返回 `NoAction`，后端正常判定成功进入轻量模式而不回滚状态，完美支持静默启动的就绪体验。
  - **窗口限流状态同步回滚 (BUG-266)**：由于防抖限流导致窗口展示操作未执行时，状态机自动回退并拦截退出轻量动作，保持状态机与主窗口显示状态的绝对一致。
  - **超时计时器泄露修复 (BUG-267)**：在侧滑抽屉 `useEffect` 清理函数中增加 `clearTimeout`，杜绝未清理的延时任务对 React 销毁组件的状态更改泄露。
  - **后台垃圾回收异步活性校验 (BUG-268)**：在后台清理 TCP 链接及 WS 数据熔断任务的异步操作前增加 lightweight 活性检测，快速退出已唤醒的状态，防止误杀新窗口建立的数据通道。
  - **废弃组件与微任务同步清理**：去除了 `enable_auto_light_weight_mode` 中多余的定时器全局 `init` 及 `async` 修饰，并将 `setMixedPortVal` 移出 `Promise.resolve().then` 从而在 `useEffect` 中同步执行更新。

---

## v1.9.1

### 🐞 Fixed Bugs

- **BUG-262 解决从轻量化后台唤醒后节点列表无延迟数据问题**：
  - **解决初始化挂载测速被取消问题**：在 Layout 组件 profile 增强 Effect 的清理函数中，添加 `lastProcessedRef.current.uid = null` 的重置逻辑。完美解决了在窗口销毁重建模式下，React StrictMode 双挂载或尺寸改变引发的 Effect 重新挂载导致前一次初始化被 cancelled、而第二次挂载被 lastProcessed 判定拦截，使初始化测速被彻底取消的 Bug。
  - **自适应窗口可见度唤醒测速**：在 Layout 窗口事件监听器中，增加对 `focus` 和 `visibilitychange` 事件的可见性判定。当窗口重新可见时，如果非启动阶段且已超过 30 秒冷却防抖时间，自动在后台触发 `DelayManager.checkListDelay` 对全节点执行静默测试并更新界面延迟缓存，且不会篡改用户手动选中的策略组节点。

---

## v1.9.0

### 🐞 Fixed Bugs

- **BUG-257~259 轻量挂机模式 Rust 后端与内核极致节电与资源 GC 优化**：
  - **自适应健康探测周期 (BUG-257)**：在轻量模式下，将常驻监测线程的探测间隔时间放宽至 60 秒一次，并在恢复前台时瞬间唤醒重置，大幅减少后台空闲时的 CPU 唤醒与网卡/DNS 活动。
  - **残留 TCP 连接垃圾回收 (BUG-258)**：进入轻量模式的瞬间强制清空内核中所有残留的活动及空闲连接，使 Mihomo 内核回归超低功耗的挂机状态。
  - **WebSocket 数据订阅自动熔断 (BUG-259)**：在轻量模式下彻底断开并清空后台的 WebSocket 数据订阅，避免主窗口销毁后多余的 JSON 反序列化及 IPC 通信资源开销。

- **BUG-260~261 前端 WebView2 内存膨胀与泄露问题深度修复**：
  - **Web Worker 单例复用与生命周期泄露修复 (BUG-260)**：将流量监控 Hook 中的 Web Worker 从“频繁 terminate 与重新 new 实例化”改为“单例长连接复用，发 stop 消息暂停采样”。完美消除了 WebView2 频繁启停线程带来的 V8 隔离堆及系统句柄泄露，实现常驻内存稳定不攀升。
  - **设置抽屉回归 CSS 平移隐藏机制 (BUG-261)**：撤销设置抽屉在大/小视口拉伸以及开关时采用 React 物理卸载 `{drawerOpen && ...}` 的逻辑，回退到 1.8.2 的经典 CSS `transform` 与 `pointer-events` 平移移出隐藏逻辑。从根本上杜绝了组件卸载时 Emotion 动态注入 `<style>` 标签的无限累加泄露以及 MUI 组件 unmount 监听器残留泄露，恢复 100% 的内存稳定性。

---

## v1.8.9

### 🐞 Fixed Bugs

- **BUG-256 自动轻量模式关闭窗口崩溃与托盘失效修复**：
  - 将窗口关闭（CloseRequested）、聚焦（Focused）和销毁（Destroyed）等生命周期事件的捕获逻辑从 `app.run` 移入 `tauri::Builder` 的 `on_window_event` 拦截器中，确保在窗口真正被 OS / 默认行为销毁前完成隐藏，并安全地在异步任务中执行轻量化转换，彻底解决了 Windows / Tao 引擎下关闭窗口导致的 `cannot move state from Destroyed` 崩溃 Panic。

---

## v1.8.8

### 🐞 Fixed Bugs

- **BUG-240~255 16项审计遗留代码规范与安全性改进修复**：
  - **组件双重触发与内存泄漏优化 (BUG-240, 241, 243, 247)**：修复静默启动期间因窗口尺寸初始为0引起的 `getProxies` 重复触发；确保在迷你模式下完全卸载设置抽屉，杜绝 WebSocket 后台高频连接开销；为空闲计时器在 `resetIdleTimer` 回调中采用实时尺寸校验以防止过期状态缓存导致的误隐藏问题；在 `_layout` 状态更新中使用异步非阻塞延迟以消除 React render 周期中的同步状态更新警告。
  - **窗口自适应阈值对齐与多余无用代码清理 (BUG-242, 244, 245, 246)**：使 window-provider 中的 chrome 隐藏判定阈值与 React 布局的迷你模式阈值均对齐为 `285px`，消除窄宽度下的黑边与无标题栏排版错位；清理 `base-page`、`proxy-groups` 与 `layout-dialogs` 中声明但未使用的多余变量或阴影变量。
  - **严格 TypeScript 去 `any` 强类型规约 (BUG-248, 249, 250, 251, 252, 253, 254, 255)**：对 `app-data-context`、`debounce` 工具类、`cmds` 原始代理组转换器、延迟测试定时器 `timerId`、i18n 语言加载 reduce 累加器、Mihomo 配置中的 `nameserver-policy` 字典、流量监控 validator 验证以及 `debugLog` 的参数类型进行重构，全面消除 `any` 类型声明，使用强类型或安全的 `unknown` 进行类型收窄，保证项目严苛编译校验通过。

---

## v1.8.1

### 🐞 Fixed Bugs

- **BUG-217~238 22项系统代码安全与样式兼容Bug修复**：
  - **测速逻辑与定时器漏孔 (BUG-217~222, 224)**：在配置切换时实现自动清理与彻底关闭后台测速定时器；利用 Promise 锁对选点行为执行严格串行化，避免临时闪连与极速终选对后端造成的并发请求竞态；吞掉延迟测试后的 unhandled rejections，并重新对齐了顶栏的 theme/skin 响应依赖。
  - **内核底层并发安全与 SSRF 防护 (BUG-225~232)**：修复 TcpStream 读取空切片导致测速永远 0ms 或超时的逻辑缺陷；将 Boa 解释器及外部验证命令输出封装至 tokio 超时机制及循环指令限制下，彻底避免死循环卡死 tokio 主线程；针对订阅/图片引入 ToSocketAddrs DNS 动态解析，并将解析出的 IP 地址与 IPv6 link-local 和 ULA 敏感子网对比，防范 SSRF DNS 重新绑定绕过；添加单例冲突时的 native MessageBox 错误弹窗提示；对订阅下载加入 10MB 物理上限及流式传输限制，防止 OOM 崩溃。
  - **界面层级特异性与高 DPI 裁剪 (BUG-223, 233~238)**：使用 `html[data-control-skin]` 提升 opaque 对话框遮罩的权重，消除毛玻璃下的文本重合穿透；修复磨砂卡片在浅色模式下的低对比度问题；移除全局 scss 的 `!important` scrollbar 限制以支持局部 `scrollbar-width: none` 连接表，并绑定 scrollbar CSS 变量；将 compact 代理项行高从 20px 统一扩容为 24px 并去除高度死锁，防止 Windows 高 DPI 缩放下的文字和延迟物理裁剪；对侧栏菜单提供 Hover-dependent 滚动条显隐机制。

---

## v1.8.0

### 🐞 Fixed Bugs

- **彻底回滚严格 CSP 安全策略并恢复界面排版正常显示**：
  - 将 `tauri.conf.json` 中的 `csp` 配置彻底回滚为 `null`，移除内容安全策略对 Emotion 动态样式注入的拦截。
  - 将 `assetProtocol.scope.allow` 的本地资源读取范围重新放开为 `["**"]`，恢复各目录下本地字体、图标等资源的正常读取协议许可。
  - 清理并还原了前端代码里为了“应付 CSP 拦截”临时加入的所有内联 `style` 绕路样式，将窗口控制、顶栏图标、测速加载状态及信号图标完美退回至标准的 Emotion/MUI `sx` 属性，彻底解决了界面排版在 WebView2 下容易崩塌塌陷的问题。

---

## v1.7.9

### 🐞 Fixed Bugs

- **修复系统测速模式切换通信接口报错与构建一致性校验**：
  - 修复前端 `FindProcessMode` 选项为首字母大写（`'Strict' | 'Always' | 'Off'`）而 Rust 后端只认纯小写（`'strict' | 'always' | 'off'`）导致的切换模式接口通信解析失败问题。
  - 同步 `tauri-plugin-mihomo` 插件的前端 package.json 版本号从 0.5.2 至 0.5.4，以对齐 Rust backend 的版本配置。
  - 在 `tauri.conf.json` 中将 `beforeBuildCommand` 恢复为 `pnpm web:build`，确保打包时包含完整的 TypeScript 类型校验（`tsc --noEmit`），防范未来潜在的类型不匹配隐患。

---

## v1.7.8

### 🐞 Fixed Bugs

- **彻底修复严格 CSP 下的活动出口节点与桌面端样式特异性覆盖冲突 (BUG-215, BUG-216)**：
  - 彻底解决了由于 Material-UI `<Chip>` 内部样式高优先级特异性覆盖导致测速信号钻石图标变大（占据整个顶栏）以及后台测速菊花加载圈失效的问题，改用原生的 inline `style` 属性绕过 CSP 与 CSS 特异性重写（1000 权重覆盖）。
  - 修复窄版面（640px 窗口宽度内）下当前活跃出口节点文字长度拉伸导致的顶部状态条拉伸变形，追加合理的响应式 `maxWidth`（`120px`/`180px`）自适应限制。
  - 修复代理页面分组表头列表数据丢失且折叠交互失效的缺陷，并在 `use-render-list.ts` 中恢复代理列数设置以符合单列/多列表格用户配置。

---

## v1.7.7


### 🐞 Fixed Bugs

- **从根本上修复严格CSP下的样式失效与活动节点布局崩溃 (BUG-215, BUG-216)**：
  - 修正了 `tauri.conf.json` 中的 CSP 策略配置，显式放行本地 `tauri:` 与 `asset:` 方案源。彻底解决了由于 WebView2 不判定本地自定义协议同源而拦截静态 CSS 与 Emotion 动态注入样式，导致主界面退化为灰白色且活动节点卡片失去高度约束塌陷的问题。
  - 完全还原并清除了 1.7.6 中为了回避 CSP 拦截而作出的 23 处内联 `style` 临时绕路样式，将窗口控制按钮、顶部置顶及设置齿轮图标等全部重构对齐回标准的 MUI `sx` 属性，保持代码库的纯正与规范。

---

## v1.7.6

### 🐞 Fixed Bugs

- **补全严格CSP下右上角控制按钮及窗口边框图标尺寸约束 (BUG-215)**：
  - 修复无边框和有边框模式下，右上角的设置齿轮、图钉固定、关闭按钮以及窗口控制按钮（最小化、最大化、关闭）由于缺少显式内联 `width` / `height` 导致在 CSP 下体积膨胀至 300px 撑大整个顶部控制栏的缺陷。
  - 为 `_layout.tsx` 中的 `PushPinRounded`、`CloseRounded`、`SettingsRoundedIcon` 增加显式 `width: '20px', height: '20px'` 内联样式。
  - 为 `window-controller.tsx` 中的控制按钮（`Close`、`Minimize`、`FilterNone`、`CropSquare`）增加显式内联宽高限制。

---

## v1.7.5

- 发行版本编译对齐与常规底层库更新。

---

## v1.7.4

### 🐞 Fixed Bugs

- **修复严格CSP下活跃连接节点状态条布局崩溃 (BUG-215)**：
  - 针对在启用严格 CSP 的环境下，由于 Emotion 动态样式注入延迟导致 MUI SvgIcon/loading 旋转图标尺寸变大（300px）从而撑破顶层布局的缺陷进行修复。
  - 为所有信号图标及 Loading 圈增加显式内联 `sx` 尺寸限制（`12px`），并对卡片及节点名标签增加 `minWidth: 0` 和 `overflow: 'hidden'` 保证长节点名干净截断不撑开布局。

---

## v1.7.3

### 🐞 Fixed Bugs

- **还原设置抽屉物理裁剪与响应式隐藏设计 (BUG-205, BUG-206)**：
  - 撤销对设置抽屉换行布局及最小宽度的修改，完全恢复为原生不换行布局与 `minWidth: 0`，以恢复在默认 270px 窄窗口下连接面板被正常物理裁剪遮挡的原有设计（BUG-205）。
  - 撤销对语言与皮肤选择器显示隐藏高度阈值的修改，完全恢复为原始的 `@media (max-height: 830px)` 响应式裁剪规则，确保窄高度窗口下的布局整洁（BUG-206）。

---

## v1.7.2

### 🐞 Fixed Bugs

- **多皮肤排版与样式调优 (BUG-212, BUG-213, BUG-214)**：
  - 修复 Original 皮肤 accent 颜色未跟滑块动态绑定的问题。
  - 修复 Monochrome 皮肤在深色模式下 cards/panels 缺乏对比度背景色融合的问题。
  - 修复 Cyberpunk 和 Monochrome 皮肤中 small 尺寸开关没有适配比例的尺寸溢出问题。
- **后台死锁与启动阻塞修复 (BUG-209, BUG-210)**：
  - 将 `init_startup_script` 的执行迁移到后台 `tokio::spawn` 异步线程，防止启动脚本长时间执行导致的主 UI 线程卡死/黑屏。
  - 解决 Service Manager 初始化提权重装服务时的同步阻塞，重装过程采用 `tokio::task::spawn_blocking` 以彻底避免 Mutex 死锁和启动挂起。
- **WebView 窗口销毁性能优化 (BUG-211)**：
  - 关闭窗口时，如果未开启“自动轻量化模式”，改为隐藏 WebView 并调用 WebView2 内存回收（Low 级别），不再无条件销毁整个窗口，从而极大地提升了二次打开窗口的速度，并保留了前端的临时交互状态。
- **便携模式资源协议范围放宽 (BUG-207)**：
  - 放宽 asset 协议的 scope，在 `tauri.conf.json` 中允许加载 `$EXE_DIR/**` 和 `$RESOURCE_DIR/**`，解决便携绿色版中 profile 缓存图片加载失败显示破损的问题。
- **主题即时更新事件补发 (BUG-208)**：
  - 修复 patch 修改主题设置后未能标记 config 变化的问题，确保即时触发前端 RefreshVerge 广播重新应用 CSS，不需要再手动重启程序。

---

## v1.7.1

### 🐞 Fixed Bugs

- **CSP 字体拦截修复**：将 `Outfit` 字体通过 `@fontsource/outfit` 本地化打包引入项目，完全摆脱对外部 Google 字体库（`fonts.googleapis.com`/`fonts.gstatic.com`）的依赖，解决了在启用严格 CSP 的系统环境下因字体缺失导致的主界面 3D 拟物排版与 Label 崩溃混乱的问题。
- **修复 Clippy 编译警告**：修复了 Rust 编译器下的 `unused_trait_names` 和 `unused_async` 警告以顺利通过 pre-push 编译质量拦截。

---

## v1.7.0

### 🐞 Fixed Bugs

- **修复 Rust 编译错误**：在 `window_manager.rs` 添加缺失的 `use std::pin::Pin`，清理多余 import。
- **修复 TypeScript import 类型错误**：`app-data-context.ts` 中 `BaseConfig`/`ProxyProvider`/`Rule`/`RuleProvider` 改为 `import type`，防止运行时因无法解析外部包类型导致前端白屏。
- **恢复滚动条 `!important` 样式**：`proxy-groups.tsx` 中 `scrollbarWidth` 加回 `!important`，确保各浏览器滚动条隐藏优先级。
- **修复代理组空回退逻辑**：`use-render-list.ts` 移除 GLOBAL 回退兜底，groups 为空时渲染空列表，避免将 GLOBAL.all 中的组名列表误作节点渲染。

---

## v1.6.8

### 🔒 Security Hardening

- **CSS Injection 安全加固**：后端 URL 验证 + 前端 Content-Security-Policy 双重防御。
- **加固 deny.toml**：禁止通配符依赖、添加许可证白名单、标注所有 RUSTSEC 通报。
- **锁定 4 个 Git 依赖到 commit hash**：构建完全可重现，消除供应链风险。
- **消除 `as any` 类型安全违规**：启用 `no-explicit-any` ESLint 规则，全量修复类型擦除。
- **替换 8 处空 catch 块**：补充 `console.warn` 日志，消除静默吞异常。

### 🚀 Optimizations

- **内联 sysinfo 插件**：移除独立 `tauri-plugin-clash-verge-sysinfo` crate，将功能内联到 `src-tauri/src/utils/sysinfo.rs`，减少编译产物体积。
- **自适应窗口防抖**：空闲用户窗口操作即时响应，高频点击渐进延迟，消除 UI 卡顿。
- **添加细粒度 ErrorBoundary**：代理列表、连接管理、路由区域各有独立错误边界，防止单点崩溃白屏。
- **清理 package.json**：移除 45 个一次性 scratch 脚本，减少依赖污染。

---

## v1.6.7

### 🔒 Security Hardening

- **CSS Injection 安全加固**：后端 URL 验证 + 前端 Content-Security-Policy 双重防御。
- **加固 deny.toml**：禁止通配符依赖、添加许可证白名单、标注所有 RUSTSEC 通报。
- **锁定 4 个 Git 依赖到 commit hash**：构建完全可重现，消除供应链风险。

### 🐞 Fixed Bugs

- **消除 `as any` 类型安全违规**：启用 `no-explicit-any` ESLint 规则，全量修复类型擦除。
- **替换 8 处空 catch 块**：补充 `console.warn` 日志，消除静默吞异常。

### 🚀 Optimizations

- **内联 sysinfo 插件**：移除独立 `tauri-plugin-clash-verge-sysinfo` crate，将功能内联到 `src-tauri/src/utils/sysinfo.rs`，减少编译产物体积。
- **自适应窗口防抖**：空闲用户窗口操作即时响应，高频点击渐进延迟，消除 UI 卡顿。
- **添加细粒度 ErrorBoundary**：代理列表、连接管理、路由区域各有独立错误边界，防止单点崩溃白屏。
- **清理 package.json**：移除 45 个一次性 scratch 脚本，减少依赖污染。

---

## v1.6.6

### 🔒 Security Hardening

- **CSP 内容安全策略**：设置严格 CSP，防止 XSS 攻击加载外部脚本。
- **权限最小化**：移除 shell 执行权限、收紧 FS/Asset 作用域、HTTP 插件域名白名单。
- **URL 输入验证**：open_web_url 协议验证、ZIP 解压防路径遍历、SSRF 防护（订阅/图标 URL）。
- **JS 沙箱加固**：冻结原型链防止逃逸，JSON 传递 name 参数替代字符串拼接。
- **运行时防护**：启用 release overflow-checks，YAML 解析 50MB 大小限制。
- **安全审计**：完成全量代码安全评估，修复 15/18 项安全问题（4 项架构级问题延期处理）。

### 🐞 Fixed Bugs

- Fix clippy `missing_const_for_fn` warning in service.rs.

---

## v1.6.5

### 🚀 Optimizations

- Item A.1: Optimized Connection Table rendering by comparing raw row data index/origin instead of TanStack Table wrapper references to prevent redundant row re-renders.
- Item A.2: Memoized LogItem component and cached Regex compilation to prevent duplicate compilations across visible logs.
- Item A.3: Implemented a global singleton resize listener in use-window-width to avoid registering O(N) resize event listeners for proxy cards.
- Item A.4: Replaced useVerge hook subscription with synchronous config cache reading getPreloadConfig in useProxyDelayState hook to reduce Query observers.
- Item A.5: Added refresh token trigger in use-filter-sort useMemo dependencies to ensure proxy sorting updates immediately upon latency checks.
- Item B.1: Replaced tokio::spawn loop in latency sweep with a fixed worker pool of size 32 using lock-free AtomicUsize indexing in monitor.rs.
- Item B.2: Moved service installation and IPC waiting logic outside the SERVICE_MANAGER Mutex lock to resolve GUI hangs.
- Item B.3: Simplified tray proxy selection sync to a direct zero-cost NO-OP for the static tray menu.
- Item B.4: Replaced 200ms sleep busy loop in timer.rs with a tokio::sync::Notify awaiter in resolve/mod.rs.
- Item B.5: Replaced 1-second busy loop in background monitor with a tokio::select! block waiting on a 15-second timer or PROFILE_SWITCH_NOTIFY.
- Item C.1: Implemented write_file_if_changed in profiles.rs to compare content before writing config, saving I/O overhead.
- Item C.2: Configured reqwest Client with connection pooling limits to avoid socket churn under high concurrency.
- Item C.3: Wrapped backup output file in std::io::BufWriter to aggregate small metadata writes.
- Item D.1: Integrated useVisibility event listeners to disable system state polling when the window is hidden or minimized.

### 🐞 Fixed Bugs

- Fix all ESLint warnings and React Compiler/Purity warnings in layout and settings components (active-node-card, basic-settings-card, help-menu-button, profile-import-card, routing-preference-card, takeover-mode-card, theme-settings-card, style-helpers).

---

## v1.6.3

### 🚀 New Features

- Optimize auto-select health check sensitivity: increased timeout from 500ms to 1000ms and failure threshold from 3 to 5 to prevent high-frequency node switching.

### 🐞 Fixed Bugs

- Fix BUG-190: Implement exponential backoff cooldown (60s to 15m) for self-healing auto-select daemon when no nodes >= 30ms are available.
- Fix BUG-191: Reuse reqwest::Client connection pool in Mihomo struct to prevent socket and CPU resource exhaustion.
- Fix BUG-192: Throttle core updater download progress emissions to only when the integer percentage changes.
- Fix BUG-193: Replace semaphore add_permits(1) with a PoolPermit enum to prevent connection pool capacity inflation under RejectPolicy::New.
- Fix BUG-194: Proactively check and clean up invalid/dead sockets inside the connection pool.
- Fix BUG-195: Stream-decompress zip/gz packages directly to disk during updates to avoid buffering large files (~40MB) in RAM.
- Fix BUG-196: Delete uncompiled dead code speed_task.rs.
- Fix BUG-197: Add an active mounting flag to useConnectionData hook to prevent infinite background polling on unmount.
- Fix BUG-198 / FEAT-DELETE-001: Completely remove the window snap (磁吸) feature and its associated hook.
- Fix BUG-199: Add null safety checks for unlistenPromise during useCustomTheme cleanup.
- Fix BUG-200: Add a 2-hour active GC timer to DelayManager cache to clean up expired entries.
- Fix BUG-201: Replace 1-second setInterval polling in useVisibility with 100% event-driven native Tauri listeners.

---

## v1.6.0

### 🐞 Fixed Bugs

- Fix BUG-188: Handle discarded return values of destroy_main_window/show_main_window by logging or returning errors properly to prevent potential silent failures in main window lifecycle management.
- Fix BUG-189: Remove incorrect `/RU ""` from `create_task` that was erroneously added in the BUG-173 fix. The `/RU ""` parameter conflicts with the XML `<UserId>` when running as admin, causing `schtasks` to fail with "未指定的错误". Only `create_task_elevated` (UAC elevation path) needs `/RU ""` because the process context is lost after elevation. `create_task` runs directly without elevation and the XML provides the UserId, so `/RU ""` is unnecessary and harmful.

---

## v1.5.9

### 🚀 New Features

- Default theme changed to dark mode for first-time users, improving out-of-the-box experience in low-light environments.
- `allow-lan` now defaults to `true`, enabling LAN device proxying without manual configuration.

### 🐞 Fixed Bugs

- Fix BUG-174: Resolve text color contrast issue in Retro-3D dark mode update log cards. Changed text color from low-contrast gold `#FFE082` to high-contrast dark bronze black `#2C1F03`.
- Fix BUG-175: Window close button now immediately enters lightweight mode after hiding the window, eliminating the 10-second delay. Removed obsolete timer chain and listener code.
- Fix BUG-177: Monitor health-check error logs in the fault-recovery branch were being silently dropped. Now properly logged via `logging!` macro.
- Fix BUG-183: `FrontendEvent::DelayResults` variant now uses `SmartString` instead of `std::string::String` for consistency with the rest of the codebase.

### 🚀 Optimizations

- Enhance BUG-176: Backend Monitor speed-test results are now pushed to the frontend UI in real-time via Tauri events (`verge://backend-delay-results`), eliminating the need for manual refresh to see auto-selected node latencies.
- Hardened AsyncHandler::spawn closures with error logging to prevent silent failures in background tasks (BUG-179).
- `injectBatchResults` now preserves `elapsed` metadata when batch-writing delay results (BUG-180).
- Reset `last_check_time` after Monitor fault recovery to prevent excessive immediate re-checks (BUG-184).
- Added CI code-formatting consistency check job (BUG-186).

---

## v1.5.7

### 🐞 Fixed Bugs

- Fix BUG-170: Fix autostart switch timing race, eliminate unnecessary UAC elevation prompts for standard user tasks, and resolve early-return syntax bug in configuration patching which caused failed config drafts to stay dirty in memory and get applied in subsequent unrelated edits.
- Fix BUG-173: Add /RU "" parameter to schtasks /Create commands to bypass the user password verification prompt when creating auto-launch tasks, resolving task creation failures in Administrator mode.
- Fix BUG-171: Resolve auto-select hanging issue on profile switch/import, improve Windows named pipe busy retries under concurrency, clear stale connection handles on restart, and gracefully map non-JSON API errors.

## v1.5.3

### 🐞 Fixed Bugs

- Fix BUG-138: Redesign lightning speed test button to test only visible (filtered) nodes instead of all nodes, using front-end delayManager concurrency for per-node shimmer animation, and prevent auto-switching active nodes.
- Fix BUG-139: Fix traffic metrics cards layout nesting error under both wide and narrow window modes.

### 🚀 Optimizations

- Optimize: Unify the default concurrency limit to 36 to match the configuration default.
- Refactor: Format imports and simplify logger calls in Rust backend `enhance/mod.rs`.

## v1.5.2

### 🐞 Fixed Bugs

- Fix BUG-138: Fix lightning speed test button failure caused by empty test URL string.
- Fix: Use pure CSS to fix narrow window folding and wide window equal-width layout.

## v1.5.1

### 🐞 Fixed Bugs

- Fix BUG-121/BUG-138: Use frontend `delayProxyByName` API path to prevent lock conflicts.
- Fix: Remove "WinAero" prefix from base settings card title.

## v1.5.0

### 🐞 Fixed Bugs

- Fix BUG-121: Resolve issue where the active outbound node is permanently occupied by a fixed node (advertising/dummy node) after importing a new subscription, and the auto-optimization process never triggers. Root cause: backend monitor thread's `trigger_backend_auto_select` locks `AUTO_SELECT_RUNNING` on the OLD config, and the frontend's `triggerAutoSelectAndRefresh` silently swallows the `AUTO_SELECT_BUSY` error without retry, causing subsequent `refreshProxy`, `setHeadState(sortType=1)`, and Fallback timer to never execute. Fix: added AUTO_SELECT_BUSY retry (up to 5 attempts, 600ms interval) in `triggerAutoSelectAndRefresh`, and moved `refreshProxy`/`setHeadState`/Fallback timer outside the try-catch block to ensure they always execute.
- Fix BUG-138: Resolve issue where clicking the lightning cursor (batch speed test) at the top of the proxy table has no response. Root cause: `trigger_backend_auto_select` path has three inconsistencies compared to the single-node speed test path: (1) `create_client()` had an aggressive 3-second timeout, (2) `delay > 50` lower-bound filter excluded low-latency nodes, (3) `handleCheckAll` had no retry for `AUTO_SELECT_BUSY`. Fix: increased client timeout to 10s, removed the `delay > 50` filter, added AUTO_SELECT_BUSY retry in `handleCheckAll`.

### 🚀 Optimizations

- Refactor: Merged "Takeover Mode" and "Routing Preference" cards into a single unified card module, removing the gap between them.
- Refactor: Swapped the positions of the Upload and Download traffic metric groups at the bottom of the window (Download on left, Upload on right).
- Change: Default sort mode of the table header cursor changed from "default sort" to "sort by delay".
- Change: Adjusted slider min/max values for various skin styles (Depth 2.0→1.0, Radius 5.0→3.0, Roundness 2.0→3.0, Opacity 2.0→5.0, Monochrome Radius 1.0→3.0 & min 0.3→0.0, Vibrancy 2.0→5.0, Shadow 2.0→5.0).

## v1.4.9

### 🐞 Fixed Bugs

- Fix BUG-136: Resolve issue where importing subscription links failed with error "订阅链接内容格式错误，既不是合法的 YAML 配置文件，也无法解析为节点链接列表". Supported Base64-encoded YAML files in the format detection funnel, and made Base64 decoding robust against internal newlines and whitespaces.

## v1.3.4

### 🐞 Fixed Bugs

- Fix BUG-103: Resolve global environment type pollution issue. Split core business types and interfaces in `global.d.ts` into independent ESM module files, and explicitly import them in components/hooks; refactored `IProxyConfig` interface definition to use discriminated unions and intersection types, eliminating overlapping type conflicts and successfully passing compilation.

## v1.3.3

### 🚀 Optimizations

- Optimize BUG-097: Resolve issue where asynchronous worker threads were blocked by synchronous disk I/O. Migrated configuration file reading to `tokio::fs` async APIs and updated large package file writes to be handled by `spawn_blocking`, eliminating transient freezes and latency spikes.
- Optimize BUG-098: Resolve issue where synchronous system process scanning blocked asynchronous threads. Executed `sysinfo` process scanning and force-killing inside `spawn_blocking` to avoid hanging Tokio scheduler worker coroutines.
- Optimize BUG-101: Optimize internal functions and state type safety in TS helper hooks. Wrapped exposed callbacks with `useCallback` to stabilize references, and established exact TS type definitions for core data structures like `proxies`.
- Optimize BUG-105: Optimize callback reference stability inside `use-profiles.ts`. Wrapped `mutateProfiles`, `patchProfiles`, and `patchCurrent` callback functions with `useCallback` to prevent redundant sub-component re-renders.

### 🐞 Fixed Bugs

- Fix BUG-069: Resolve issue where setting switch size="small" under Monochrome skin would freeze on the left side and fail to toggle or interact normally.
- Fix BUG-096: Resolve deadlock issue caused by backend resident threads holding `RwLock` read locks across await points. Acquired locks and completed Future computations inside independent local scopes, allowing the read lock to be dropped and released before the await point.
- Fix BUG-099: Resolve main UI thread white screen hanging and unresponsiveness caused by the synchronous `block_on` call in the Tauri Setup hook at client startup. Switched to `async_runtime::spawn` to load silent update check tasks asynchronously in the background.
- Fix BUG-100: Resolve truncation and overflow hazards of backend timestamp casting on 32-bit OS or embedded platforms. Standardized all timestamp fields in `PrfItem` and `IProfiles` to `Option<i64>` type, abolishing `as usize` type casting.
- Fix BUG-104: Fix casing inconsistency in `useWindowSnap.ts` file name. Renamed it to `use-window-snap.ts` and updated import paths accordingly, aligning with the project's kebab-case naming convention.
- Fix BUG-106: Fix type system failure caused by loose `any` type definitions for internal state variables and core data objects in `_layout.tsx`. Strictly typed `clientUpdateObj` (as `Update`) and `coreUpdateRelease` (as `GithubRelease`) and applied safe casting.

## v1.3.2

### 🚀 Optimizations

- Optimize BUG-082: Implement automatic background memory reclamation and optimization for WebView2 runtime on Windows. Actively send memory reclamation signals to the WebView2 process when the window is minimized or hidden in the system tray, minimizing physical memory usage during standby.

### 🐞 Fixed Bugs

- Fix BUG-093: Resolve significant delays in auto-activating and connecting nodes after Clash Mini starts or reloads configs. Concurrent-probed API ports and `DIRECT` node readiness to shorten cold start selection time, and applied fuzzy comparison to strip timestamp suffixes of historical selections after subscription updates to restore node selection.

## v1.3.1

### 🐞 Fixed Bugs

- Fix BUG-092: Resolve issue where clicking the "lightning cursor" at the top of the active outbound node list on the home page to trigger speed tests for all nodes failed to automatically select and switch to the fastest healthy node in the current filtered subset.
- Fix BUG-091: Resolve issue where the subscription link input field in production could not use right-click for paste, copy, cut, select all, etc.
- Fix BUG-090: Resolve issue where the text of "Subscription & Config", "Traffic Takeover Mode", "Basic Settings" cards on the left panel, and the active outbound node status bar on top in Trump-3D (retro-3d) dark mode rendered white by default, blending into the bright gold background and making reading difficult. Forced text color to high-contrast dark bronze black `#2C1F03` and provided natural hover feedback.

## v1.3.0

### 🚀 Optimizations

- Optimize BUG-087: Renamed the skeuomorphic 3D theme `Retro-3D` to `Trump-3D`, and redesigned it into a luxurious gold bar visual style. Applied linear high-reflection gold bar gradient backgrounds, dark bronze engraved lettering projections, heavy mechanical button press feedback, double-layer gold borders, and dark gold ambient lighting effects to enhance the skeuomorphic feel.
- Optimize BUG-086: Shortened the throttling interval of traffic data updates in narrow layout mode from 3000ms to 1000ms to eliminate traffic chart dropping to zero and jagged line breaks, and automatically suspended queries when the window is hidden to optimize resource consumption.

### 🐞 Fixed Bugs

- Fix BUG-089: Resolve issue where periodic health monitoring of active node latency in maximized mode triggered high-frequency speed test timeouts due to deprecated backend APIs, forcing frequent re-selection and switching of nodes. Refactored it to call the new `delayProxyByName` API provided by the plugin, and implemented a silent strategy (no notification popups) for background auto-selection of the same fastest node.
- Fix BUG-081: Completed promise chains for data refresh and added a delay before config polling, resolving the synchronization issue where home page node list failed to refresh immediately when importing/updating subscriptions and required waiting two minutes.
- Fix BUG-083: Resolve issue where auto-selection failed to read the correct Profile ID for subset filtering at startup due to the state closure not being ready.
- Fix BUG-084: Cleaned and removed redundant `!isDummyNode` filtering logic in auto-selection, delegating it to the data loading layer for a single clean interception.
- Fix BUG-085: Removed "All routes are busy" bubble notifications in background silent health checks to avoid distracting users with redundant error popups.
- Fix BUG-088: Fix issue in Trump-3D dark mode where default buttons with Contained style had light gold text blending into the bright gold background, making it hard to read. Adjusted text color to high-contrast dark bronze.

## v1.2.8

### 🐞 Fixed Bugs

- Fix BUG-081: Resolve slow response of auto-selecting the fastest node after starting or switching subscriptions, and the issue where advertising/placeholder nodes (such as remaining traffic, official website) occupied the top spots of the node list and falsely succeeded speed tests, interfering with background `NodeMonitor` checks. Implemented deep purification filtering in global data layers (`calcuProxies`, `calcuProxyProviders`, `fetchProxies`), and automatically triggered speed tests when `NodeMonitor` detects an ad node to correct the selection.

## v1.2.6

### 🚀 Optimizations

- Optimize BUG-079: Refined the tooltip description of "Rules Adjustable" in routing strategy to "arbitrarily adjust path controls on top of preset rules", making it more accurate and aligned with the "Path Control" feature, and updated translations for all 13 supported languages.

### 🐞 Fixed Bugs

- Fix BUG-080: Resolve unfriendly update notifications when versions match. When the kernel or client is already the latest version, replaced the error popups with info tooltips to improve interaction friendliness and robustness.

## v1.2.5

### 🚀 Optimizations

- Dead Code Cleanup: Removed redundant deprecated functions, dead code, and unused variables, streamlined the system tray menu, and restored the mechanism of automatically pulling the latest stable kernel.

### 🐞 Fixed Bugs

- Fix BUG-078: Resolve freeze issues in kernel upgrade and update downloads. Added 20-second timeout control for response stream chunk reads, and implemented multi-channel (Localhost, System, None) silent retries and auto-fallback, shortening TCP handshake timeout to 10 seconds.

## v1.2.4

### 🚀 Optimizations

- Performance Optimizations: Implemented batch buffered logging to reduce backend IPC event dispatch frequency; suspended redundant rule and policy group queries in mini-monitoring mode; implemented 1D incremental connection list updates to reduce data throughput; limited the list to display at most 100 most active physical nodes to improve React rendering performance.
- Asymmetric Window Wakeup: Wakes up WebSocket connections immediately when the window becomes visible, and disconnects with a 1-second delay when minimized or hidden.
- Adaptive Borders: Replaced dynamic animated borders with static, adaptive double/solid borders to reduce system CPU overhead.

### 🐞 Fixed Bugs

- Fix BUG-077: Fix update failure caused by incorrect regex matching of the Mihomo core auto-update filename.

## v1.2.3

### 🚀 Optimizations

- Optimize BUG-075: Completely resolve memory leak issues in backend connection list polling. Automatically suspend polling when the Connections drawer is closed; introduced client-side Traffic Accumulator to perform incremental memory calculation via low-frequency traffic SSE stream when the drawer is closed, ensuring accumulated data updates on the bottom control panel.

### 🐞 Fixed Bugs

- Fix BUG-076: Resolve issue where the update button remained clickable and triggered duplicate downloads when the kernel was already the latest version. Added static version comparison (filtering tag prefixes/suffixes) to disable the button and show "Up to date" when versions match.
- Fix Auto-update 404 error: Created `updater/app-update.json` and redirected Tauri auto-update URL to the GitHub repository Raw address, ensuring check-for-updates in client no longer throws errors.
- Refine Silent Release Guide: Added Phase 3 in `clash_mini_silent_release.md` to establish updater configuration file maintenance instructions.

## v1.2.2

### 🚀 Optimizations

- Pre-flight preparations for performance and update optimizations.

## v1.2.1

### 🐞 Fixed Bugs

- Fix BUG-065: Pin active outbound node real-time subset rotation filtering limits. When clicking the node name in the active outbound node status bar to rotate, dynamically extract and apply current search, filter, sorting, and hide-timeout conditions to ensure the rotation is restricted within the currently displayed candidate node subset.
- Fix BUG-074: Kernel update connection timeout and redundant version formatting. Refactored the backend to introduce a `NetworkManager` multi-downgrade automatic fallback mechanism (Local Port -> System Proxy -> Direct) for checking kernel updates, solving timeout connection failures caused by network environments; added universal `formatCoreVersion` formatter on frontend to eliminate duplicate `vv` prefix and unify to `Ver.X.Y.Z` format.

## v1.2.0

### 🐞 Fixed Bugs

- Fix BUG-072: Resolve issue where Allow LAN switch bounced back automatically and failed to stay enabled. Added lowercase deserialization config and `ts-rs` conversion annotations to the backend core `FindProcessMode` model, eliminating bouncing switches caused by Mihomo core field parsing errors.

### 🚀 Optimizations

- Refine Subscription Card Right-Click Menu: Added context menu (Edit, Edit File, Copy Link, Update, Delete) on subscription cards, and supported a simple config editing dialog, adapting seamlessly to all 6 visual themes.

## v1.1.3

### 🐞 Fixed Bugs

- Fix BUG-066: Optimize speed slider breathing/pulsing animation in Cyberpunk skin. Switched to inset box-shadow and border breathing, accelerated breathing frequency, and dynamically scaled aurora flow speed with slider value, solving the clipping and lack-of-effect issues.
- Fix BUG-067: Optimize shadow slider feedback in Modern Flat skin. Introduced adaptive base shadow density variables for light and dark modes (darker in dark mode) to unify button, card, input, and panel projections.
- Enhance Adjustment Freedom: Unified the maximum limit range of double sliders under all styles from `2.0` (or `3.0`) to `5.0` to provide users with stronger visual contrast and fine-grained control.

## v1.1.2

### 🚀 Optimizations

- Added 1-click loop switching of active nodes in the navigation bar.
- Streamlined development agreement `clash_mini_agreements.md`, removing redundant pitfalls and release SOP.

## v2.0.4

### 🐞 Fixed Bugs

- Fix BUG-041: Completely restructured home page node list rendering, removing React state `isMinimalHeight` and height listeners. The node list now renders unconditionally and clips naturally with window size, fixing the blank list issue caused by rendering timings at initial load.
- Optimize Agreement: Updated [Highest Design Baseline] to skeuomorphic 3D and physical texture aesthetics, and corrected development boundaries and Rust backend refactoring rules.
- Fix Doc Consistency: Corrected bug registration references in `clash_mini_pitfalls.md` and `clash_mini_silent_release.md` to `bug_list.md`.

## v2.0.3

### 🚀 Optimizations

- Upgrade Compile Environment: Updated project dependencies, supporting TypeScript type checks and backend Clippy static compilation.

## v2.0.2

### 🚀 Optimizations

- Narrow Layout Optimization: Right-aligned the protocol column, left-aligned the node name, and centered the latency column in the home page node list, and optimized the minimum window height to `163px` in minimalist mode.

## v2.0.1

### 🐞 Fixed Bugs

- Fix BUG-034: Optimize subscription activation auto-chain actions, restricting speed-tests and fastest node selection strictly to the current filtered home page node subset, preventing unavailable nodes from being incorrectly selected.
- Archive README_First: Updated and archived beginner user guides.

## v1.1.9

### 🐞 Fixed Bugs

- Fix BUG-073: Implemented static system tray design on Windows, avoiding COM `E_FAIL` (os error -2147467259) errors when dynamic update instructions sent to Explorer are blocked under Administrator privileges.
- Fix BUG-038: Fix setting page "Active/History" connection switch being blocked by the header, making parts of it unclickable.

### 🚀 Optimizations

- Optimize STYLE-001: Upgraded 23 core interactive components (including buttons, selectors, switches, sliders, inputs, and cards) in main scene and settings page to skeuomorphic 3D Bevel textures and neon glow, linked to adaptive depth and glow variables.

## v1.1.8

### 🐞 Fixed Bugs

- Fix BUG-071: Client and Mihomo core auto-update development and UI dropdown integration. Upgraded `tauri-plugin-mihomo` dependency to support newer kernels (v1.19.27+), resolving blank active node lists.
- Fix BUG-072: Fix Allow LAN switch bouncing back due to LogLevel serialization issues in newer plugin models.rs.

### 🚀 Optimizations

- Popover Menu Restructuring: Reconstructed the sidebar "Help" button into an upward Popover menu, adapting to all 6 visual skins with 3D bevel and glow effects.
- Adaptive Updates: Supports client silent background update polling and boot-ready detection, integrating kernel hot-swap and service release mechanisms.

## Upstream Release History (Clash Verge History)

## v2.5.2

### 🐞 Fixed Bugs

- Possible styling errors in macOS tray speed display.

<details>
<summary><strong> ✨ New Features </strong></summary>

- Added display support for TrustTunnel, OpenVPN, Tailscale, GostRelay nodes.

</details>

<details>
<summary><strong> 🚀 Optimizations </strong></summary>

- Close autofill popups.

</details>
