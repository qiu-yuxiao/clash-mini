use super::{
    EnhanceItems, MAX_YAML_SIZE, PrfExtra, PrfItem, PrfOption, ensure_enhance_items, normalize_custom_user_agent,
};
use crate::utils::{
    help,
    network::{NetworkManager, ProxyType, SsrfPolicy, default_controlled_ports, resolve_effective_ssrf_guard},
};
use anyhow::{Result, bail};
use clash_verge_logging::{Type, logging};
use smartstring::alias::String;
use std::time::Duration;
use tauri::Url;
use url::form_urlencoded;

#[derive(Debug, Clone, Copy)]
pub(crate) struct RemoteProfileHttpStatusError {
    pub status: reqwest::StatusCode,
}

impl std::fmt::Display for RemoteProfileHttpStatusError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "failed to fetch remote profile with status {}", self.status)
    }
}

impl std::error::Error for RemoteProfileHttpStatusError {}

pub(crate) fn is_non_retryable_profile_http_error(err: &anyhow::Error) -> bool {
    err.downcast_ref::<RemoteProfileHttpStatusError>()
        .is_some_and(|e| matches!(e.status, reqwest::StatusCode::NOT_FOUND | reqwest::StatusCode::GONE))
}

async fn collect_controlled_ports() -> Vec<u16> {
    let mut extra_ports = Vec::new();
    if crate::config::Config::try_global().is_some() {
        let verge = crate::config::Config::verge().await.latest_arc();
        if let Some(p) = verge.verge_mixed_port {
            extra_ports.push(p);
        }
        if let Some(p) = verge.verge_socks_port {
            extra_ports.push(p);
        }
        if let Some(p) = verge.verge_port {
            extra_ports.push(p);
        }
        let clash = crate::config::Config::clash().await.latest_arc();
        extra_ports.push(clash.get_mixed_port());
        if let Some(ctrl) = clash.0.get("external-controller").and_then(|v| v.as_str())
            && let Some((_, port_str)) = ctrl.trim().rsplit_once(':')
            && let Ok(p) = port_str.parse::<u16>()
        {
            extra_ports.push(p);
        }
    }
    default_controlled_ports(&extra_ports)
}

impl PrfItem {
    /// ## Remote type
    /// create a new item from url
    pub async fn from_url(
        url: &str,
        name: Option<&String>,
        desc: Option<&String>,
        option: Option<&PrfOption>,
    ) -> Result<Self> {
        Self::from_url_with_ssrf_policy(url, name, desc, option, SsrfPolicy::AllowUserPrivate).await
    }

    /// 根据显式 SSRF 策略创建远程/直连订阅项：
    /// UI 手动输入使用 `AllowUserPrivate`（兼容本机/内网 Sub-Store），
    /// 外部 `clash://` 深链入口强制使用 `Strict`。
    #[allow(clippy::cognitive_complexity)]
    pub(crate) async fn from_url_with_ssrf_policy(
        url: &str,
        name: Option<&String>,
        desc: Option<&String>,
        option: Option<&PrfOption>,
        ssrf_policy: SsrfPolicy,
    ) -> Result<Self> {
        // 若传入 clash:// / clash-mini:// / clash-verge:// 深链，自动拆包内嵌 http(s) 订阅链接与可选名称；
        // 多行文本直接走直连载荷解析，防止 WHATWG Url::parse 吞掉换行符把多行拼接成畸形 URL
        let trimmed_input = url.trim();
        let is_single_line = !trimmed_input.contains('\n') && !trimmed_input.contains('\r');
        let (effective_url_owned, scheme_name) =
            if is_single_line && crate::utils::resolve::scheme::is_supported_scheme_url(trimmed_input) {
                let Some((inner_url, scheme_name)) =
                    crate::utils::resolve::scheme::parse_scheme_subscription_url(trimmed_input)
                else {
                    bail!("深链订阅链接缺少有效的 http(s) 订阅地址");
                };
                let inner_lower = inner_url.trim().to_ascii_lowercase();
                if !inner_lower.starts_with("http://") && !inner_lower.starts_with("https://") {
                    bail!("深链订阅链接缺少有效的 http(s) 订阅地址");
                }
                (inner_url, scheme_name)
            } else {
                (url.to_string(), None)
            };
        let effective_url = effective_url_owned.as_str();
        let effective_name = name.or(scheme_name.as_ref());

        // 直连节点输入（非 HTTP(S) URL）→ 委托给 from_url_direct
        let url_lower = effective_url.trim().to_ascii_lowercase();
        if !is_single_line || (!url_lower.starts_with("http://") && !url_lower.starts_with("https://")) {
            return Self::from_url_direct(url, name, option).await;
        }

        let with_proxy = option.is_some_and(|o| o.with_proxy.unwrap_or(false));
        let self_proxy = option.is_some_and(|o| o.self_proxy.unwrap_or(false));
        let accept_invalid_certs = option.is_some_and(|o| o.danger_accept_invalid_certs.unwrap_or(false));
        let allow_auto_update = option.map(|o| o.allow_auto_update.unwrap_or(true));
        let user_agent = normalize_custom_user_agent(option.and_then(|o| o.user_agent.as_deref()));
        let update_interval = option.and_then(|o| o.update_interval);
        let timeout = option.and_then(|o| o.timeout_seconds).unwrap_or(20);

        // 选择代理类型
        let proxy_type = if self_proxy {
            ProxyType::Localhost
        } else if with_proxy {
            ProxyType::System
        } else {
            ProxyType::None
        };

        let url = fix_dirty_url(effective_url)?;

        // SSRF 防护：按调用入口与初始 URL 选择严格阻断或本机安全模式
        let controlled_ports = collect_controlled_ports().await;
        let ssrf_mode = resolve_effective_ssrf_guard(&url, ssrf_policy, controlled_ports)?;

        // 记录危险选项日志
        if accept_invalid_certs {
            logging!(
                warn,
                Type::Config,
                "⚠️ 订阅使用了危险选项 `danger_accept_invalid_certs=true`，TLS 证书验证被跳过！"
            );
        }

        // 使用带连接期/重定向逐跳 SSRF 守卫的网络管理器发送请求（BUG-327）
        let resp = match NetworkManager::new()
            .get_with_ssrf_mode(
                url.as_str(),
                proxy_type,
                Some(timeout),
                user_agent.clone(),
                accept_invalid_certs,
                ssrf_mode,
            )
            .await
        {
            Ok(r) => r,
            Err(e) => {
                tokio::time::sleep(Duration::from_millis(100)).await;
                bail!("failed to fetch remote profile: {}", help::mask_err(&format!("{e:#}")));
            }
        };

        let status_code = resp.status();
        if !status_code.is_success() {
            return Err(anyhow::Error::new(RemoteProfileHttpStatusError { status: status_code }));
        }

        let header = resp.headers();

        // parse the Subscription UserInfo
        let extra;
        'extra: {
            for (k, v) in header.iter() {
                let key_lower = k.as_str().to_ascii_lowercase();
                // Accept standard custom-metadata prefixes (x-amz-meta-, x-obs-meta-, x-cos-meta-, etc.).
                if key_lower
                    .strip_suffix("subscription-userinfo")
                    .is_some_and(|prefix| prefix.is_empty() || prefix.ends_with('-'))
                {
                    let sub_info = v.to_str().unwrap_or("");
                    extra = Some(PrfExtra {
                        upload: help::parse_str(sub_info, "upload").unwrap_or(0),
                        download: help::parse_str(sub_info, "download").unwrap_or(0),
                        total: help::parse_str(sub_info, "total").unwrap_or(0),
                        expire: help::parse_str(sub_info, "expire").unwrap_or(0),
                    });
                    break 'extra;
                }
            }
            extra = None;
        }

