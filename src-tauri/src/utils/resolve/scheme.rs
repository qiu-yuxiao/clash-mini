use anyhow::Result;
use percent_encoding::percent_decode_str;
use smartstring::alias::String;
use tauri::Url;

use crate::{
    config::{Config, PrfItem, profiles},
    core::{CoreManager, handle, tray::Tray},
    utils::{
        help,
        window_manager::{WindowManager, WindowState},
    },
};
use clash_verge_logging::{Type, logging};

pub fn is_supported_scheme_url(arg: &str) -> bool {
    let lower = arg.trim().to_ascii_lowercase();
    lower.starts_with("clash:") || lower.starts_with("clash-mini:") || lower.starts_with("clash-verge:")
}

/// 从粘贴的 `clash://` / `clash-mini://` / `clash-verge://` 深链中拆解内嵌订阅地址与可选配置名。
pub(crate) fn parse_scheme_subscription_url(raw: &str) -> Option<(std::string::String, Option<String>)> {
    let link_parsed = Url::parse(raw.trim()).ok()?;
    extract_subscription_info(&link_parsed)
}

pub fn collect_startup_deep_links<I, S, P, Q>(env_args: I, plugin_urls: P) -> Vec<std::string::String>
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
    P: IntoIterator<Item = Q>,
    Q: AsRef<str>,
{
    let mut seen = std::collections::HashSet::new();
    let mut collected = Vec::new();

    for candidate in env_args
        .into_iter()
        .skip(1)
        .map(|s| s.as_ref().to_owned())
        .chain(plugin_urls.into_iter().map(|s| s.as_ref().to_owned()))
    {
        let trimmed = candidate.trim();
        if !is_supported_scheme_url(trimmed) {
            continue;
        }
        let canonical_key = Url::parse(trimmed)
            .map(|u| u.as_str().to_string())
            .unwrap_or_else(|_| trimmed.to_ascii_lowercase());
        if seen.insert(canonical_key) {
            collected.push(trimmed.to_string());
        }
    }

    collected
}

fn is_main_window_visible_to_user() -> bool {
    if crate::module::lightweight::is_in_lightweight_mode() || !WindowManager::is_main_window_ready() {
        return false;
    }
    matches!(
        WindowManager::get_main_window_state(),
        WindowState::VisibleFocused | WindowState::VisibleUnfocused
    )
}

fn host_from_subscription_url(url: &str) -> std::string::String {
    Url::parse(url)
        .ok()
        .and_then(|u| u.host_str().map(str::to_owned))
        .filter(|h| !h.is_empty())
        .unwrap_or_else(|| "unknown".to_string())
}

