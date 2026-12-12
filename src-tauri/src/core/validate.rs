use anyhow::Result;
use scopeguard::defer;
use serde::Serialize;
use smartstring::alias::String;
use std::{
    fmt,
    sync::atomic::{AtomicBool, Ordering},
};
use tauri_plugin_shell::ShellExt as _;
use tauri_plugin_shell::process::CommandEvent;
use tokio::fs;

use crate::config::{Config, ConfigType};
use crate::constants::timing::VALIDATE_CONTROL_TIMEOUT_MS;
use crate::core::handle;
use crate::singleton;
use crate::utils::dirs;
use clash_verge_logging::{Type, logging};

pub struct CoreConfigValidator {
    is_processing: AtomicBool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ValidationErrorKind {
    FileMissing,
    FileRead,
    YamlSyntax,
    YamlMapping,
    CoreRejected,
    ProcessTerminated,
    Timeout,
}

impl ValidationErrorKind {
    pub fn from_message(message: &str) -> Self {
        let lower = message.to_ascii_lowercase();

        if lower.contains("file not found") {
            Self::FileMissing
        } else if lower.contains("failed to read") || lower.contains("无法读取") {
            Self::FileRead
        } else if lower.contains("mapping values are not allowed")
            || lower.contains("failed to transform to yaml mapping")
            || lower.contains("failed to apply merge")
        {
            Self::YamlMapping
        } else if lower.contains("yaml syntax error") || lower.contains("did not find expected key") {
            Self::YamlSyntax
        } else if lower.contains("timeout") || lower.contains("超时") {
            Self::Timeout
        } else if lower.contains("terminated") || lower.contains("被终止") {
            Self::ProcessTerminated
        } else {
            Self::CoreRejected
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ValidationSkipReason {
    Exiting,
    Debounced,
}

impl fmt::Display for ValidationSkipReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Exiting => write!(f, "application is exiting"),
            Self::Debounced => write!(f, "debounced"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "status", rename_all = "camelCase")]
pub enum ValidationOutcome {
    Valid,
    Invalid { kind: ValidationErrorKind, message: String },
    Skipped { reason: ValidationSkipReason },
    Busy,
}

impl ValidationOutcome {
    pub fn invalid(kind: ValidationErrorKind, message: impl Into<String>) -> Self {
        Self::Invalid {
            kind,
            message: message.into(),
        }
    }

    pub fn invalid_from_message(message: impl Into<String>) -> Self {
        let message = message.into();
        Self::invalid(ValidationErrorKind::from_message(&message), message)
    }

    pub const fn is_valid(&self) -> bool {
        matches!(self, Self::Valid)
    }
}

impl fmt::Display for ValidationOutcome {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Valid => write!(f, "configuration is valid"),
            Self::Invalid { message, .. } => write!(f, "{message}"),
            Self::Skipped { reason } => write!(f, "Configuration validation skipped: {reason}"),
            Self::Busy => write!(f, "Configuration validation is already running"),
        }
    }
}

impl CoreConfigValidator {
    pub const fn new() -> Self {
        Self {
            is_processing: AtomicBool::new(false),
        }
    }

    pub fn try_start(&self) -> bool {
        !self.is_processing.swap(true, Ordering::AcqRel)
    }

