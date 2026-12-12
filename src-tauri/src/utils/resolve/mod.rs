use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use anyhow::Result;
use tauri::async_runtime::JoinHandle;

use crate::{
    config::{Config, IVerge},
    core::{
        CoreManager, Timer,
        handle::Handle,
        logger::Logger,
        service::{SERVICE_MANAGER, ServiceManager, is_service_ipc_path_exists},
        sysopt,
        tray::Tray,
    },
    feat,
    module::lightweight::auto_lightweight_boot,
    process::AsyncHandler,
    utils::{init, server, window_manager::WindowManager},
};
use clash_verge_logging::{Type, logging, logging_error};
use clash_verge_signal;

pub mod scheme;
pub mod universal_parser;
pub mod window;
pub mod window_script;

static RESOLVE_DONE: AtomicBool = AtomicBool::new(false);
static RESOLVE_NOTIFY: tokio::sync::Notify = tokio::sync::Notify::const_new();
static PENDING_STARTUP_DEEP_LINKS: Mutex<Vec<String>> = Mutex::new(Vec::new());

pub fn set_pending_startup_deep_links(urls: Vec<String>) {
    if let Ok(mut pending) = PENDING_STARTUP_DEEP_LINKS.lock() {
        *pending = urls;
    }
}

pub fn has_pending_startup_deep_links() -> bool {
    PENDING_STARTUP_DEEP_LINKS
        .lock()
        .map(|pending| !pending.is_empty())
        .unwrap_or(false)
}

fn take_pending_startup_deep_links() -> Vec<String> {
    PENDING_STARTUP_DEEP_LINKS
        .lock()
        .map(|mut pending| std::mem::take(&mut *pending))
        .unwrap_or_default()
}

/// M2-01: 追踪启动阶段的 detached 任务，退出时统一 abort
static STARTUP_TASKS: Mutex<Vec<JoinHandle<()>>> = Mutex::new(Vec::new());

/// 将启动任务注册到全局追踪列表
fn track_startup_task(handle: JoinHandle<()>) {
    if let Ok(mut tasks) = STARTUP_TASKS.lock() {
        tasks.push(handle);
    }
}

/// M2-01: 退出时中止所有启动阶段任务
pub fn abort_startup_tasks() {
    if let Ok(mut tasks) = STARTUP_TASKS.lock() {
        for handle in tasks.drain(..) {
            handle.abort();
        }
    }
}

pub fn init_work_dir_and_logger() -> anyhow::Result<()> {
    AsyncHandler::block_on(async {
        init_work_config().await;
        init_resources().await;
        logging!(info, Type::Setup, "Initializing logger");
        // #[cfg(not(feature = "tokio-trace"))]
        Logger::global().init().await?;
        Ok(())
    })
}

pub fn resolve_setup_sync() {
    // 将单实例/PAC 服务直接调度至物理隔离的 DAEMON_RUNTIME，避免被 UI/WebView 任务牵连（BUG-394）
    server::embed_server();
    // M2-01: 追踪启动任务，退出时统一 abort
    let handle = AsyncHandler::spawn(|| async {
        AsyncHandler::spawn_blocking(init_scheme);
    });
    track_startup_task(handle);
}