fn format_scheme_confirm_texts(
    language: Option<&str>,
    host: &str,
    masked_url: &str,
    name: Option<&str>,
    will_activate: bool,
) -> (std::string::String, std::string::String) {
    let lang = language.unwrap_or("en").trim();
    let name_line_zh = name
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|n| format!("名称：{n}\n"))
        .unwrap_or_default();
    let name_line_en = name
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|n| format!("Name: {n}\n"))
        .unwrap_or_default();

    match lang {
        "zh" => {
            let action = if will_activate {
                "将下载、导入并立即激活此订阅作为当前代理配置。"
            } else {
                "将下载并追加保存此订阅（不会切换您当前的代理配置）。"
            };
            (
                "Clash Mini - 确认导入订阅".to_string(),
                format!(
                    "检测到外部链接请求导入订阅：\n\n来源域名：{host}\n{name_line_zh}订阅地址：{masked_url}\n\n执行动作：{action}\n\n请确认您信任此来源后再继续导入。"
                ),
            )
        }
        "zhtw" => {
            let action = if will_activate {
                "將下載、匯入並立即啟用此訂閱作為目前代理設定。"
            } else {
                "將下載並追加儲存此訂閱（不會切換您目前的代理設定）。"
            };
            (
                "Clash Mini - 確認匯入訂閱".to_string(),
                format!(
                    "偵測到外部連結請求匯入訂閱：\n\n來源網域：{host}\n{name_line_zh}訂閱位址：{masked_url}\n\n執行動作：{action}\n\n請確認您信任此來源後再繼續匯入。"
                ),
            )
        }
        "jp" => {
            let action = if will_activate {
                "このサブスクリプションをダウンロード・インポートし、直ちに有効化します。"
            } else {
                "このサブスクリプションをダウンロードして追加保存します（現在の設定は切り替えません）。"
            };
            (
                "Clash Mini - サブスクリプションのインポート確認".to_string(),
                format!(
                    "外部リンクからサブスクリプションのインポート要求を受信しました：\n\nドメイン：{host}\n{name_line_en}URL：{masked_url}\n\n動作：{action}\n\n信頼できる送信元であることを確認してください。"
                ),
            )
        }
        "ko" => {
            let action = if will_activate {
                "이 구독을 다운로드 및 가져온 후 즉시 활성화합니다."
            } else {
                "이 구독을 다운로드하여 목록에 추가합니다(현재 프로필은 변경하지 않음)."
            };
            (
                "Clash Mini - 구독 가져오기 확인".to_string(),
                format!(
                    "외부 링크를 통해 구독 가져오기가 요청되었습니다:\n\n도메인: {host}\n{name_line_en}URL: {masked_url}\n\n동작: {action}\n\n신뢰할 수 있는 출처인지 확인한 후 진행하세요."
                ),
            )
        }
        "ru" => {
            let action = if will_activate {
                "Подписка будет загружена, импортирована и сразу активирована."
            } else {
                "Подписка будет загружена и добавлена без смены текущего профиля."
            };
            (
                "Clash Mini — Подтверждение импорта подписки".to_string(),
                format!(
                    "Получен запрос на импорт подписки по внешней ссылке:\n\nДомен: {host}\n{name_line_en}URL: {masked_url}\n\nДействие: {action}\n\nПродолжайте только если доверяете источнику."
                ),
            )
        }
        "de" => {
            let action = if will_activate {
                "Dieses Abonnement wird heruntergeladen, importiert und sofort aktiviert."
            } else {
                "Dieses Abonnement wird heruntergeladen und hinzugefügt, ohne das aktive Profil zu wechseln."
            };
            (
                "Clash Mini – Abonnement-Import bestätigen".to_string(),
                format!(
                    "Externer Link fordert den Import eines Abonnements an:\n\nDomain: {host}\n{name_line_en}URL: {masked_url}\n\nAktion: {action}\n\nNur fortfahren, wenn Sie dieser Quelle vertrauen."
                ),
            )
        }
        "es" => {
            let action = if will_activate {
                "Se descargará, importará y activará esta suscripción de inmediato."
            } else {
                "Se descargará y añadirá esta suscripción sin cambiar el perfil activo."
            };
            (
                "Clash Mini - Confirmar importación de suscripción".to_string(),
                format!(
                    "Un enlace externo solicitó importar una suscripción:\n\nDominio: {host}\n{name_line_en}URL: {masked_url}\n\nAcción: {action}\n\nContinúe solo si confía en esta fuente."
                ),
            )
        }
        "tr" => {
            let action = if will_activate {
                "Bu abonelik indirilecek, içe aktarılacak ve hemen etkinleştirilecek."
            } else {
                "Bu abonelik indirilecek ve mevcut profil değiştirilmeden eklenecek."
            };
            (
                "Clash Mini - Abonelik İçe Aktarma Onayı".to_string(),
                format!(
                    "Harici bir bağlantı abonelik içe aktarmak istiyor:\n\nAlan adı: {host}\n{name_line_en}URL: {masked_url}\n\nİşlem: {action}\n\nYalnızca kaynağa güveniyorsanız devam edin."
                ),
            )
        }
        "id" => {
            let action = if will_activate {
                "Langganan ini akan diunduh, diimpor, dan langsung diaktifkan."
            } else {
                "Langganan ini akan diunduh dan ditambahkan tanpa mengganti profil aktif."
            };
            (
                "Clash Mini - Konfirmasi Impor Langganan".to_string(),
                format!(
                    "Tautan eksternal meminta impor langganan:\n\nDomain: {host}\n{name_line_en}URL: {masked_url}\n\nTindakan: {action}\n\nLanjutkan hanya jika Anda memercayai sumber ini."
                ),
            )
        }
        "ar" => {
            let action = if will_activate {
                "سيتم تنزيل هذا الاشتراك واستيراده وتفعيله فورًا."
            } else {
                "سيتم تنزيل هذا الاشتراك وإضافته دون تبديل الملف الشخصي الحالي."
            };
            (
                "Clash Mini - تأكيد استيراد الاشتراك".to_string(),
                format!(
                    "طلب رابط خارجي استيراد اشتراك:\n\nالنطاق: {host}\n{name_line_en}الرابط: {masked_url}\n\nالإجراء: {action}\n\nتابع فقط إذا كنت تثق بهذا المصدر."
                ),
            )
        }
        "fa" => {
            let action = if will_activate {
                "این اشتراک دانلود، وارد و بلافاصله فعال خواهد شد."
            } else {
                "این اشتراک بدون تغییر پروفایل فعلی دانلود و اضافه خواهد شد."
            };
            (
                "Clash Mini - تایید وارد کردن اشتراک".to_string(),
                format!(
                    "یک پیوند خارجی درخواست وارد کردن اشتراک دارد:\n\nدامنه: {host}\n{name_line_en}نشانی: {masked_url}\n\nعملیات: {action}\n\nفقط در صورت اعتماد به این منبع ادامه دهید."
                ),
            )
        }
        "tt" => {
            let action = if will_activate {
                "Бу язылу йөкләнәчәк, импортланачак һәм шунда ук активлаштырылачак."
            } else {
                "Бу язылу агымдагы профильне алыштырмыйча йөкләнәчәк һәм өстәләчәк."
            };
            (
                "Clash Mini - Язылуны импортлауны раслау".to_string(),
                format!(
                    "Тышкы сылтама язылуны импортларга сорады:\n\nДомен: {host}\n{name_line_en}URL: {masked_url}\n\nГамәл: {action}\n\nБу чыганакка ышансагыз гына дәвам итегез."
                ),
            )
        }
        _ => {
            let action = if will_activate {
                "This will download, import, and immediately activate this subscription."
            } else {
                "This will download and append this subscription without switching your active profile."
            };
            (
                "Clash Mini - Confirm Subscription Import".to_string(),
                format!(
                    "An external link requested to import a subscription:\n\nDomain: {host}\n{name_line_en}URL: {masked_url}\n\nAction: {action}\n\nOnly continue if you trust this source."
                ),
            )
        }
    }
}