    pub fn finish(&self) {
        self.is_processing.store(false, Ordering::Release)
    }
}

impl CoreConfigValidator {
    /// 检查文件是否为脚本文件
    async fn is_script_file(path: &str) -> Result<bool> {
        // 1. 先通过扩展名快速判断
        if has_ext(path, "yaml") || has_ext(path, "yml") {
            return Ok(false); // YAML文件不是脚本文件
        } else if has_ext(path, "js") {
            return Ok(true); // JS文件是脚本文件
        }

        // 2. 读取文件内容
        let content = match fs::read_to_string(path).await {
            Ok(content) => content,
            Err(err) => {
                logging!(warn, Type::Validate, "无法读取文件以检测类型: {}, 错误: {}", path, err);
                return Err(anyhow::anyhow!("Failed to read file to detect type: {}", err));
            }
        };

        // 3. 检查是否存在明显的YAML特征
        let has_yaml_features = content.contains(": ")
            || content.contains("#")
            || content.contains("---")
            || content.lines().any(|line| line.trim().starts_with("- "));

        // 4. 检查是否存在明显的JS特征
        let has_js_features = content.contains("function ")
            || content.contains("const ")
            || content.contains("let ")
            || content.contains("var ")
            || content.contains("//")
            || content.contains("/*")
            || content.contains("*/")
            || content.contains("export ")
            || content.contains("import ");

        // 5. 决策逻辑
        if has_yaml_features && !has_js_features {
            // 只有YAML特征，没有JS特征
            return Ok(false);
        } else if has_js_features && !has_yaml_features {
            // 只有JS特征，没有YAML特征
            return Ok(true);
        } else if has_yaml_features && has_js_features {
            // 两种特征都有，需要更精细判断
            // 优先检查是否有明确的JS结构特征
            if content.contains("function main")
                || content.contains("module.exports")
                || content.contains("export default")
            {
                return Ok(true);
            }

            // 检查冒号后是否有空格（YAML的典型特征）
            let yaml_pattern_count = content.lines().filter(|line| line.contains(": ")).count();

            if yaml_pattern_count > 2 {
                return Ok(false); // 多个键值对格式，更可能是YAML
            }
        }

        // 默认情况：无法确定时，假设为非脚本文件（更安全）
        logging!(debug, Type::Validate, "无法确定文件类型，默认当作YAML处理: {}", path);
        Ok(false)
    }

    /// 只进行文件语法检查，不进行完整验证
    async fn validate_file_syntax_outcome(config_path: &str) -> Result<ValidationOutcome> {
        logging!(info, Type::Validate, "开始检查文件: {}", config_path);

        // 读取文件内容
        let content = match fs::read_to_string(config_path).await {
            Ok(content) => content,
            Err(err) => {
                let error_msg: String = format!("Failed to read file: {err}").into();
                logging!(error, Type::Validate, "无法读取文件: {}", error_msg);
                return Ok(ValidationOutcome::invalid_from_message(error_msg));
            }
        };
        // 对YAML文件尝试解析，只检查语法正确性
        logging!(info, Type::Validate, "进行YAML语法检查");
        match serde_yaml_ng::from_str::<serde_yaml_ng::Value>(&content) {
            Ok(_) => {
                logging!(info, Type::Validate, "YAML语法检查通过");
                Ok(ValidationOutcome::Valid)
            }
            Err(err) => {
                let error_msg: String = format!("YAML syntax error: {err}").into();
                logging!(error, Type::Validate, "YAML语法错误: {}", error_msg);
                Ok(ValidationOutcome::invalid_from_message(error_msg))
            }
        }
    }

    /// 检查脚本文件可读性（Clash Mini 已将脚本增强收编为原生 Rust 卫兵，历史 `.js` 仅作可读性校验）
    async fn validate_script_file_outcome(path: &str) -> Result<ValidationOutcome> {
        match fs::read_to_string(path).await {
            Ok(_) => {
                logging!(
                    info,
                    Type::Validate,
                    "检测到历史脚本文件（JS 增强引擎已退休，仅保留兼容放行）: {}",
                    path
                );
                Ok(ValidationOutcome::Valid)
            }
            Err(err) => {
                let error_msg: String = format!("Failed to read script file: {err}").into();
                logging!(warn, Type::Validate, "脚本文件读取失败: {}", err);
                Ok(ValidationOutcome::invalid_from_message(error_msg))
            }
        }
    }

