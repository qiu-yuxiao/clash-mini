use crate::config::{
    CURRENT_VERGE_CONFIG_VERSION, Config, IMPLICIT_LEGACY_VERSION, backup_before_migration, migrate_verge,
};
use crate::{
    config::DEFAULT_PAC,
    utils::{dirs, help},
};
use anyhow::Result;
use clash_verge_logging::{Type, logging};
use log::LevelFilter;
use serde::{Deserialize, Serialize};
use smartstring::alias::String;

// TODO: VergeConfig 当前通过 Draft 包装器使用 RwLock<Arc<T>> 嵌套结构，
// 存在以下潜在问题：
// 1. 结构复杂，读写路径不直观，容易引入数据不一致风险
// 2. 草稿（draft）与已提交（committed）数据双轨制，在并发场景下需要谨慎处理
// 3. 未来可考虑简化为单一的 ArcSwap 或 tokio::sync::RwLock 方案，
//    或使用更清晰的状态机来管理配置变更流程

/// ### `verge.yaml` schema
#[derive(Default, Debug, Clone, Deserialize, Serialize)]
pub struct IVerge {
    /// 配置格式版本号（**独立**于应用版本号；缺失视为 v1）。
    /// 仅在配置格式发生破坏性变更（字段重命名/类型变更/结构调整）时递增，
    /// 由 `config::migrate` 负责读取时逐级迁移、写入时落当前版本。
    pub config_version: Option<u32>,

    /// app log level
    /// silent | error | warn | info | debug | trace
    pub app_log_level: Option<String>,

    /// app log max size in KB
    pub app_log_max_size: Option<u64>,

    /// app log max count
    pub app_log_max_count: Option<usize>,

    // i18n
    pub language: Option<String>,

    /// `light` or `dark` or `system`
    pub theme_mode: Option<String>,

    /// copy env type
    pub env_type: Option<String>,

    /// start page
    pub start_page: Option<String>,
    /// startup script path
    pub startup_script: Option<String>,

    /// enable traffic graph default is true
    pub traffic_graph: Option<bool>,

    /// show memory info (only for Clash Meta)
    pub enable_memory_usage: Option<bool>,

    /// enable group icon
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enable_group_icon: Option<bool>,

    /// pause render traffic stats on blur
    pub pause_render_traffic_stats_on_blur: Option<bool>,

    /// menu icon
    #[serde(skip_serializing_if = "Option::is_none")]
    pub menu_icon: Option<String>,

    /// menu order
    #[serde(skip_serializing_if = "Option::is_none")]
    pub menu_order: Option<Vec<String>>,

    /// toast / notice position on screen
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notice_position: Option<String>,

    /// collapse navigation bar
    pub collapse_navbar: Option<bool>,

    /// clash tun mode
    pub enable_tun_mode: Option<bool>,

    /// tun mode domain sniffer switch (`None` = auto unless subscription sets false)
    pub enable_tun_sniffer: Option<bool>,

    /// can the app auto startup
    pub enable_auto_launch: Option<bool>,

    /// not show the window on launch
    pub enable_silent_start: Option<bool>,

    /// set system proxy
    pub enable_system_proxy: Option<bool>,

    /// enable proxy guard
    pub enable_proxy_guard: Option<bool>,

    /// enable bypass format check
    pub enable_bypass_check: Option<bool>,

    /// always use default bypass
    pub use_default_bypass: Option<bool>,

    /// set system proxy bypass
    pub system_proxy_bypass: Option<String>,

    /// proxy guard duration
    pub proxy_guard_duration: Option<u64>,

    /// use pac mode
    pub proxy_auto_config: Option<bool>,

    /// pac script content
    pub pac_file_content: Option<String>,

    /// proxy host address
    pub proxy_host: Option<String>,

    /// theme setting
    pub theme_setting: Option<IVergeTheme>,

    /// web ui list
    pub web_ui_list: Option<Vec<String>>,

    /// clash core path
    #[serde(skip_serializing_if = "Option::is_none")]
    pub clash_core: Option<String>,

    /// enable always on top
    pub enable_always_on_top: Option<bool>,

    /// 首页卡片设置
    /// 控制首页各个卡片的显示和隐藏
    pub home_cards: Option<serde_json::Value>,

    /// 切换代理时自动关闭连接
    pub auto_close_connection: Option<bool>,

    /// 是否自动检查更新
    pub auto_check_update: Option<bool>,

    /// 默认的延迟测试连接
    pub default_latency_test: Option<String>,

