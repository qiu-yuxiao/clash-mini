use clash_verge_logging::{Type, logging};
use parking_lot::RwLock;
use std::fmt::{Debug, Display};
use sysinfo::System;
use tauri::{AppHandle, Manager as _, Runtime, State};

use deelevate::{PrivilegeLevel, Token};

pub struct SysInfo {
    system_name: String,
    system_version: String,
    system_kernel_version: String,
    system_arch: String,
}

impl Default for SysInfo {
    #[inline]
    fn default() -> Self {
        let system_name = System::name().unwrap_or_else(|| "Null".into());
        let system_version = System::long_os_version().unwrap_or_else(|| "Null".into());
        let system_kernel_version = System::kernel_version().unwrap_or_else(|| "Null".into());
        let system_arch = System::cpu_arch();
        Self {
            system_name,
            system_version,
            system_kernel_version,
            system_arch,
        }
    }
}

pub struct AppInfo {
    app_version: String,
    app_core_mode: String,
    pub app_is_admin: bool,
}

impl Default for AppInfo {
    #[inline]
    fn default() -> Self {
        Self {
            app_version: "0.0.0".into(),
            app_core_mode: "NotRunning".into(),
            app_is_admin: false,
        }
    }
}

#[derive(Default)]
pub struct Platform {
    pub sysinfo: SysInfo,
    pub appinfo: AppInfo,
}

impl Debug for Platform {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Platform")
            .field("system_name", &self.sysinfo.system_name)
            .field("system_version", &self.sysinfo.system_version)
            .field("system_kernel_version", &self.sysinfo.system_kernel_version)
            .field("system_arch", &self.sysinfo.system_arch)
            .field("app_version", &self.appinfo.app_version)
            .field("app_core_mode", &self.appinfo.app_core_mode)
            .field("app_is_admin", &self.appinfo.app_is_admin)
            .finish()
    }
}

impl Display for Platform {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "System Name: {}\nSystem Version: {}\nSystem kernel Version: {}\nSystem Arch: {}\nVerge Version: {}\nRunning Mode: {}\nIs Admin: {}",
            self.sysinfo.system_name,
            self.sysinfo.system_version,
            self.sysinfo.system_kernel_version,
            self.sysinfo.system_arch,
            self.appinfo.app_version,
            self.appinfo.app_core_mode,
            self.appinfo.app_is_admin
        )
    }
}

#[inline]
fn is_binary_admin() -> bool {
    Token::with_current_process()
        .and_then(|token| token.privilege_level())
        .map(|level| level != PrivilegeLevel::NotPrivileged)
        .unwrap_or(false)
}

#[inline]
pub fn set_app_core_mode<R: Runtime>(app: &AppHandle<R>, mode: impl Into<String>) {
    let Some(platform_spec) = app.try_state::<RwLock<Platform>>() else {
        logging!(
            warn,
            Type::System,
            "Platform state not yet initialized; skipping app_core_mode update"
        );
        return;
    };
    let mut spec = platform_spec.write();
    spec.appinfo.app_core_mode = mode.into();
}

#[inline]
pub fn is_current_app_handle_admin<R: Runtime>(app: &AppHandle<R>) -> bool {
    let Some(platform_spec) = app.try_state::<RwLock<Platform>>() else {
        logging!(
            warn,
            Type::System,
            "Platform state not yet initialized; falling back to direct privilege check"
        );
        return is_binary_admin();
    };
    let spec = platform_spec.read();
    spec.appinfo.app_is_admin
}

/// 初始化 Platform 状态并注册到 AppHandle
#[inline]
pub fn init_platform<R: Runtime>(app: &tauri::App<R>) {
    let app_version = app.package_info().version.to_string();
    let is_admin = is_binary_admin();

    let mut platform = Platform::default();
    platform.appinfo.app_version = app_version;
    platform.appinfo.app_is_admin = is_admin;

    app.manage(RwLock::new(platform));
}

// ===== Tauri 命令 =====

#[tauri::command]
pub fn app_is_admin(state: State<'_, RwLock<Platform>>) -> Result<bool, String> {
    Ok(state.inner().read().appinfo.app_is_admin)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    #[test]
    fn setup_registers_platform_and_signal_before_async_and_marks_exit() {
        let lib_src = include_str!("../lib.rs");
        let setup_start = lib_src.find(".setup(|app|").expect("missing .setup block");
        let setup_block = &lib_src[setup_start..];

        let init_platform_pos = setup_block
            .find("crate::utils::sysinfo::init_platform(app);")
            .expect("missing init_platform(app)");
        let init_signal_pos = setup_block
            .find("resolve::init_signal();")
            .expect("missing resolve::init_signal()");
        let deep_links_pos = setup_block
            .find("app_init::setup_deep_links(app);")
            .expect("missing setup_deep_links(app)");
        let setup_sync_pos = setup_block
            .find("resolve::resolve_setup_sync();")
            .expect("missing resolve_setup_sync()");
        let setup_async_pos = setup_block
            .find("resolve::resolve_setup_async();")
            .expect("missing resolve_setup_async()");

        assert!(init_platform_pos < deep_links_pos);
        assert!(init_platform_pos < setup_sync_pos);
        assert!(init_platform_pos < setup_async_pos);
        assert!(init_signal_pos < deep_links_pos);
        assert!(init_signal_pos < setup_sync_pos);
        assert!(init_signal_pos < setup_async_pos);

        let exit_branch_pos = lib_src
            .find("tauri::RunEvent::Exit =>")
            .expect("missing RunEvent::Exit");
        let exit_branch = &lib_src[exit_branch_pos..];
        let next_branch = exit_branch
            .find("tauri::RunEvent::ExitRequested")
            .expect("missing RunEvent::ExitRequested");
        assert!(exit_branch[..next_branch].contains("set_is_exiting()"));

        let sysinfo_src = include_str!("sysinfo.rs");
        let prod_src = sysinfo_src.split("#[cfg(test)]").next().unwrap_or(sysinfo_src);
        assert!(!prod_src.contains(".state::<RwLock<Platform>>()"));
    }
}