    /// 验证指定的配置文件
    pub async fn validate_config_file_outcome(
        config_path: &str,
        is_merge_file: Option<bool>,
    ) -> Result<ValidationOutcome> {
        // 检查程序是否正在退出，如果是则跳过验证
        if handle::Handle::global().is_exiting() {
            logging!(info, Type::Core, "应用正在退出，跳过验证");
            return Ok(ValidationOutcome::Skipped {
                reason: ValidationSkipReason::Exiting,
            });
        }

        // 检查文件是否存在
        if !std::path::Path::new(config_path).exists() {
            let error_msg: String = format!("File not found: {config_path}").into();
            return Ok(ValidationOutcome::invalid_from_message(error_msg));
        }

        // 如果是合并文件且不是强制验证，执行语法检查但不进行完整验证
        if is_merge_file.unwrap_or(false) {
            logging!(info, Type::Validate, "检测到Merge文件，仅进行语法检查: {}", config_path);
            return Self::validate_file_syntax_outcome(config_path).await;
        }

        let is_script = match Self::is_script_file(config_path).await {
            Ok(result) => result,
            Err(err) => {
                // 如果无法确定文件类型，尝试使用Clash内核验证
                logging!(warn, Type::Validate, "无法确定文件类型: {}, 错误: {}", config_path, err);
                return Self::validate_config_internal_outcome(config_path).await;
            }
        };

        if is_script {
            logging!(
                info,
                Type::Validate,
                "检测到脚本文件，使用JavaScript验证: {}",
                config_path
            );
            return Self::validate_script_file_outcome(config_path).await;
        }

        // 对YAML配置文件使用Clash内核验证
        logging!(info, Type::Validate, "使用Clash内核验证配置文件: {}", config_path);
        Self::validate_config_internal_outcome(config_path).await
    }

