// #[cfg(not(feature = "tracing"))]
use crate::{
    config::{Config, IClashTemp, IProfiles, IVerge},
    core::handle,
    logging,
    process::AsyncHandler,
    utils::{
        dirs::{self, PathBufExec as _},
        help,
    },
};
use anyhow::Result;
use chrono::{Local, TimeZone as _};
use clash_verge_logging::Type;
use std::path::Path;
use std::{path::PathBuf, str::FromStr as _};
use tauri_plugin_shell::ShellExt as _;
use tokio::fs;
use tokio::fs::DirEntry;

async fn delete_snapshot_logs(log_dir: &Path) -> Result<()> {
    let temp_dirs = [
        log_dir.join("temp"),
        log_dir.join("service").join("temp"),
        log_dir.join("sidecar").join("temp"),
    ];

    for temp_dir in temp_dirs.iter().filter(|d| d.exists()) {
        let mut entries = fs::read_dir(temp_dir).await?;
        while let Some(entry) = entries.next_entry().await? {
            let path = entry.path();
            if path.extension().and_then(|s| s.to_str()) == Some("log") {
                let _ = path.remove_if_exists();
                logging!(info, Type::Setup, "delete snapshot log file: {}", path.display());
            }
        }
    }

    Ok(())
}

// TODO flexi_logger 提供了最大保留天数，或许我们应该用内置删除log文件
/// 删除log文件
pub async fn delete_log() -> Result<()> {
    let log_dir = dirs::app_logs_dir()?;
    if !log_dir.exists() {
        return Ok(());
    }

    delete_snapshot_logs(&log_dir).await?;

    let auto_log_clean = {
        let verge = Config::verge().await;
        let verge = verge.data_arc();
        verge.auto_log_clean.unwrap_or(0)
    };

    // 1: 1天, 2: 7天, 3: 30天, 4: 90天
    let day = match auto_log_clean {
        1 => 1,
        2 => 7,
        3 => 30,
        4 => 90,
        _ => return Ok(()),
    };

    logging!(info, Type::Setup, "try to delete log files, day: {}", day);

    // %Y-%m-%d to NaiveDateTime
    let parse_time_str = |s: &str| {
        let sa: Vec<&str> = s.split('-').collect();
        if sa.len() != 4 {
            return Err(anyhow::anyhow!("invalid time str"));
        }

        let year = i32::from_str(sa[0])?;
        let month = u32::from_str(sa[1])?;
        let day = u32::from_str(sa[2])?;
        let time = chrono::NaiveDate::from_ymd_opt(year, month, day)
            .ok_or_else(|| anyhow::anyhow!("invalid time str"))?
            .and_hms_opt(0, 0, 0)
            .ok_or_else(|| anyhow::anyhow!("invalid time str"))?;
        Ok(time)
    };

    let process_file = async move |file: DirEntry| -> Result<()> {
        let file_name = file.file_name();
        let file_name = file_name.to_str().unwrap_or_default();

        if file_name.ends_with(".log") {
            let now = Local::now();
            let created_time = parse_time_str(&file_name[0..file_name.len() - 4])?;
            let file_time = Local
                .from_local_datetime(&created_time)
                .single()
                .ok_or_else(|| anyhow::anyhow!("invalid local datetime"))?;

            let duration = now.signed_duration_since(file_time);
            if duration.num_days() > day {
                let _ = file.path().remove_if_exists();
                logging!(info, Type::Setup, "delete log file: {}", file_name);
            }
        }
        Ok(())
    };

    let mut log_read_dir = fs::read_dir(&log_dir).await?;
    while let Some(entry) = log_read_dir.next_entry().await? {
        std::mem::drop(process_file(entry).await);
    }

    let service_log_dir = log_dir.join("service");
    if service_log_dir.exists() {
        let mut service_log_read_dir = fs::read_dir(service_log_dir).await?;
        while let Some(entry) = service_log_read_dir.next_entry().await? {
            std::mem::drop(process_file(entry).await);
        }
    }

    Ok(())
}

/// 确保目录结构存在
async fn ensure_directories() -> Result<()> {
    let directories = [
        ("app_home", dirs::app_home_dir()?),
        ("app_profiles", dirs::app_profiles_dir()?),
        ("app_logs", dirs::app_logs_dir()?),
    ];

    for (name, dir) in directories {
        if !dir.exists() {
            fs::create_dir_all(&dir)
                .await
                .map_err(|e| anyhow::anyhow!("Failed to create {} directory {:?}: {}", name, dir, e))?;
            logging!(info, Type::Setup, "Created {} directory: {:?}", name, dir);
        }
    }

    Ok(())
}