        // parse the Content-Disposition
        let filename = match header.get("Content-Disposition") {
            Some(value) => {
                let filename = format!("{value:?}");
                let filename = filename.trim_matches('"');
                match help::parse_str::<String>(filename, "filename*") {
                    Some(filename) => {
                        let iter = percent_encoding::percent_decode(filename.as_bytes());
                        let filename = iter.decode_utf8().unwrap_or_default();
                        filename.split("''").last().map(|s| s.into())
                    }
                    None => match help::parse_str::<String>(filename, "filename") {
                        Some(filename) => {
                            let filename = filename.trim_matches('"');
                            Some(filename.into())
                        }
                        None => None,
                    },
                }
            }
            None => {
                Some(crate::utils::help::get_last_part_and_decode(url.as_str()).unwrap_or_else(|| "Remote File".into()))
            }
        };
        let update_interval = match update_interval {
            Some(val) => Some(val),
            None => match header.get("profile-update-interval") {
                Some(value) => match value.to_str().unwrap_or("").parse::<u64>() {
                    Ok(val) => Some(val * 60), // hour -> min
                    Err(_) => None,
                },
                None => None,
            },
        };

        let home = match header.get("profile-web-page-url") {
            Some(value) => {
                let str_value = value.to_str().unwrap_or("");
                Some(str_value.into())
            }
            None => None,
        };

        let uid = help::get_uid("R").into();
        let file = format!("{uid}.yaml").into();
        let name = effective_name
            .map(|s| s.to_owned())
            .unwrap_or_else(|| filename.map(|s| s.into()).unwrap_or_else(|| "Remote File".into()));
        let data = resp.text_with_charset()?;

        // process the charset "UTF-8 with BOM"
        let data = data.trim_start_matches('\u{feff}');

        // YAML 大小限制防止 DoS
        if data.len() > MAX_YAML_SIZE {
            bail!("subscription content exceeds maximum allowed size (20MB)");
        }

        let (_yaml, serialized_data) = crate::utils::resolve::universal_parser::parse_subscription_payload(data)?;

        let EnhanceItems {
            merge,
            script,
            rules,
            proxies,
            groups,
        } = ensure_enhance_items(option).await?;

        // groups is skipped to prevent creating dead g*.yaml files

        Ok(Self {
            uid: Some(uid),
            itype: Some("remote".into()),
            name: Some(name),
            desc: desc.cloned(),
            file: Some(file),
            url: Some(url.as_str().into()),
            selected: None,
            extra,
            option: Some(PrfOption {
                user_agent,
                update_interval,
                merge,
                script,
                rules,
                proxies,
                groups,
                allow_auto_update,
                ..PrfOption::default()
            }),
            home,
            updated: Some(chrono::Local::now().timestamp()),
            file_data: Some(serialized_data),
        })
    }
}

/// Fix URLs where query parameters are incorrectly appended to the path segment
///
/// Incorrect Example: https://example.com/path&param1=value1
fn fix_dirty_url(input: &str) -> Result<Url> {
    let mut url = match Url::parse(input) {
        Ok(u) => u,
        Err(e) => {
            return Err(anyhow::anyhow!(
                "failed to parse subscription URL: {:?}, input: {}",
                e,
                help::mask_url(input)
            ));
        }
    };

    if url.query().is_none() && url.path().contains('&') {
        let path = url.path().to_string();

        if let Some((clean_path, dirty_params)) = path.split_once('&') {
            url.set_path(clean_path);

            url.query_pairs_mut()
                .extend_pairs(form_urlencoded::parse(dirty_params.as_bytes()));
        }
    }

    Ok(url)
}