#[cfg(windows)]
fn confirm_scheme_import_dialog(title: &str, message: &str) -> bool {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt as _;
    unsafe extern "system" {
        fn MessageBoxW(hwnd: *mut std::ffi::c_void, lpText: *const u16, lpCaption: *const u16, uType: u32) -> i32;
    }
    const MB_YESNO: u32 = 0x0000_0004;
    const MB_ICONQUESTION: u32 = 0x0000_0020;
    const MB_DEFBUTTON2: u32 = 0x0000_0100;
    const MB_SETFOREGROUND: u32 = 0x0001_0000;
    const MB_TOPMOST: u32 = 0x0004_0000;
    const IDYES: i32 = 6;

    let wide_message: Vec<u16> = OsStr::new(message).encode_wide().chain(Some(0)).collect();
    let wide_title: Vec<u16> = OsStr::new(title).encode_wide().chain(Some(0)).collect();
    let ret = unsafe {
        MessageBoxW(
            std::ptr::null_mut(),
            wide_message.as_ptr(),
            wide_title.as_ptr(),
            MB_YESNO | MB_ICONQUESTION | MB_DEFBUTTON2 | MB_SETFOREGROUND | MB_TOPMOST,
        )
    };
    ret == IDYES
}

#[cfg(not(windows))]
fn confirm_scheme_import_dialog(_title: &str, _message: &str) -> bool {
    false
}