    /// 是否自动检测当前节点延迟
    pub enable_auto_delay_detection: Option<bool>,

    /// 自动检测当前节点延迟的间隔（分钟）
    pub auto_delay_detection_interval_minutes: Option<u64>,

    /// 是否使用内部的脚本支持，默认为真
    pub enable_builtin_enhanced: Option<bool>,

    /// proxy 页面布局 列数
    pub proxy_layout_column: Option<u8>,

    /// 测试站列表
    pub test_list: Option<Vec<IVergeTestItem>>,

    /// 日志清理
    /// 0: 不清理; 1: 1天；2: 7天; 3: 30天; 4: 90天
    pub auto_log_clean: Option<i32>,

    /// verge 的各种 port 用于覆盖 clash 的各种 port
    pub verge_mixed_port: Option<u16>,

    pub verge_socks_port: Option<u16>,

    pub verge_socks_enabled: Option<bool>,

    pub verge_port: Option<u16>,

    pub verge_http_enabled: Option<bool>,

    /// 自动进入轻量模式
    pub enable_auto_light_weight_mode: Option<bool>,

    /// 自动进入轻量模式的延迟（分钟）
    pub auto_light_weight_minutes: Option<u64>,

    /// 启用代理页面自动滚动
    pub enable_hover_jump_navigator: Option<bool>,

    /// 代理页面自动滚动延迟（毫秒）
    pub hover_jump_navigator_delay: Option<u64>,

    /// 启用外部控制器
    pub enable_external_controller: Option<bool>,

    /// 代理方式 (全局代理: "proxy" | GFWList: "direct" | 添加网址: "addurl")
    /// 出厂默认 GFWList（direct）：GFWList 命中的走代理，其余直连。
    /// "addurl" 与 "direct" 路由行为一致（GFWList + 手动名单），仅作为 UI 中“添加网址”档位的持久态。
    pub rule_fallback: Option<String>,
}

#[derive(Default, Debug, Clone, Deserialize, Serialize)]
pub struct IVergeTestItem {
    pub uid: Option<String>,
    pub name: Option<String>,
    pub icon: Option<String>,
    pub url: Option<String>,
}

#[derive(Default, Debug, Clone, Deserialize, Serialize)]
pub struct IVergeTheme {
    pub primary_color: Option<String>,
    pub secondary_color: Option<String>,
    pub primary_text: Option<String>,
    pub secondary_text: Option<String>,

    pub info_color: Option<String>,
    pub error_color: Option<String>,
    pub warning_color: Option<String>,
    pub success_color: Option<String>,

    pub font_family: Option<String>,
}