pub fn resolve_setup_async() {
    let app_handle = Handle::app_handle().clone();
    // M2-01: 追踪启动任务，退出时统一 abort
    let handle = AsyncHandler::spawn(move || async move {
        scopeguard::defer! {
            resolve_done();
        }
        if let Err(e) = Tray::global().init(&app_handle).await {
            log::error!(target: "app", "[Setup] Failed to initialize tray: {}", e);
        }

        logging!(info, Type::ClashVergeRev, "Version: {}", env!("CARGO_PKG_VERSION"));

        // M2-01: 追踪 startup_script 任务
        let script_handle = AsyncHandler::spawn(|| async {
            init_startup_script().await;
        });
        track_startup_task(script_handle);
        init_verge_config().await;
        Config::verify_config_initialization().await;

        // 【自启对账】以配置为准重写真实的开机自启状态，并顺带清掉历史计划任务残留。
        // 旧实现只在用户拨开关时才写自启状态，启动流程没有对账，导致「开关显示关、
        // 残留任务/残留注册表值却仍在拉起」。失败不阻断启动，仅记日志、下一轮再对齐。
        if let Err(err) = crate::core::autostart::reconcile_on_startup().await {
            logging!(warn, Type::Setup, "开机自启对账失败（下一轮启动重试）: {}", err);
        }

        // 优化启动顺序（BUG-395）：
        // 只要开启了「启动时最小化」且用户已有真实订阅/配置，无论开机自启（--silent）还是手动双击启动，
        // 均全程跳过窗口与 WebView2 创建直接进入轻量模式托盘，避免露窗再关闭被 360 记录为关窗残留。
        let should_silent = crate::module::lightweight::should_enter_silent_tray_on_launch().await;
        let enable_auto_lightweight = Config::verge()
            .await
            .data_arc()
            .enable_auto_light_weight_mode
            .unwrap_or(false);
        let has_silent_arg = std::env::args().any(|arg| arg == "--silent");

        if should_silent && enable_auto_lightweight {
            // 静默启动+自动轻量模式：直接进入轻量模式，跳过窗口与 WebView2 创建
        } else {
            // 正常启动：按 should_silent 决定是否创建窗口
            init_window().await;
        }

        init_auto_lightweight_boot().await;

        let has_startup_deep_link = has_pending_startup_deep_links();
        if should_silent && !has_silent_arg && !has_startup_deep_link {
            Tray::global().notify_silent_running().await;
        }

        let core_init = AsyncHandler::spawn(|| async {
            init_service_manager().await;
            init_core_manager().await;

            // 防护：只有 Core 成功启动后才设置系统代理
            // start_core 失败时 running_mode 会被回滚为 NotRunning（lifecycle.rs:49-52）
            // 若此时仍调用 init_system_proxy，会将 OS 代理指向不存在的端口→断网；
            // 若上次异常退出遗留了指向本程序自身失效端口的系统代理/PAC，主动清理以恢复用户直连网络（P1-17）
            if !matches!(
                *CoreManager::global().get_running_mode(),
                crate::core::manager::RunningMode::NotRunning
            ) {
                init_system_proxy().await;
                init_system_proxy_guard().await;
            } else {
                logging!(warn, Type::Setup, "Core 启动失败，跳过系统代理设置以保护用户网络连接");
                cleanup_stale_own_sysproxy_on_startup_failure().await;
            }
        });

        let (core_res, ()) = futures::join!(core_init, init_timer());
        if let Err(err) = core_res {
            logging!(error, Type::Setup, "核心初始化异步任务异常中止: {}", err);
        }

        crate::module::monitor::start_background_monitor();
        Handle::refresh_clash();
        refresh_tray_menu().await;
        resolve_done();

        let startup_deep_links = take_pending_startup_deep_links();
        if !startup_deep_links.is_empty() {
            let deep_link_handle = AsyncHandler::spawn(move || async move {
                for url in startup_deep_links {
                    if Handle::global().is_exiting() {
                        break;
                    }
                    logging_error!(Type::Setup, scheme::resolve_scheme(&url).await);
                }
            });
            track_startup_task(deep_link_handle);
        }
    });
    track_startup_task(handle);
}

pub(super) fn init_scheme() {
    logging_error!(Type::Setup, init::init_scheme());
}

pub async fn resolve_scheme(param: &str) -> Result<()> {
    wait_for_resolve_done().await;
    if Handle::global().is_exiting() {
        return Ok(());
    }
    logging_error!(Type::Setup, scheme::resolve_scheme(param).await);
    Ok(())
}

pub(super) async fn init_resources() {
    logging_error!(Type::Setup, init::init_resources().await);
}

pub(super) async fn init_startup_script() {
    logging_error!(Type::Setup, init::startup_script().await);
}

pub(super) async fn init_timer() {
    logging_error!(Type::Setup, Timer::global().init().await);
}

pub(super) async fn init_auto_lightweight_boot() {
    logging_error!(Type::Setup, auto_lightweight_boot().await);
}

pub fn init_signal() {
    logging!(info, Type::Setup, "Initializing signal handlers...");
    clash_verge_signal::register(|| async {
        feat::quit().await;
    });
}

pub async fn init_work_config() {
    logging_error!(Type::Setup, init::init_config().await);
}

pub(super) async fn init_verge_config() {
    logging_error!(Type::Setup, Config::init_config().await);
}

pub(super) async fn init_service_manager() {
    clash_verge_service_ipc::set_config(Some(ServiceManager::config())).await;
    if !is_service_ipc_path_exists() {
        return;
    }
    let is_ok = SERVICE_MANAGER.init().await.is_ok();
    if is_ok {
        logging_error!(Type::Setup, SERVICE_MANAGER.refresh().await);
    }
}

pub(super) async fn init_core_manager() {
    logging_error!(Type::Setup, CoreManager::global().init().await);
}

pub(super) async fn init_system_proxy() {
    logging_error!(Type::Setup, sysopt::Sysopt::global().update_sysproxy().await);
}

pub(super) async fn init_system_proxy_guard() {
    sysopt::Sysopt::global().refresh_guard().await;
}

fn is_loopback_proxy_host(host: &str) -> bool {
    let trimmed = host.trim().trim_start_matches('[').trim_end_matches(']');
    trimmed.eq_ignore_ascii_case("127.0.0.1") || trimmed.eq_ignore_ascii_case("localhost") || trimmed == "::1"
}