static SCHEME_CONFIRM_IN_FLIGHT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub(super) async fn resolve_scheme(param: &str) -> Result<()> {
    let param_str = if param.starts_with("[") && param.len() > 4 {
        param
            .get(2..param.len() - 2)
            .ok_or_else(|| anyhow::anyhow!("Invalid string slice boundaries"))?
    } else {
        param
    };
    let masked_deep_link = help::mask_url(param_str);

    logging!(info, Type::Config, "received deep link: {masked_deep_link}");

    let link_parsed = Url::parse(param_str)
        .map_err(|e| anyhow::anyhow!("failed to parse deep link: {e:?}, param: {masked_deep_link}"))?;

    let Some((url, name)) = extract_subscription_info(&link_parsed) else {
        logging!(
            warn,
            Type::Config,
            "missing url parameter in deep link: {masked_deep_link}"
        );
        return Ok(());
    };

    let url_lower = url.trim().to_ascii_lowercase();
    if !url_lower.starts_with("http://") && !url_lower.starts_with("https://") {
        logging!(
            warn,
            Type::Config,
            "deep link subscription url must use http(s): {}",
            help::mask_url(&url)
        );
        return Ok(());
    }

    let had_current_profile = {
        let profiles = Config::profiles().await;
        profiles.latest_arc().current.is_some()
    };
    let language = Config::verge().await.latest_arc().language.clone();
    let host = host_from_subscription_url(&url);
    let masked_url = help::mask_url(&url);
    let (title, body) = format_scheme_confirm_texts(
        language.as_deref(),
        &host,
        &masked_url,
        name.as_deref(),
        !had_current_profile,
    );

    if SCHEME_CONFIRM_IN_FLIGHT
        .compare_exchange(
            false,
            true,
            std::sync::atomic::Ordering::AcqRel,
            std::sync::atomic::Ordering::Acquire,
        )
        .is_err()
    {
        logging!(
            warn,
            Type::Config,
            "已有深链订阅导入确认框正在等待用户响应，跳过并发弹窗请求: {masked_url}"
        );
        return Ok(());
    }
    scopeguard::defer! {
        SCHEME_CONFIRM_IN_FLIGHT.store(false, std::sync::atomic::Ordering::Release);
    }

    let confirmed = tokio::task::spawn_blocking(move || confirm_scheme_import_dialog(&title, &body))
        .await
        .unwrap_or(false);
    if !confirmed {
        logging!(info, Type::Config, "用户取消了深链订阅导入: {masked_url}");
        return Ok(());
    }

    import_subscription(&url, name.as_ref()).await;
    Ok(())
}

fn extract_subscription_info(link_parsed: &Url) -> Option<(std::string::String, Option<String>)> {
    if !matches!(link_parsed.scheme(), "clash" | "clash-verge" | "clash-mini") {
        return None;
    }

    let name = link_parsed
        .query_pairs()
        .find(|(key, _)| key == "name")
        .map(|(_, value)| value.into_owned().into());
    let url = extract_subscription_url(link_parsed)?;
    Some((url, name))
}

fn extract_subscription_url(link_parsed: &Url) -> Option<std::string::String> {
    let query = link_parsed.query()?;
    let prefix = "url=";
    let pos = query
        .find("&url=")
        .map(|i| i + 1)
        .or_else(|| query.starts_with(prefix).then_some(0))?;
    let after_prefix = query[pos + prefix.len()..].trim();
    if after_prefix.is_empty() {
        return None;
    }

    // 标准百分号编码订阅链接或不含内嵌 `?` 的直白链接，直接使用标准 query_pairs 提取，
    // 避免把后续 `&name=...` 等扩展参数误拼入订阅 URL（BUG-323）。
    let lower = after_prefix.to_ascii_lowercase();
    let is_unencoded_nested_query = (lower.starts_with("http://") || lower.starts_with("https://"))
        && after_prefix.split('&').next().is_some_and(|first| first.contains('?'));

    if !is_unencoded_nested_query && let Some((_, val)) = link_parsed.query_pairs().find(|(k, _)| k == "url") {
        let trimmed = val.trim();
        if !trimmed.is_empty() {
            return Some(decode_subscription_url(trimmed));
        }
    }

    // 兼容未对内嵌 URL 进行百分号编码的非标链接（如 url=https://a.com/sub?token=1&flag=clash&name=MySub），
    // 剥离已知的外层 deep-link 尾部参数（&name= / &silent=）。
    let mut raw_url = after_prefix;
    for marker in ["&name=", "&silent="] {
        if let Some(idx) = raw_url.find(marker) {
            raw_url = &raw_url[..idx];
        }
    }
    Some(decode_subscription_url(raw_url.trim()))
}