/// 初始化配置文件
async fn initialize_config_files() -> Result<()> {
    if let Ok(path) = dirs::clash_path()
        && !path.exists()
    {
        let template = IClashTemp::template().0;
        help::save_yaml(&path, &template, Some("# Clash Verge"))
            .map_err(|e| anyhow::anyhow!("Failed to create clash config: {}", e))?;
        logging!(info, Type::Setup, "Created clash config at {:?}", path);
    }

    if let Ok(path) = dirs::verge_path()
        && !path.exists()
    {
        let template = IVerge::template();
        help::save_yaml(&path, &template, Some("# Clash Verge"))
            .map_err(|e| anyhow::anyhow!("Failed to create verge config: {}", e))?;
        logging!(info, Type::Setup, "Created verge config at {:?}", path);
    }

    if let Ok(path) = dirs::profiles_path()
        && !path.exists()
    {
        let template = IProfiles::default();
        help::save_yaml(&path, &template, Some("# Clash Verge"))
            .map_err(|e| anyhow::anyhow!("Failed to create profiles config: {}", e))?;
        logging!(info, Type::Setup, "Created profiles config at {:?}", path);
    }

    // 验证并修正verge配置
    IVerge::validate_and_fix_config()
        .await
        .map_err(|e| anyhow::anyhow!("Failed to validate verge config: {}", e))?;

    Ok(())
}

/// 清理历史版本（v3.2.5 ~ v3.3.2）遗留的伴生看门狗目录与独立日志（静默容错，不阻断启动）
async fn cleanup_legacy_guardian_artifacts() {
    if let Some(local_app_data) = std::env::var_os("LOCALAPPDATA").filter(|v| !v.is_empty()) {
        let legacy_guard_dir = PathBuf::from(local_app_data).join(dirs::APP_ID).join("guard");
        if legacy_guard_dir.exists() {
            let _ = fs::remove_dir_all(&legacy_guard_dir).await;
        }
    }
    if let Ok(log_dir) = dirs::app_logs_dir() {
        let legacy_guard_log = log_dir.join("guardian.log");
        if legacy_guard_log.exists() {
            let _ = fs::remove_file(&legacy_guard_log).await;
        }
    }
}

/// Initialize all the config files
/// before tauri setup
pub async fn init_config() -> Result<()> {
    // We do not need init_portable_flag here anymore due to lib.rs will to the things
    // let _ = dirs::init_portable_flag();

    // We do not need init_log here anymore due to resolve will to the things

    ensure_directories().await?;

    initialize_config_files().await?;

    AsyncHandler::spawn(|| async {
        cleanup_legacy_guardian_artifacts().await;
        if let Err(e) = delete_log().await {
            logging!(warn, Type::Setup, "Failed to clean old logs: {}", e);
        }
        logging!(info, Type::Setup, "后台日志清理任务完成");
    });

    Ok(())
}

