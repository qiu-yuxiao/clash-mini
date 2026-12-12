use super::{CmdResult, StringifyErr as _};
use crate::core::core_updater::{CoreUpdater, GithubRelease};

#[tauri::command]
pub async fn check_core_update() -> CmdResult<GithubRelease> {
    CoreUpdater::check_latest_release().await.stringify_err()
}

#[tauri::command]
pub async fn start_core_upgrade(expected_tag: Option<String>, app_handle: tauri::AppHandle) -> CmdResult {
    CoreUpdater::ensure_hot_upgrade_allowed_now().await.stringify_err()?;
    tauri::async_runtime::spawn(async move {
        match CoreUpdater::resolve_verified_release_for_upgrade(expected_tag.as_deref()).await {
            Ok(release) => {
                if let Err(e) = CoreUpdater::upgrade_core(app_handle.clone(), release).await {
                    clash_verge_logging::logging!(
                        error,
                        clash_verge_logging::Type::System,
                        "Core upgrade failed: {}",
                        e
                    );
                }
            }
            Err(e) => {
                clash_verge_logging::logging!(
                    error,
                    clash_verge_logging::Type::System,
                    "Core upgrade verification failed: {}",
                    e
                );
                CoreUpdater::emit_upgrade_error(&app_handle, &format!("升级校验失败: {e}"));
            }
        }
    });
    Ok(())
}
