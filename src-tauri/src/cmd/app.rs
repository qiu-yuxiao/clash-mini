use std::path::{Path, PathBuf};

use super::CmdResult;
use crate::cmd::StringifyErr as _;
use crate::core::autostart;
use smartstring::alias::String;

const ANTIVIRUS_GUIDE_FILENAME: &str = "轻量模式防误杀指南.txt";

fn collect_antivirus_guide_candidates(
    exe_dir: Option<&Path>,
    resources_dir: Option<&Path>,
    dev_workspace_dir: Option<&Path>,
) -> Vec<PathBuf> {
    let mut candidates = Vec::new();
    if let Some(dir) = exe_dir {
        candidates.push(dir.join(ANTIVIRUS_GUIDE_FILENAME));
        candidates.push(dir.join("resources").join(ANTIVIRUS_GUIDE_FILENAME));
    }
    if let Some(dir) = resources_dir {
        let candidate = dir.join(ANTIVIRUS_GUIDE_FILENAME);
        if !candidates.contains(&candidate) {
            candidates.push(candidate);
        }
    }
    if let Some(dir) = dev_workspace_dir {
        let candidate = dir.join(ANTIVIRUS_GUIDE_FILENAME);
        if !candidates.contains(&candidate) {
            candidates.push(candidate);
        }
    }
    candidates
}

fn select_existing_guide_path<I>(candidates: I) -> Option<PathBuf>
where
    I: IntoIterator<Item = PathBuf>,
{
    candidates.into_iter().find(|path| path.is_file())
}

fn resolve_antivirus_guide_path() -> Option<PathBuf> {
    let exe_path = tauri::utils::platform::current_exe().ok();
    let exe_dir = exe_path.as_deref().and_then(Path::parent);
    let resources_dir = crate::utils::dirs::app_resources_dir().ok();
    #[cfg(debug_assertions)]
    let dev_workspace_dir = Path::new(env!("CARGO_MANIFEST_DIR")).parent();
    #[cfg(not(debug_assertions))]
    let dev_workspace_dir: Option<&Path> = None;

    let candidates = collect_antivirus_guide_candidates(exe_dir, resources_dir.as_deref(), dev_workspace_dir);
    select_existing_guide_path(candidates)
}

/// 在系统文件管理器中打开并高亮选中指定文件或目录（限定在应用数据/日志/资源目录内，P3-8）
fn normalize_scope_path(path: &Path) -> std::result::Result<PathBuf, std::string::String> {
    if let Ok(canon) = dunce::canonicalize(path) {
        return Ok(canon);
    }
    if let Some(parent) = path.parent()
        && let Some(name) = path.file_name()
        && let Ok(canon_parent) = dunce::canonicalize(parent)
    {
        return Ok(canon_parent.join(name));
    }
    Err(format!("路径不存在或无法解析: {}", path.display()))
}

fn validate_show_in_folder_target(
    target: &Path,
    allowed_roots: &[PathBuf],
) -> std::result::Result<PathBuf, std::string::String> {
    let normalized_target = normalize_scope_path(target)?;
    for root in allowed_roots {
        if let Ok(normalized_root) = dunce::canonicalize(root)
            && normalized_target.starts_with(&normalized_root)
        {
            return Ok(normalized_target);
        }
    }
    Err(format!("拒绝在应用允许目录之外打开路径: {}", target.display()))
}

#[tauri::command]
pub async fn show_in_folder(path: std::path::PathBuf) -> CmdResult<()> {
    let mut allowed_roots = Vec::new();
    if let Ok(dir) = crate::utils::dirs::app_home_dir() {
        allowed_roots.push(dir);
    }
    if let Ok(dir) = crate::utils::dirs::app_logs_dir() {
        allowed_roots.push(dir);
    }
    if let Ok(dir) = crate::utils::dirs::app_resources_dir() {
        allowed_roots.push(dir);
    }
    let validated_path = validate_show_in_folder_target(&path, &allowed_roots).map_err(String::from)?;
    tauri::async_runtime::spawn_blocking(move || crate::utils::help::show_in_folder(&validated_path).stringify_err())
        .await
        .map_err(|e| format!("后台任务执行失败: {e}"))?
}

/// 用系统默认文本查看器直接打开随包附带的《轻量模式防误杀指南.txt》（BUG-398）
#[tauri::command]
pub async fn open_antivirus_guide() -> CmdResult<()> {
    tauri::async_runtime::spawn_blocking(move || {
        let guide_path = resolve_antivirus_guide_path()
            .ok_or_else(|| format!("未找到《{ANTIVIRUS_GUIDE_FILENAME}》，请检查安装目录是否完整"))?;
        open::that(&guide_path).stringify_err()
    })
    .await
    .map_err(|e| format!("后台任务执行失败: {e}"))?
}

/// 打开网页链接（仅允许 http/https 协议）
#[tauri::command]
pub async fn open_web_url(url: String) -> CmdResult<()> {
    let parsed = url::Url::parse(&url).map_err(|_| "invalid URL")?;
    let scheme = parsed.scheme();
    if scheme != "http" && scheme != "https" {
        return Err("only http/https URLs are allowed".into());
    }
    tauri::async_runtime::spawn_blocking(move || open::that(url.as_str()).stringify_err())
        .await
        .map_err(|e| format!("后台任务执行失败: {e}"))?
}