impl IVerge {
    /// 有效的clash核心名称（alpha 内核支持已移除；历史配置中的 alpha 值会在校验时自动修正为 mini-mihomo）
    pub const VALID_CLASH_CORES: &'static [&'static str] = &["mini-mihomo"];

    /// 验证并修正配置文件中的clash_core值
    pub async fn validate_and_fix_config() -> Result<()> {
        let config_path = dirs::verge_path()?;
        let mut config = match help::read_yaml::<Self>(&config_path) {
            Ok(config) => config,
            Err(_) => Self::template(),
        };

        let mut needs_fix = false;

        if let Some(ref core) = config.clash_core {
            let core_str = core.trim();
            if core_str.is_empty() || !Self::VALID_CLASH_CORES.contains(&core_str) {
                logging!(
                    warn,
                    Type::Config,
                    "启动时发现无效的clash_core配置: '{}', 将自动修正为 'mini-mihomo'",
                    core
                );
                config.clash_core = Some("mini-mihomo".into());
                needs_fix = true;
            }
        } else {
            logging!(
                info,
                Type::Config,
                "启动时发现未配置clash_core, 将设置为默认值 'mini-mihomo'"
            );
            config.clash_core = Some("mini-mihomo".into());
            needs_fix = true;
        }

        // 修正后保存配置
        if needs_fix {
            logging!(info, Type::Config, "正在保存修正后的配置文件...");
            help::save_yaml(&config_path, &config, Some("# Clash Verge Config"))?;
            logging!(info, Type::Config, "配置文件修正完成，需要重新加载配置");

            Self::reload_config_after_fix(config).await?;
        } else {
            logging!(info, Type::Config, "clash_core配置验证通过: {:?}", config.clash_core);
        }

        Ok(())
    }

    /// 配置修正后重新加载配置
    async fn reload_config_after_fix(updated_config: Self) -> Result<()> {
        logging!(
            info,
            Type::Config,
            "内存配置已强制更新，新的clash_core: {:?}",
            &updated_config.clash_core
        );

        let config_draft = Config::verge().await;
        config_draft.edit_draft(|d| {
            *d = updated_config;
        });
        config_draft.apply();

        Ok(())
    }

    /// 校验并将 `clash_core` 归一化为白名单值，避免运行期被 IPC 改写后污染服务执行路径（BUG-413）。
    pub fn normalize_valid_clash_core(raw: Option<&str>) -> &'static str {
        let Some(candidate) = raw.map(str::trim).filter(|s| !s.is_empty()) else {
            return "mini-mihomo";
        };
        Self::VALID_CLASH_CORES
            .iter()
            .copied()
            .find(|&allowed| allowed == candidate)
            .unwrap_or("mini-mihomo")
    }

    pub fn get_valid_clash_core(&self) -> String {
        Self::normalize_valid_clash_core(self.clash_core.as_deref()).into()
    }

    pub fn new() -> Self {
        match dirs::verge_path() {
            Ok(path) => match help::read_yaml::<Self>(&path) {
                Ok(mut config) => {
                    // 【配置版本迁移】缺失 `config_version` 的历史配置视为 v1，
                    // 按版本逐级迁移；原先写在这里的 `start_page == "/home"` 临时兼容
                    // 已收编为正式迁移 `migrate_verge_v1_to_v2`，便于单测与后续扩展。
                    // 备份成功才迁移：备份失败则中止（配置保持旧版本原样，下次启动重试），
                    // 宁可不迁移也不在无备份的情况下改写用户配置。
                    let from_version = config.config_version.unwrap_or(IMPLICIT_LEGACY_VERSION);
                    if from_version < CURRENT_VERGE_CONFIG_VERSION
                        && backup_before_migration(&path, from_version).is_none()
                    {
                        logging!(
                            warn,
                            Type::Config,
                            "verge.yaml 迁移前备份失败，本次跳过迁移（配置保持 v{from_version}，下次启动重试）"
                        );
                        return config;
                    }
                    let migrated = migrate_verge(&mut config, from_version);
                    config.config_version = Some(migrated);
                    if migrated != from_version
                        && let Err(e) = config.save_file()
                    {
                        logging!(
                            warn,
                            Type::Config,
                            "配置迁移后写回 verge.yaml 失败（本次迁移仅在内存生效）: {e}"
                        );
                    }
                    config
                }
                Err(err) => {
                    logging!(error, Type::Config, "{err}");
                    Self::template()
                }
            },
            Err(err) => {
                logging!(error, Type::Config, "{err}");
                Self::template()
            }
        }
    }

    pub fn template() -> Self {
        Self {
            config_version: Some(CURRENT_VERGE_CONFIG_VERSION),
            app_log_max_size: Some(128),
            // 保留 40 个文件（128KB/个 ≈ 5MB）：实测日志约 40 分钟轮转一次，
            // 40 × 40min ≈ 26 小时，可覆盖「过夜后用户才来报障」的场景。
            // 此前为 8 个（≈ 4.5 小时），实测中排查一次断流事故几乎要翻遍全部日志，
            // 且若用户次日才反馈，现场已随轮转被删除。
            app_log_max_count: Some(40),
            clash_core: Some("mini-mihomo".into()),
            language: Some(clash_verge_i18n::system_language().into()),
            theme_mode: Some("dark".into()),
            env_type: Some("powershell".into()),
            start_page: Some("/".into()),
            traffic_graph: Some(true),
            enable_memory_usage: Some(true),
            enable_group_icon: Some(true),
            pause_render_traffic_stats_on_blur: Some(true),
            menu_icon: Some("monochrome".into()),
            notice_position: Some("top-right".into()),
            collapse_navbar: Some(false),
            enable_auto_launch: Some(false),
            enable_silent_start: Some(false),
            enable_hover_jump_navigator: Some(true),
            hover_jump_navigator_delay: Some(280),
            enable_system_proxy: Some(true),
            proxy_auto_config: Some(false),
            pac_file_content: Some(DEFAULT_PAC.into()),
            proxy_host: Some("127.0.0.1".into()),
            verge_mixed_port: Some(10801),
            verge_socks_port: Some(10802),
            verge_socks_enabled: Some(false),
            verge_port: Some(10803),
            verge_http_enabled: Some(false),
            enable_proxy_guard: Some(true),
            enable_bypass_check: Some(true),
            use_default_bypass: Some(true),
            proxy_guard_duration: Some(30),
            auto_close_connection: Some(false),
            auto_check_update: Some(true),
            enable_builtin_enhanced: Some(true),
            auto_log_clean: Some(2), // 1: 1天, 2: 7天, 3: 30天, 4: 90天

            enable_always_on_top: Some(false),
            enable_auto_light_weight_mode: Some(true),
            auto_light_weight_minutes: Some(5),
            home_cards: None,
            enable_external_controller: Some(false),
            rule_fallback: Some("direct".into()),
            ..Self::default()
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct TempTunFallbackSnapshot {
    persisted_enable_tun_mode: Option<bool>,
    persisted_enable_system_proxy: Option<bool>,
}

/// 当冷启动期间已启用系统服务瞬时响应超时时，内存态临时回退为 Sidecar + 系统代理以保持界面诚实（BUG-298），
/// 同时由本会话守卫锁定磁盘原始 `enable_tun_mode` / `enable_system_proxy` 值，防止后续改语言/皮肤等任意配置落盘把临时态覆写到 `verge.yaml`（BUG-328）。
static SESSION_TEMP_TUN_FALLBACK: parking_lot::Mutex<Option<TempTunFallbackSnapshot>> = parking_lot::Mutex::new(None);

impl IVerge {
    /// 进入当次会话临时回退保护态（仅在首次触发时捕获磁盘原始期望，避免同会话重复回退覆盖原始快照）。
    pub fn enter_temp_tun_fallback(persisted_tun: Option<bool>, persisted_sysproxy: Option<bool>) {
        let mut guard = SESSION_TEMP_TUN_FALLBACK.lock();
        if guard.is_none() {
            *guard = Some(TempTunFallbackSnapshot {
                persisted_enable_tun_mode: persisted_tun,
                persisted_enable_system_proxy: persisted_sysproxy,
            });
        }
    }

    /// 解除当次会话临时回退保护态（用户显式切换 TUN / 系统代理开关，或服务未安装/禁用执行永久回退时调用）。
    pub fn clear_temp_tun_fallback() {
        *SESSION_TEMP_TUN_FALLBACK.lock() = None;
    }

    fn effective_for_disk(&self) -> std::borrow::Cow<'_, Self> {
        let locked_snapshot = *SESSION_TEMP_TUN_FALLBACK.lock();
        if let Some(snapshot) = locked_snapshot {
            let mut disk_copy = self.clone();
            disk_copy.enable_tun_mode = snapshot.persisted_enable_tun_mode;
            disk_copy.enable_system_proxy = snapshot.persisted_enable_system_proxy;
            std::borrow::Cow::Owned(disk_copy)
        } else {
            std::borrow::Cow::Borrowed(self)
        }
    }

    /// Save IVerge App Config
    pub fn save_file(&self) -> Result<()> {
        let to_persist = self.effective_for_disk();
        help::save_yaml(&dirs::verge_path()?, to_persist.as_ref(), Some("# Clash Verge Config"))
    }

    /// patch verge config
    /// only save to file
    #[allow(clippy::cognitive_complexity)]
    pub fn patch_config(&mut self, patch: &Self) {
        macro_rules! patch {
            ($key: tt) => {
                if patch.$key.is_some() {
                    self.$key = patch.$key.clone();
                }
            };
        }

        patch!(app_log_level);
        patch!(app_log_max_size);
        patch!(app_log_max_count);

        patch!(language);
        patch!(theme_mode);
        patch!(env_type);
        patch!(start_page);
        patch!(traffic_graph);
        patch!(enable_memory_usage);
        patch!(enable_group_icon);
        patch!(pause_render_traffic_stats_on_blur);
        patch!(menu_icon);
        patch!(menu_order);
        patch!(notice_position);
        patch!(collapse_navbar);

        patch!(enable_tun_mode);
        patch!(enable_tun_sniffer);
        patch!(enable_auto_launch);
        patch!(enable_silent_start);
        patch!(enable_hover_jump_navigator);
        patch!(hover_jump_navigator_delay);
        patch!(verge_mixed_port);
        patch!(verge_socks_port);
        patch!(verge_socks_enabled);
        patch!(verge_port);
        patch!(verge_http_enabled);
        patch!(enable_system_proxy);
        patch!(enable_proxy_guard);
        patch!(enable_bypass_check);
        patch!(use_default_bypass);
        patch!(system_proxy_bypass);
        patch!(proxy_guard_duration);
        patch!(proxy_auto_config);
        patch!(pac_file_content);
        patch!(proxy_host);
        patch!(theme_setting);
        patch!(web_ui_list);
        if let Some(ref requested_core) = patch.clash_core {
            let normalized = Self::normalize_valid_clash_core(Some(requested_core.as_str()));
            if requested_core.trim() != normalized {
                logging!(
                    warn,
                    Type::Config,
                    "拒绝非白名单 clash_core 配置 '{}'，已强制收敛为 '{}'",
                    requested_core,
                    normalized
                );
            }
            self.clash_core = Some(normalized.into());
        }
        patch!(enable_always_on_top);

        patch!(auto_close_connection);
        patch!(auto_check_update);
        patch!(default_latency_test);
        patch!(enable_auto_delay_detection);
        patch!(auto_delay_detection_interval_minutes);
        patch!(enable_builtin_enhanced);
        patch!(proxy_layout_column);
        patch!(test_list);
        patch!(auto_log_clean);

        patch!(enable_auto_light_weight_mode);
        patch!(auto_light_weight_minutes);
        patch!(home_cards);
        patch!(enable_external_controller);
        patch!(rule_fallback);
    }

    pub const fn get_singleton_port() -> u16 {
        crate::constants::network::ports::SINGLETON_SERVER
    }

    /// 获取日志等级
    pub fn get_log_level(&self) -> LevelFilter {
        if let Some(level) = self.app_log_level.as_ref() {
            match level.to_lowercase().as_str() {
                "silent" => LevelFilter::Off,
                "error" => LevelFilter::Error,
                "warn" => LevelFilter::Warn,
                "info" => LevelFilter::Info,
                "debug" => LevelFilter::Debug,
                "trace" => LevelFilter::Trace,
                _ => LevelFilter::Info,
            }
        } else {
            LevelFilter::Info
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_temp_tun_fallback_preserves_disk_state_until_cleared() {
        IVerge::clear_temp_tun_fallback();

        // 模拟冷启动时磁盘原始状态为 enable_tun_mode=true, enable_system_proxy=false
        IVerge::enter_temp_tun_fallback(Some(true), Some(false));
        // 同会话重复进入不会覆盖首次捕获的磁盘快照
        IVerge::enter_temp_tun_fallback(Some(false), Some(true));

        // 内存态已回退为 TUN=false, sysproxy=true，且用户随后修改了其它无关设置（如 language）
        let in_memory = IVerge {
            enable_tun_mode: Some(false),
            enable_system_proxy: Some(true),
            language: Some("en".into()),
            ..IVerge::default()
        };

        let disk_view = in_memory.effective_for_disk();
        assert_eq!(disk_view.enable_tun_mode, Some(true));
        assert_eq!(disk_view.enable_system_proxy, Some(false));
        assert_eq!(disk_view.language.as_deref(), Some("en"));

        // 用户显式切换代理开关或执行永久回退后解除锁定，落盘视图与内存态重新一致
        IVerge::clear_temp_tun_fallback();
        let unlocked_view = in_memory.effective_for_disk();
        assert_eq!(unlocked_view.enable_tun_mode, Some(false));
        assert_eq!(unlocked_view.enable_system_proxy, Some(true));
    }

    #[test]
    fn test_clash_core_runtime_whitelist_rejects_untrusted_values() {
        assert_eq!(IVerge::normalize_valid_clash_core(None), "mini-mihomo");
        assert_eq!(IVerge::normalize_valid_clash_core(Some("")), "mini-mihomo");
        assert_eq!(
            IVerge::normalize_valid_clash_core(Some("  mini-mihomo  ")),
            "mini-mihomo"
        );
        assert_eq!(
            IVerge::normalize_valid_clash_core(Some("verge-mihomo-alpha")),
            "mini-mihomo"
        );
        assert_eq!(IVerge::normalize_valid_clash_core(Some(r"..\..\evil")), "mini-mihomo");

        let mut cfg = IVerge::default();
        cfg.patch_config(&IVerge {
            clash_core: Some(r"..\attacker".into()),
            ..IVerge::default()
        });
        assert_eq!(cfg.get_valid_clash_core(), "mini-mihomo");
        assert_eq!(cfg.clash_core.as_deref(), Some("mini-mihomo"));
    }

    #[test]
    fn test_patch_config_ignores_startup_script() {
        let mut cfg = IVerge::default();
        cfg.patch_config(&IVerge {
            startup_script: Some("C:\\temp\\evil.bat".into()),
            language: Some("en".into()),
            ..IVerge::default()
        });
        assert!(cfg.startup_script.is_none());
        assert_eq!(cfg.language.as_deref(), Some("en"));
    }
}