    /// 内部验证配置文件的实现
    // 子进程调用与多层退出态/错误码分支映射属同一校验入口
    #[allow(clippy::cognitive_complexity)]
    async fn validate_config_internal_outcome(config_path: &str) -> Result<ValidationOutcome> {
        // 检查程序是否正在退出，如果是则跳过验证
        if handle::Handle::global().is_exiting() {
            logging!(info, Type::Validate, "应用正在退出，跳过验证");
            return Ok(ValidationOutcome::Skipped {
                reason: ValidationSkipReason::Exiting,
            });
        }

        logging!(info, Type::Validate, "开始验证配置文件: {}", config_path);

        let clash_core = Config::verge().await.latest_arc().get_valid_clash_core();
        logging!(info, Type::Validate, "使用内核: {}", clash_core);

        let app_handle = handle::Handle::app_handle();
        let app_dir = dirs::app_home_dir()?;
        let app_dir_str = dirs::path_to_str(&app_dir)?;
        logging!(info, Type::Validate, "验证目录: {}", app_dir_str);

        // 使用子进程运行clash验证配置（与 Sidecar / Service 共用同一自定义热更内核校验选择器，BUG-319 / BUG-346；
        // TUN/服务模式下与 service.rs 对齐，强制使用内置内核以避免校验内核与运行内核分裂）
        let enable_tun_mode = Config::verge().await.latest_arc().enable_tun_mode.unwrap_or(false);
        let is_service_mode = matches!(
            *crate::core::manager::CoreManager::global().get_running_mode(),
            crate::core::manager::RunningMode::Service
        );
        let cores_dir = app_dir.join("cores");

        let command = if should_use_custom_hot_core(enable_tun_mode, is_service_mode)
            && let Some(custom_core_path) =
                crate::core::core_updater::CoreUpdater::resolve_usable_custom_core(&cores_dir)
        {
            app_handle
                .shell()
                .command(custom_core_path)
                .args(["-t", "-d", app_dir_str, "-f", config_path])
        } else {
            app_handle
                .shell()
                .sidecar(clash_core.as_str())?
                .args(["-t", "-d", app_dir_str, "-f", config_path])
        };
        // 【进程泄漏修复】不用 command.output()：其内部 spawn 后丢弃了子进程句柄，
        // tokio::time::timeout 超时只会取消等待，验证进程（mihomo -t）成孤儿常驻。
        // 改为手动 spawn + 事件收集循环，超时分支显式 kill 子进程，
        // 且已捕获的部分 stdout/stderr 可直接写入日志辅助定位卡点。
        let (mut rx, child) = command.spawn()?;

        let mut exit_code: Option<i32> = None;
        let mut stdout: Vec<u8> = Vec::new();
        let mut stderr: Vec<u8> = Vec::new();
        let mut timed_out = false;
        {
            let timeout = tokio::time::sleep(std::time::Duration::from_millis(VALIDATE_CONTROL_TIMEOUT_MS));
            tokio::pin!(timeout);
            loop {
                tokio::select! {
                    event = rx.recv() => {
                        match event {
                            Some(CommandEvent::Terminated(payload)) => {
                                exit_code = payload.code;
                            }
                            Some(CommandEvent::Stdout(line)) => {
                                stdout.extend_from_slice(&line);
                                stdout.push(b'\n');
                            }
                            Some(CommandEvent::Stderr(line)) => {
                                stderr.extend_from_slice(&line);
                                stderr.push(b'\n');
                            }
                            Some(CommandEvent::Error(_)) => {}
                            // 通道关闭 = 进程结束且输出读完
                            None => break,
                            _ => {}
                        }
                    }
                    _ = &mut timeout => {
                        timed_out = true;
                        break;
                    }
                }
            }
        }

        if timed_out {
            if let Err(e) = child.kill() {
                logging!(warn, Type::Validate, "超时后终止验证进程失败: {e}");
            }
            // kill 后继续把通道消费到关闭：把子进程被杀前后残余的 stdout/stderr 一并收集，
            // 使下面的摘要能包含「验证进程为什么卡住/被终止」的最后输出，而非只有 kill 前的部分。
            // Terminated 事件在此无需再取 code：超时分支已注定走 ProcessTerminated，exit_code 不参与判定。
            while let Some(event) = rx.recv().await {
                match event {
                    CommandEvent::Stdout(line) => {
                        stdout.extend_from_slice(&line);
                        stdout.push(b'\n');
                    }
                    CommandEvent::Stderr(line) => {
                        stderr.extend_from_slice(&line);
                        stderr.push(b'\n');
                    }
                    _ => {}
                }
            }
            logging!(
                error,
                Type::Validate,
                "验证进程执行超时 ({}s)，已终止验证进程。已捕获 stdout {} 字节 / stderr {} 字节；stderr 摘要: {:.512}",
                VALIDATE_CONTROL_TIMEOUT_MS / 1000,
                stdout.len(),
                stderr.len(),
                std::string::String::from_utf8_lossy(&stderr)
            );
            return Err(anyhow::anyhow!(
                "Validation process timed out after {} seconds",
                VALIDATE_CONTROL_TIMEOUT_MS / 1000
            ));
        }

        // 检查进程退出状态和错误输出
        let error_keywords = ["FATA", "fatal", "Parse config error", "level=fatal"];
        let has_error = exit_code != Some(0) || contains_any_keyword(&stderr, &error_keywords);

        logging!(info, Type::Validate, "-------- 验证结果 --------");

        if !stderr.is_empty() {
            logging!(info, Type::Validate, "stderr输出:\n{:?}", stderr);
        }

        if has_error {
            logging!(info, Type::Validate, "发现错误，开始处理错误信息");
            let error_msg: String = if !stdout.is_empty() {
                str::from_utf8(&stdout).unwrap_or_default().into()
            } else if !stderr.is_empty() {
                str::from_utf8(&stderr).unwrap_or_default().into()
            } else if let Some(code) = exit_code {
                format!("验证进程异常退出，退出码: {code}").into()
            } else {
                "验证进程被终止".into()
            };

            logging!(info, Type::Validate, "-------- 验证结束 --------");
            let outcome = if exit_code.is_none() {
                ValidationOutcome::invalid(ValidationErrorKind::ProcessTerminated, error_msg)
            } else {
                ValidationOutcome::invalid_from_message(error_msg)
            };
            Ok(outcome)
        } else {
            logging!(info, Type::Validate, "验证成功");
            logging!(info, Type::Validate, "-------- 验证结束 --------");
            Ok(ValidationOutcome::Valid)
        }
    }

