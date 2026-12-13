use clash_verge_logging::{Type, logging};
use serde_yaml_ng::{Mapping, Value};
use smartstring::alias::String;
use std::collections::HashSet;

pub const HANDLE_FIELDS: [&str; 12] = [
    "mode",
    "redir-port",
    "tproxy-port",
    "mixed-port",
    "socks-port",
    "port",
    "allow-lan",
    "log-level",
    "ipv6",
    "external-controller",
    "secret",
    "unified-delay",
];

pub const DEFAULT_FIELDS: [&str; 5] = ["proxies", "proxy-providers", "proxy-groups", "rule-providers", "rules"];

/// 外部订阅允许保留的顶层白名单键（P0-1c）：阻断恶意订阅注入 `listeners`/`hosts`/`script`/`tun`/`authentication` 等高危配置
pub const SUBSCRIPTION_ALLOWED_TOP_KEYS: [&str; 12] = [
    "proxies",
    "proxy-providers",
    "rule-providers",
    "dns",
    "sniffer",
    "tcp-concurrent",
    "profile",
    "find-process-mode",
    "unified-delay",
    "global-client-fingerprint",
    "keep-alive-interval",
    "keep-alive-idle",
];

/// 运行时配置末端兜底剥离的高危控制键（无论来源均禁止透传给内核）
pub const DANGEROUS_RUNTIME_KEYS: [&str; 14] = [
    "listeners",
    "tunnels",
    "script",
    "external-controller-tls",
    "external-controller-unix",
    "external-ui",
    "external-ui-url",
    "external-ui-name",
    "ebpf",
    "geox-url",
    "geo-auto-update",
    "authentication",
    "bind-address",
    "ntp",
];

/// 对不受信任的外部订阅实施顶层键白名单过滤（大小写归一化后仅放行安全字段）
pub fn sanitize_untrusted_subscription(config: &Mapping) -> Mapping {
    let normalized = use_lowercase(config);
    let allowed: HashSet<&str> = SUBSCRIPTION_ALLOWED_TOP_KEYS.into_iter().collect();
    let mut sanitized = Mapping::new();
    let mut stripped_sensitive = Vec::new();

    for (k, v) in normalized {
        let Some(key_str) = k.as_str() else {
            continue;
        };
        if allowed.contains(key_str) {
            sanitized.insert(k, v);
        } else if matches!(
            key_str,
            "listeners"
                | "hosts"
                | "tunnels"
                | "script"
                | "tun"
                | "external-controller"
                | "external-controller-tls"
                | "external-controller-unix"
                | "external-ui"
                | "secret"
                | "authentication"
                | "bind-address"
                | "mixed-port"
                | "socks-port"
                | "port"
                | "allow-lan"
        ) {
            stripped_sensitive.push(key_str.to_owned());
        }
    }

    if !stripped_sensitive.is_empty() {
        logging!(
            warn,
            Type::Config,
            "已拦截并剥离订阅中的高危或受控顶层键: {}",
            stripped_sensitive.join(", ")
        );
    }

    sanitized
}

/// 按配置来源执行入口过滤：远端订阅采用严格顶层白名单，本地 profile 保留 `hosts` 等非高危键但仍剥离高危运行时键。
pub fn sanitize_profile_by_source(config: &Mapping, is_remote: bool) -> Mapping {
    if is_remote {
        sanitize_untrusted_subscription(config)
    } else {
        let mut normalized = use_lowercase(config);
        strip_dangerous_runtime_keys(&mut normalized);
        normalized
    }
}

/// 在配置生成末端再次剥离任意高危运行键，并将残留 `mode: script` 强制收敛为 `rule`（P0-1c）
pub fn strip_dangerous_runtime_keys(config: &mut Mapping) {
    let dangerous: HashSet<&str> = DANGEROUS_RUNTIME_KEYS.into_iter().collect();
    let keys_to_remove: Vec<Value> = config
        .keys()
        .filter(|k| {
            k.as_str()
                .is_some_and(|s| dangerous.contains(s.to_ascii_lowercase().as_str()))
        })
        .cloned()
        .collect();
    for key in keys_to_remove {
        config.remove(&key);
    }
    if config
        .get("mode")
        .and_then(Value::as_str)
        .is_some_and(|m| m.eq_ignore_ascii_case("script"))
    {
        config.insert(Value::from("mode"), Value::from("rule"));
    }
}

pub fn use_lowercase(config: &Mapping) -> Mapping {
    let mut ret = Mapping::new();

    for (key, value) in config.into_iter() {
        if let Some(key_str) = key.as_str() {
            let mut key_str = String::from(key_str);
            key_str.make_ascii_lowercase();
            ret.insert(Value::from(key_str.as_str()), value.clone());
        }
    }
    ret
}

pub fn use_sort(config: Mapping) -> Mapping {
    let mut ret = Mapping::new();
    HANDLE_FIELDS.into_iter().for_each(|key| {
        let key = Value::from(key);
        if let Some(value) = config.get(&key) {
            ret.insert(key, value.clone());
        }
    });

    let supported_keys: HashSet<&str> = HANDLE_FIELDS.into_iter().chain(DEFAULT_FIELDS).collect();

    let config_keys: HashSet<&str> = config.keys().filter_map(|e| e.as_str()).collect();

    config_keys.difference(&supported_keys).for_each(|&key| {
        let key = Value::from(key);
        if let Some(value) = config.get(&key) {
            ret.insert(key, value.clone());
        }
    });
    DEFAULT_FIELDS.into_iter().for_each(|key| {
        let key = Value::from(key);
        if let Some(value) = config.get(&key) {
            ret.insert(key, value.clone());
        }
    });

    ret
}

#[inline]
pub fn use_keys<'a>(config: &'a Mapping) -> impl Iterator<Item = String> + 'a {
    config.iter().filter_map(|(key, _)| key.as_str()).map(|s: &str| {
        let mut s: String = s.into();
        s.make_ascii_lowercase();
        s
    })
}