fn decode_subscription_url(raw_url: &str) -> std::string::String {
    // Avoid double-decoding nested subscription URLs; decode only when needed.
    if Url::parse(raw_url).is_ok() {
        return raw_url.to_string();
    }

    let mut candidate = raw_url.to_string();
    for _ in 0..2 {
        let next = percent_decode_str(&candidate).decode_utf8_lossy().to_string();
        if next == candidate {
            break;
        }
        candidate = next;
        if Url::parse(&candidate).is_ok() {
            break;
        }
    }
    candidate
}

async fn import_subscription(url: &str, name: Option<&String>) {
    let had_current_profile = {
        let profiles = Config::profiles().await;
        profiles.latest_arc().current.is_some()
    };

    let Some(mut item) = fetch_profile_item(url, name).await else {
        return;
    };

    let uid = item.uid.clone().unwrap_or_default();
    let display_name = item
        .name
        .as_deref()
        .or_else(|| name.map(String::as_str))
        .filter(|s| !s.trim().is_empty())
        .map(str::to_owned);

    if let Err(e) = profiles::profiles_append_and_save_item_safe(&mut item).await {
        logging!(error, Type::Config, "failed to import subscription url: {:?}", e);
        let err_msg = e.to_string();
        handle::Handle::notice_message("import_sub_url::error", err_msg.clone());
        if !is_main_window_visible_to_user() {
            Tray::global().notify_scheme_import_error(&err_msg).await;
        }
        return;
    }

    logging!(
        info,
        Type::Config,
        "deep link subscription imported: uid={}, name={:?}",
        uid,
        display_name
    );
    handle::Handle::notice_message(
        "import_sub_url::ok",
        "", // 空 msg 传入，我们不希望导致 后端-前端-后端 死循环，这里只做提醒。
    );
    if !is_main_window_visible_to_user() {
        Tray::global()
            .notify_scheme_import_success(display_name.as_deref())
            .await;
    }

    post_import_updates(&uid, had_current_profile).await;
}

async fn fetch_profile_item(url: &str, name: Option<&String>) -> Option<PrfItem> {
    match PrfItem::from_url_with_ssrf_policy(url, name, None, None, crate::utils::network::SsrfPolicy::Strict).await {
        Ok(item) => Some(item),
        Err(e) => {
            logging!(error, Type::Config, "failed to parse profile from url: {:?}", e);
            let err_msg = e.to_string();
            handle::Handle::notice_message("import_sub_url::error", err_msg.clone());
            if !is_main_window_visible_to_user() {
                Tray::global().notify_scheme_import_error(&err_msg).await;
            }
            None
        }
    }
}

async fn post_import_updates(uid: &String, had_current_profile: bool) {
    handle::Handle::refresh_verge();
    handle::Handle::notify_profile_changed(uid);

    let should_update_core = if uid.is_empty() || had_current_profile {
        false
    } else {
        let profiles = Config::profiles().await;
        profiles.latest_arc().is_current_profile_index(uid)
    };

    if should_update_core {
        refresh_core_config().await;
    }
}

