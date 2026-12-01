use crate::utils::window_manager::WindowManager;
use clash_verge_logging::{Type, logging};
use serde_json::json;
use smartstring::alias::String;

use tauri::{Emitter as _, Manager as _};

#[derive(Debug)]
pub enum FrontendEvent<'a> {
    RefreshClash,
    RefreshVerge,
    RefreshProxies,
    NoticeMessage {
        status: &'a str,
        message: String,
    },
    ProfileChanged {
        current_profile_id: &'a String,
    },
    TimerUpdated {
        profile_index: &'a String,
    },
    ProfileUpdateStarted {
        uid: &'a String,
    },
    ProfileUpdateCompleted {
        uid: &'a String,
    },
    DelayResults {
        group: String,
        results: Vec<(String, u32)>,
        from_probe: bool,
    },
}

#[derive(Debug)]
pub struct NotificationSystem {}

impl NotificationSystem {
    fn serialize_event(event: FrontendEvent) -> (&'static str, Result<serde_json::Value, serde_json::Error>) {
        match event {
            FrontendEvent::RefreshClash => ("verge://refresh-clash-config", Ok(json!("yes"))),
            FrontendEvent::RefreshVerge => ("verge://refresh-verge-config", Ok(json!("yes"))),
            FrontendEvent::RefreshProxies => ("verge://refresh-proxy-config", Ok(json!("yes"))),
            FrontendEvent::NoticeMessage { status, message } => {
                ("verge://notice-message", serde_json::to_value((status, message)))
            }
            FrontendEvent::ProfileChanged { current_profile_id } => ("profile-changed", Ok(json!(current_profile_id))),
            FrontendEvent::TimerUpdated { profile_index } => ("verge://timer-updated", Ok(json!(profile_index))),
            FrontendEvent::ProfileUpdateStarted { uid } => ("profile-update-started", Ok(json!({ "uid": uid }))),
            FrontendEvent::ProfileUpdateCompleted { uid } => ("profile-update-completed", Ok(json!({ "uid": uid }))),
            FrontendEvent::DelayResults {
                group,
                results,
                from_probe,
            } => {
                let data = json!({
                    "group": group,
                    "results": results,
                    "fromProbe": from_probe,
                });
                ("verge://backend-delay-results", Ok(data))
            }
        }
    }

    pub(crate) fn send_event(event: FrontendEvent) {
        // 🛡️ 防线一：轻量模式或主窗口尚未完成主线程初始化时直接过滤（BUG-394），
        // 绝不对未就绪/已销毁的 Webview 窗口调用 window.emit 导致无效阻塞
        if crate::module::lightweight::is_in_lightweight_mode() || !WindowManager::is_main_window_ready() {
            return;
        }

        let (event_name, Ok(payload)) = Self::serialize_event(event) else {
            return;
        };

        // 🛡️ 防线二（BUG-428）：所有后端向前端派发的事件统一投递到 UI 主线程调用 window.emit，
        // 主线程内部走内联派发且天然与 WindowEvent 串行，杜绝后台线程持 webviews_lock 与主线程形成 AB-BA 死锁。
        let app_handle = crate::core::handle::Handle::app_handle();
        let app_handle_for_emit = app_handle.clone();
        if let Err(e) = app_handle.run_on_main_thread(move || {
            if crate::module::lightweight::is_in_lightweight_mode() || !WindowManager::is_main_window_ready() {
                return;
            }
            let Some(window) = app_handle_for_emit.get_webview_window(crate::MAIN_WINDOW_LABEL) else {
                return;
            };
            if let Err(err) = window.emit(event_name, payload) {
                logging!(warn, Type::Frontend, "Event emit failed: {}", err);
            }
        }) {
            logging!(
                debug,
                Type::Frontend,
                "Schedule frontend event {} to main thread failed: {}",
                event_name,
                e
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn release_manifest_gates_devtools_plugin_behind_tauri_dev() {
        let cargo_toml = include_str!("../../Cargo.toml");
        let default_line = cargo_toml
            .lines()
            .find(|line| line.trim_start().starts_with("default ="))
            .unwrap_or("");
        assert!(!default_line.contains("tauri-dev"));
        assert!(!default_line.contains("tracing"));

        assert!(
            cargo_toml.lines().any(|line| {
                let trimmed = line.trim();
                trimmed.starts_with("tauri-dev") && trimmed.contains("dep:tauri-plugin-devtools")
            }),
            "tauri-dev feature must gate dep:tauri-plugin-devtools"
        );
        assert!(
            cargo_toml.lines().any(|line| {
                let trimmed = line.trim();
                trimmed.starts_with("tauri-plugin-devtools") && trimmed.contains("optional = true")
            }),
            "tauri-plugin-devtools must remain optional = true so Release builds never enable tauri/tracing"
        );
    }

    #[test]
    fn serialize_event_maps_known_variants() {
        let (name, res) = NotificationSystem::serialize_event(FrontendEvent::RefreshClash);
        assert_eq!(name, "verge://refresh-clash-config");
        assert_eq!(res.ok(), Some(json!("yes")));

        let profile_id = String::from("p1");
        let (name, res) = NotificationSystem::serialize_event(FrontendEvent::ProfileChanged {
            current_profile_id: &profile_id,
        });
        assert_eq!(name, "profile-changed");
        assert_eq!(res.ok(), Some(json!("p1")));
    }
}