/// 获取当前自启动状态
#[tauri::command]
pub async fn get_auto_launch_status() -> CmdResult<bool> {
    tauri::async_runtime::spawn_blocking(move || autostart::get_launch_status().stringify_err())
        .await
        .map_err(|e| format!("后台任务执行失败: {e}"))?
}

/// 开始原生 Win32 指针窗口缩放会话（BUG-386）
#[tauri::command]
pub fn begin_window_resize(direction: crate::utils::resolve::window::ResizeDirection, seq: u64) -> CmdResult<()> {
    crate::utils::resolve::window::begin_native_window_resize(direction, seq).map_err(Into::into)
}

/// 根据当前全局硬件光标步进一次原生 Win32 原子缩放（BUG-386）
#[tauri::command]
pub fn step_window_resize(seq: u64) -> CmdResult<bool> {
    crate::utils::resolve::window::step_native_window_resize(seq).map_err(Into::into)
}

/// 结束原生 Win32 指针窗口缩放会话并返回权威客户区物理尺寸快照（BUG-386）
#[tauri::command]
pub async fn end_window_resize(seq: u64) -> CmdResult<Option<crate::utils::resolve::window::WindowResizeSnapshot>> {
    crate::utils::resolve::window::end_native_window_resize(seq)
        .await
        .map_err(Into::into)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn antivirus_guide_resolution_prefers_exe_root_then_resources() {
        let base = std::env::temp_dir().join(format!(
            "clash_mini_guide_test_{}_{}",
            std::process::id(),
            chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0)
        ));
        let exe_dir = base.join("install");
        let resources_dir = exe_dir.join("resources");
        let dev_dir = base.join("workspace");
        assert!(fs::create_dir_all(&resources_dir).is_ok());
        assert!(fs::create_dir_all(&dev_dir).is_ok());

        let root_file = exe_dir.join(ANTIVIRUS_GUIDE_FILENAME);
        let res_file = resources_dir.join(ANTIVIRUS_GUIDE_FILENAME);
        let dev_file = dev_dir.join(ANTIVIRUS_GUIDE_FILENAME);

        let empty = collect_antivirus_guide_candidates(Some(&exe_dir), Some(&resources_dir), Some(&dev_dir));
        assert_eq!(select_existing_guide_path(empty), None);

        assert!(fs::write(&dev_file, b"dev").is_ok());
        let with_dev = collect_antivirus_guide_candidates(Some(&exe_dir), Some(&resources_dir), Some(&dev_dir));
        assert_eq!(select_existing_guide_path(with_dev), Some(dev_file));

        assert!(fs::write(&res_file, b"res").is_ok());
        let with_res = collect_antivirus_guide_candidates(Some(&exe_dir), Some(&resources_dir), Some(&dev_dir));
        assert_eq!(with_res.len(), 3);
        assert_eq!(select_existing_guide_path(with_res), Some(res_file));

        assert!(fs::write(&root_file, b"root").is_ok());
        let with_root = collect_antivirus_guide_candidates(Some(&exe_dir), Some(&resources_dir), Some(&dev_dir));
        assert_eq!(select_existing_guide_path(with_root), Some(root_file));

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn bundled_antivirus_guide_contains_all_verified_whitelist_files() {
        let workspace_root = Path::new(env!("CARGO_MANIFEST_DIR")).parent();
        let guide = workspace_root.map(|d| d.join(ANTIVIRUS_GUIDE_FILENAME));
        assert!(matches!(&guide, Some(p) if p.is_file()));
        if let Some(path) = guide {
            let content = fs::read_to_string(path).unwrap_or_default();
            assert!(content.contains("whiteinternal.ini"));
            assert!(content.contains("useroptm2.ini"));
            assert!(content.contains("useroptm_game2.ini"));
            assert!(content.contains("[clash-mini.exe]"));
            assert!(content.contains("[clash mini_0]"));
            assert!(content.contains("[mini-mihomo.exe]"));
        }
    }

    #[test]
    fn show_in_folder_scope_allows_app_dir_and_rejects_external_or_traversal() {
        let base = std::env::temp_dir().join(format!(
            "clash_mini_scope_test_{}_{}",
            std::process::id(),
            chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0)
        ));
        let app_dir = base.join("app_home");
        let diag_dir = app_dir.join("diagnostics");
        let outside_dir = base.join("outside");
        assert!(fs::create_dir_all(&diag_dir).is_ok());
        assert!(fs::create_dir_all(&outside_dir).is_ok());

        let diag_zip = diag_dir.join("bundle.zip");
        let outside_file = outside_dir.join("secret.txt");
        assert!(fs::write(&diag_zip, b"ok").is_ok());
        assert!(fs::write(&outside_file, b"nope").is_ok());

        let allowed = vec![app_dir];
        let resolved_res = validate_show_in_folder_target(&diag_zip, &allowed);
        assert!(resolved_res.is_ok());
        assert!(validate_show_in_folder_target(&diag_dir, &allowed).is_ok());
        #[cfg(windows)]
        if let Ok(resolved_zip) = resolved_res {
            assert!(
                !resolved_zip.to_string_lossy().starts_with(r"\\?\"),
                "explorer /select 不接受 verbatim \\\\?\\ 前缀: {}",
                resolved_zip.display()
            );
        }
        assert!(validate_show_in_folder_target(&outside_file, &allowed).is_err());

        let traversal = diag_dir.join("..").join("..").join("outside").join("secret.txt");
        assert!(validate_show_in_folder_target(&traversal, &allowed).is_err());

        let _ = fs::remove_dir_all(&base);
    }
}