async fn refresh_core_config() {
    logging!(
        info,
        Type::Config,
        "Deep link import set current profile; refreshing core config"
    );
    match CoreManager::global().update_config_forced().await {
        Ok(outcome) if outcome.is_valid() => handle::Handle::refresh_clash(),
        Ok(outcome) => {
            let message = outcome.to_string();
            logging!(warn, Type::Config, "Apply config failed: {}", message);
            handle::Handle::notice_message("config_validate::error", message.clone());
            if !is_main_window_visible_to_user() {
                Tray::global().notify_scheme_import_error(&message).await;
            }
        }
        Err(err) => {
            let message = format!("{err}");
            logging!(error, Type::Config, "Apply config error: {}", message);
            handle::Handle::notice_message("update_failed", message.clone());
            if !is_main_window_visible_to_user() {
                Tray::global().notify_scheme_import_error(&message).await;
            }
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_subscription_info_strips_outer_name_param() {
        // BUG-323: 标准 deep link 携带 &name= 时，不得将 &name=... 误拼入订阅 URL
        let parsed = Url::parse(
            "clash://install-config?url=https%3A%2F%2Fexample.com%2Fsub%3Ftoken%3Dabc%26flag%3Dclash&name=MyAirport",
        )
        .unwrap();
        let (url, name) = extract_subscription_info(&parsed).unwrap();
        assert_eq!(url, "https://example.com/sub?token=abc&flag=clash");
        assert_eq!(name.as_deref(), Some("MyAirport"));

        // 未编码直白订阅链接 + &name=
        let parsed_plain = Url::parse(
            "clash://install-config?url=https://example.com/api/v1/client/subscribe?token=xyz&flag=meta&name=PlainSub",
        )
        .unwrap();
        let (url2, name2) = extract_subscription_info(&parsed_plain).unwrap();
        assert_eq!(url2, "https://example.com/api/v1/client/subscribe?token=xyz&flag=meta");
        assert_eq!(name2.as_deref(), Some("PlainSub"));
    }

    #[test]
    fn test_is_supported_scheme_url_case_insensitive_and_strict() {
        assert!(is_supported_scheme_url("clash://install-config?url=https://a.com"));
        assert!(is_supported_scheme_url("CLASH://install-config?url=https://a.com"));
        assert!(is_supported_scheme_url(
            "  Clash-Mini://install-config?url=https://a.com "
        ));
        assert!(is_supported_scheme_url(
            "clash-verge://install-config?url=https://a.com"
        ));
        assert!(!is_supported_scheme_url(
            "clash-other://install-config?url=https://a.com"
        ));
        assert!(!is_supported_scheme_url("--silent"));
        assert!(!is_supported_scheme_url("https://example.com"));
    }

    #[test]
    fn test_collect_startup_deep_links_extracts_and_deduplicates() {
        let env_args = [
            "clash://exe-ignored-as-argv0",
            "--silent",
            "  Clash://install-config?url=https://a.com/sub  ",
            "clash-mini://install-config?url=https://b.com/sub",
            "not-a-scheme",
        ];
        let plugin_urls = [
            "clash://install-config?url=https://a.com/sub",
            "clash-verge://install-config?url=https://c.com/sub",
        ];

        let collected = collect_startup_deep_links(env_args, plugin_urls);
        assert_eq!(
            collected,
            vec![
                "Clash://install-config?url=https://a.com/sub",
                "clash-mini://install-config?url=https://b.com/sub",
                "clash-verge://install-config?url=https://c.com/sub",
            ]
        );
    }

    #[test]
    fn test_format_scheme_confirm_texts_shows_domain_masked_url_and_effect() {
        let (zh_title, zh_body) = format_scheme_confirm_texts(
            Some("zh"),
            "sub.example.com",
            "https://sub.example.com/sub?***",
            Some("MySub"),
            true,
        );
        assert!(zh_title.contains("确认导入"));
        assert!(zh_body.contains("sub.example.com"));
        assert!(zh_body.contains("MySub"));
        assert!(zh_body.contains("立即激活"));

        let (_en_title, en_body) = format_scheme_confirm_texts(
            Some("en"),
            "sub.example.com",
            "https://sub.example.com/sub?***",
            None,
            false,
        );
        assert!(en_body.contains("sub.example.com"));
        assert!(en_body.contains("without switching"));
    }
}