    /// 验证运行时配置
    pub async fn validate_config_outcome(&self) -> Result<ValidationOutcome> {
        if !self.try_start() {
            logging!(info, Type::Validate, "验证已在进行中，跳过新的验证请求");
            return Ok(ValidationOutcome::Busy);
        }
        defer! {
            self.finish();
        }
        logging!(info, Type::Validate, "生成临时配置文件用于验证");

        let config_path = Config::generate_file(ConfigType::Check).await?;
        let config_path = dirs::path_to_str(&config_path)?;
        Self::validate_config_internal_outcome(config_path).await
    }
}

fn has_ext<P: AsRef<std::path::Path>>(path: P, ext: &str) -> bool {
    path.as_ref()
        .extension()
        .and_then(|s| s.to_str())
        .map(|s| s.eq_ignore_ascii_case(ext))
        .unwrap_or(false)
}

fn contains_any_keyword<'a>(buf: &'a [u8], keywords: &'a [&str]) -> bool {
    for &kw in keywords {
        let needle = kw.as_bytes();
        if needle.is_empty() {
            continue;
        }
        let mut i = 0;
        while i + needle.len() <= buf.len() {
            if &buf[i..i + needle.len()] == needle {
                return true;
            }
            i += 1;
        }
    }
    false
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ValidationNoticeTarget {
    Runtime,
    Merge,
    Script,
}

const fn notice_key(kind: ValidationErrorKind, target: ValidationNoticeTarget) -> &'static str {
    match kind {
        ValidationErrorKind::FileMissing => "config_validate::file_not_found",
        ValidationErrorKind::FileRead => match target {
            ValidationNoticeTarget::Script => "config_validate::script_error",
            _ => "config_validate::yaml_read_error",
        },
        ValidationErrorKind::YamlSyntax => match target {
            ValidationNoticeTarget::Merge => "config_validate::merge_syntax_error",
            ValidationNoticeTarget::Script => "config_validate::script_error",
            ValidationNoticeTarget::Runtime => "config_validate::yaml_syntax_error",
        },
        ValidationErrorKind::YamlMapping => match target {
            ValidationNoticeTarget::Merge => "config_validate::merge_mapping_error",
            ValidationNoticeTarget::Script => "config_validate::script_error",
            ValidationNoticeTarget::Runtime => "config_validate::yaml_mapping_error",
        },
        ValidationErrorKind::ProcessTerminated => "config_validate::process_terminated",
        ValidationErrorKind::CoreRejected | ValidationErrorKind::Timeout => "config_validate::error",
    }
}

pub fn handle_validation_notice(outcome: &ValidationOutcome, target: ValidationNoticeTarget, file_type: &str) {
    match outcome {
        ValidationOutcome::Invalid { kind, message } => {
            let status = notice_key(*kind, target);
            logging!(warn, Type::Config, "{} 验证失败: {}", file_type, message);
            handle::Handle::notice_message(status, message.to_owned());
        }
        ValidationOutcome::Busy => {
            // 并发竞争态，非真实配置错误：另一路 update_config_forced 正在持锁验证。
            // 只记日志，不弹 notice 避免误导用户为"任务失败"。
            logging!(warn, Type::Config, "{} 验证跳过（并发竞争）: {}", file_type, outcome);
        }
        ValidationOutcome::Skipped { .. } => {
            let message = outcome.to_string();
            logging!(warn, Type::Config, "{} 验证跳过: {}", file_type, message);
            handle::Handle::notice_message("config_validate::error", message);
        }
        ValidationOutcome::Valid => {}
    }
}

singleton!(CoreConfigValidator, CORECONFIGVALIDATOR);

/// TUN/服务模式下内核与安装包绑定，仅在非 TUN/非服务模式允许使用 `cores/` 热更新内核做配置校验。
const fn should_use_custom_hot_core(enable_tun_mode: bool, is_service_mode: bool) -> bool {
    !(enable_tun_mode || is_service_mode)
}

#[cfg(test)]
mod tests {
    use super::should_use_custom_hot_core;

    #[test]
    fn test_should_use_custom_hot_core_matches_service_policy() {
        assert!(should_use_custom_hot_core(false, false));
        assert!(!should_use_custom_hot_core(true, false));
        assert!(!should_use_custom_hot_core(false, true));
        assert!(!should_use_custom_hot_core(true, true));
    }
}