fn is_stale_own_pac_url(url: &str, expected_pac_port: u16) -> bool {
    let trimmed = url.trim();
    ["127.0.0.1", "localhost", "[::1]"].iter().any(|host| {
        let prefix = format!("http://{host}:{expected_pac_port}/commands/pac");
        trimmed
            .get(..prefix.len())
            .is_some_and(|head| head.eq_ignore_ascii_case(&prefix))
            && matches!(trimmed.as_bytes().get(prefix.len()), None | Some(b'?') | Some(b'#'))
    })
}

fn is_stale_own_sysproxy(
    sys: &sysproxy::Sysproxy,
    auto: &sysproxy::Autoproxy,
    expected_mixed_port: u16,
    expected_pac_port: u16,
) -> bool {
    let own_sys = sys.enable && sys.port == expected_mixed_port && is_loopback_proxy_host(&sys.host);
    let own_pac = auto.enable && is_stale_own_pac_url(&auto.url, expected_pac_port);
    own_sys || own_pac
}

async fn cleanup_stale_own_sysproxy_on_startup_failure() {
    let expected_mixed_port = match Config::verge().await.latest_arc().verge_mixed_port {
        Some(port) => port,
        None => Config::clash().await.latest_arc().get_mixed_port(),
    };
    let expected_pac_port = IVerge::get_singleton_port();

    let probe = tokio::task::spawn_blocking(|| {
        let sys = sysproxy::Sysproxy::get_system_proxy();
        let auto = sysproxy::Autoproxy::get_auto_proxy();
        (sys, auto)
    })
    .await;

    let (sys_res, auto_res) = match probe {
        Ok(res) => res,
        Err(err) => {
            logging!(warn, Type::Setup, "读取系统代理状态任务失败，跳过启动清理: {err}");
            return;
        }
    };

    let sys = sys_res.unwrap_or_default();
    let auto = auto_res.unwrap_or_default();
    if is_stale_own_sysproxy(&sys, &auto, expected_mixed_port, expected_pac_port) {
        logging!(
            warn,
            Type::Setup,
            "检测到指向本程序失效端口的残留系统代理（{}:{} / pac_enable={}），执行安全清理以恢复网络连接",
            sys.host,
            sys.port,
            auto.enable
        );
        logging_error!(Type::Setup, sysopt::Sysopt::global().reset_sysproxy().await);
    }
}

pub(super) async fn refresh_tray_menu() {
    logging_error!(Type::Setup, Tray::global().update_part().await);
}

pub(super) async fn init_window() {
    let should_silent = crate::module::lightweight::should_enter_silent_tray_on_launch().await;
    WindowManager::create_window(!should_silent).await;
}

pub fn resolve_done() {
    RESOLVE_DONE.store(true, Ordering::Release);
    // 使用 notify_waiters() 唤醒所有等待初始化的协程，避免并发调用时部分协程被饿死
    RESOLVE_NOTIFY.notify_waiters();
}

pub async fn wait_for_resolve_done() {
    // 先注册 notified() 再检查标志，防止错过通知（与 ServiceManager::current() 同模式）
    loop {
        let notified = RESOLVE_NOTIFY.notified();
        if RESOLVE_DONE.load(Ordering::Acquire) {
            return;
        }
        notified.await;
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[tokio::test]
    async fn resolve_done_unblocks_waiters_and_is_idempotent() {
        resolve_done();
        resolve_done();

        tokio::time::timeout(Duration::from_millis(100), wait_for_resolve_done())
            .await
            .expect("wait_for_resolve_done should return immediately after resolve_done");
    }

    #[test]
    fn stale_own_sysproxy_matches_own_dead_ports_only() {
        let own_mixed = sysproxy::Sysproxy {
            enable: true,
            host: "127.0.0.1".into(),
            port: 10801,
            bypass: String::new(),
        };
        let disabled_auto = sysproxy::Autoproxy::default();
        assert!(is_stale_own_sysproxy(&own_mixed, &disabled_auto, 10801, 33335));

        let own_pac = sysproxy::Autoproxy {
            enable: true,
            url: "http://127.0.0.1:33335/commands/pac".into(),
        };
        assert!(is_stale_own_sysproxy(
            &sysproxy::Sysproxy::default(),
            &own_pac,
            10801,
            33335
        ));

        // 其它端口或非环回公司代理绝对不能误清
        let other_port = sysproxy::Sysproxy {
            enable: true,
            host: "127.0.0.1".into(),
            port: 7890,
            bypass: String::new(),
        };
        assert!(!is_stale_own_sysproxy(&other_port, &disabled_auto, 10801, 33335));

        let remote_corp = sysproxy::Sysproxy {
            enable: true,
            host: "proxy.corp.internal".into(),
            port: 10801,
            bypass: String::new(),
        };
        assert!(!is_stale_own_sysproxy(&remote_corp, &disabled_auto, 10801, 33335));

        let disabled_all = sysproxy::Sysproxy {
            enable: false,
            host: "127.0.0.1".into(),
            port: 10801,
            bypass: String::new(),
        };
        assert!(!is_stale_own_sysproxy(&disabled_all, &disabled_auto, 10801, 33335));
    }
}