/// initialize app resources
/// after tauri setup
pub async fn init_resources() -> Result<()> {
    let app_dir = dirs::app_home_dir()?;
    let res_dir = dirs::app_resources_dir()?;

    if !app_dir.exists() {
        std::mem::drop(fs::create_dir_all(&app_dir).await);
    }
    if !res_dir.exists() {
        std::mem::drop(fs::create_dir_all(&res_dir).await);
    }

    // 需要复制到运行目录的资源文件（保证离线可用，避免内核联网下载被墙或冷启动空窗）：
    // - Country.mmdb：GeoIP 库，fallback-filter.geoip 与 GEOIP 规则默认走它；
    //   缺失时内核会联网下载 geoip.metadb（默认源 github 大陆不可达）→ 校验超时、订阅被判无效。
    // - geosite.dat：GEOSITE 规则必需，机场订阅常见写法，缺失时同样联网下载被墙。
    // - gfwlist.yaml -> ruleset/gfwlist.yaml（BUG-309）：GFWList 境外域名分流规则集随包预置；
    //   全新安装第 0 毫秒直接命中本地缓存，无需首次启动联网等待拉取（杜绝拉取完成前
    //   GitHub/YouTube 落 MATCH,DIRECT 直连被墙的冷启动空窗），运行期仍由内核按
    //   interval: 86400 定时自动更新；若运行期已拉取到更新版本，dest_modified > src_modified
    //   自动保留更新版本不被覆盖。
    // geoip.dat 不再随包：仅 geodata-mode: true 的罕见订阅才用，普通 GEOIP 规则走 mmdb。
    let file_list: [(&str, &str); 3] = [
        ("Country.mmdb", "Country.mmdb"),
        ("geosite.dat", "geosite.dat"),
        ("gfwlist.yaml", "ruleset/gfwlist.yaml"),
    ];

    // copy the resource file
    // if the source file is newer than the destination file, copy it over
    for (src_rel, dest_rel) in file_list.iter() {
        let src_path = res_dir.join(src_rel);
        let dest_path = app_dir.join(dest_rel);

        // 源文件不存在或为空（如开发环境未随包携带）时跳过，避免误报复制失败
        let src_len = fs::metadata(&src_path).await.map(|m| m.len()).unwrap_or(0);
        if !src_path.exists() || src_len == 0 {
            continue;
        }

        // 目标文件不存在或大小为0（如此前因网络超时下载失败残留的空文件）时直接覆盖复制
        let dest_len = fs::metadata(&dest_path).await.map(|m| m.len()).unwrap_or(0);
        if !dest_path.exists() || dest_len == 0 {
            handle_copy(&src_path, &dest_path, dest_rel).await;
            continue;
        }

        let src_modified = fs::metadata(&src_path).await.and_then(|m| m.modified());
        let dest_modified = fs::metadata(&dest_path).await.and_then(|m| m.modified());

        match (src_modified, dest_modified) {
            (Ok(src_modified), Ok(dest_modified)) => {
                if src_modified > dest_modified {
                    handle_copy(&src_path, &dest_path, dest_rel).await;
                }
            }
            _ => {
                logging!(debug, Type::Setup, "failed to get modified '{}'", dest_rel);
                handle_copy(&src_path, &dest_path, dest_rel).await;
            }
        };
    }

    Ok(())
}

const URL_PROTOCOL_REG_VALUE: &str = "";

fn format_scheme_open_command(app_exe: &str) -> String {
    let clean_exe = app_exe.trim_matches('"');
    format!("\"{clean_exe}\" \"%1\"")
}

/// initialize url scheme
pub fn init_scheme() -> Result<()> {
    use tauri::utils::platform::current_exe;
    use winreg::{RegKey, enums::HKEY_CURRENT_USER};

    let app_exe = current_exe()?;
    let app_exe = dunce::canonicalize(app_exe)?;
    let app_exe = app_exe.to_string_lossy().into_owned();
    let open_command = format_scheme_open_command(&app_exe);

    let hkcu = RegKey::predef(HKEY_CURRENT_USER);

    // Register clash-mini:// URL protocol
    let (clash_wa, _) = hkcu.create_subkey("Software\\Classes\\clash-mini")?;
    clash_wa.set_value("", &"Clash Mini")?;
    clash_wa.set_value("URL Protocol", &URL_PROTOCOL_REG_VALUE)?;
    let (default_icon_wa, _) = hkcu.create_subkey("Software\\Classes\\clash-mini\\DefaultIcon")?;
    default_icon_wa.set_value("", &app_exe)?;
    let (command_wa, _) = hkcu.create_subkey("Software\\Classes\\clash-mini\\Shell\\Open\\Command")?;
    command_wa.set_value("", &open_command)?;

    // Register clash:// URL protocol
    let (clash, _) = hkcu.create_subkey("Software\\Classes\\Clash")?;
    clash.set_value("", &"Clash Mini")?;
    clash.set_value("URL Protocol", &URL_PROTOCOL_REG_VALUE)?;
    let (default_icon, _) = hkcu.create_subkey("Software\\Classes\\Clash\\DefaultIcon")?;
    default_icon.set_value("", &app_exe)?;
    let (command, _) = hkcu.create_subkey("Software\\Classes\\Clash\\Shell\\Open\\Command")?;
    command.set_value("", &open_command)?;

    Ok(())
}

pub async fn startup_script() -> Result<()> {
    let app_handle = handle::Handle::app_handle();
    let script_path = {
        let verge = Config::verge().await;
        let verge = verge.data_arc();
        verge.startup_script.clone().unwrap_or_else(|| "".into())
    };

    if script_path.is_empty() {
        return Ok(());
    }

    let shell_type = if script_path.ends_with(".sh") {
        "bash"
    } else if script_path.ends_with(".ps1") || script_path.ends_with(".bat") {
        "powershell"
    } else {
        return Err(anyhow::anyhow!("unsupported script extension: {}", script_path));
    };

    let script_dir = PathBuf::from(script_path.as_str());
    if !script_dir.exists() {
        return Err(anyhow::anyhow!("script not found: {}", script_path));
    }

    let script_abs =
        std::fs::canonicalize(&script_dir).map_err(|e| anyhow::anyhow!("failed to canonicalize script path: {}", e))?;

    let parent_dir = script_abs.parent();
    let working_dir = parent_dir.unwrap_or(script_abs.as_path());

    // 【进程泄漏修复】不用 command.output()：其内部 spawn 后丢弃了子进程句柄，
    // 脚本挂起时本任务将永久等待、脚本进程常驻（注：本函数由 AsyncHandler 独立 spawn，
    // 卡住只阻塞该任务自身，不会阻塞主初始化流程）。改为手动 spawn + 事件消费循环 +
    // 超时显式 kill。脚本输出无需保留（原逻辑同样丢弃），但事件必须消费到通道关闭。
    let (mut rx, child) = app_handle
        .shell()
        .command(shell_type)
        .current_dir(working_dir)
        .args([script_abs.to_string_lossy().to_string()])
        .spawn()?;

    {
        let timeout = tokio::time::sleep(std::time::Duration::from_millis(
            crate::constants::timing::STARTUP_SCRIPT_TIMEOUT_MS,
        ));
        tokio::pin!(timeout);
        loop {
            tokio::select! {
                event = rx.recv() => {
                    // 通道关闭 = 进程结束且输出读完
                    if event.is_none() {
                        break;
                    }
                }
                _ = &mut timeout => {
                    if let Err(e) = child.kill() {
                        logging!(warn, Type::Setup, "启动脚本超时后终止进程失败: {e}");
                    }
                    // kill 后继续把通道消费到关闭，与 validate.rs 的超时分支保持一致：
                    // 确保子进程真实退出、残余输出排空，不留悬挂的事件发送端。
                    while rx.recv().await.is_some() {}
                    logging!(
                        error,
                        Type::Setup,
                        "启动脚本执行超时 ({}s)，已终止脚本进程: {}",
                        crate::constants::timing::STARTUP_SCRIPT_TIMEOUT_MS / 1000,
                        script_path
                    );
                    return Err(anyhow::anyhow!(
                        "startup script timed out after {} seconds: {}",
                        crate::constants::timing::STARTUP_SCRIPT_TIMEOUT_MS / 1000,
                        script_path
                    ));
                }
            }
        }
    }

    Ok(())
}

async fn handle_copy(src: &PathBuf, dest: &PathBuf, file: &str) {
    if let Some(parent) = dest.parent()
        && !parent.exists()
    {
        std::mem::drop(fs::create_dir_all(parent).await);
    }
    match fs::copy(src, dest).await {
        Ok(_) => {
            logging!(debug, Type::Setup, "resources copied '{}'", file);
        }
        Err(err) => {
            logging!(
                error,
                Type::Setup,
                "failed to copy resources '{}' to '{:?}', {}",
                file,
                dest,
                err
            );
        }
    };
}

#[cfg(test)]
mod tests {
    use super::{URL_PROTOCOL_REG_VALUE, format_scheme_open_command};

    #[test]
    fn format_scheme_open_command_quotes_executable_with_and_without_spaces() {
        assert_eq!(
            format_scheme_open_command(r"C:\Program Files\Clash Mini\clash-mini.exe"),
            r#""C:\Program Files\Clash Mini\clash-mini.exe" "%1""#
        );
        assert_eq!(
            format_scheme_open_command(r"D:\Tools\clash-mini.exe"),
            r#""D:\Tools\clash-mini.exe" "%1""#
        );
        assert_eq!(
            format_scheme_open_command(r#""C:\Program Files\Clash Mini\clash-mini.exe""#),
            r#""C:\Program Files\Clash Mini\clash-mini.exe" "%1""#
        );
    }

    #[test]
    fn url_protocol_registry_value_matches_windows_spec() {
        assert_eq!(URL_PROTOCOL_REG_VALUE, "");
    }
}
