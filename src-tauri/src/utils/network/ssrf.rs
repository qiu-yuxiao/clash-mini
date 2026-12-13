use anyhow::{Result, bail};
use tauri::Url;

use crate::constants::network::ports;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SsrfPolicy {
    Strict,
    AllowUserPrivate,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum SsrfGuardMode {
    Disabled,
    Strict,
    LocalSafe { blocked_loopback_ports: Vec<u16> },
}

pub(crate) fn default_controlled_ports(extra_ports: &[u16]) -> Vec<u16> {
    let mut ports = vec![
        ports::DEFAULT_MIXED,
        ports::DEFAULT_SOCKS,
        ports::DEFAULT_HTTP,
        9098,
        33335,
        33336,
    ];
    for &p in extra_ports {
        if p > 0 {
            ports.push(p);
        }
    }
    ports.sort_unstable();
    ports.dedup();
    ports
}

fn check_local_safe_v4(ipv4: std::net::Ipv4Addr) -> Result<()> {
    let octets = ipv4.octets();
    let is_this_network = octets[0] == 0;
    let is_alibaba_imds = octets == [100, 100, 100, 200];
    let is_reserved_e = octets[0] >= 240;
    if ipv4.is_unspecified()
        || ipv4.is_link_local()
        || ipv4.is_multicast()
        || ipv4.is_broadcast()
        || is_this_network
        || is_alibaba_imds
        || is_reserved_e
    {
        bail!("cannot fetch subscription from cloud metadata/link-local/unspecified/multicast IP");
    }
    Ok(())
}

/// 校验允许用户显式配置的私网/回环 URL 中仍永久禁止的目标 IP：
/// 拦截 `0.0.0.0/8`、云元数据/链路本地（`169.254.0.0/16`、`100.100.100.200`、`fe80::/10`）、
/// 组播、未指定、广播与保留段，以及对应的 IPv4-mapped IPv6 地址。
pub(crate) fn check_disallowed_local_safe_ip(ip: std::net::IpAddr) -> Result<()> {
    match ip {
        std::net::IpAddr::V4(ipv4) => check_local_safe_v4(ipv4),
        std::net::IpAddr::V6(ipv6) => {
            if let Some(mapped_v4) = ipv6.to_ipv4_mapped() {
                check_local_safe_v4(mapped_v4)?;
            }
            if ipv6.is_unspecified() || ipv6.is_multicast() {
                bail!("cannot fetch subscription from unspecified/multicast IP");
            }
            let segments = ipv6.segments();
            if (segments[0] & 0xffc0) == 0xfe80 || (segments[0] & 0xffc0) == 0xfec0 {
                bail!("cannot fetch subscription from link-local/site-local IP");
            }
            Ok(())
        }
    }
}

fn is_loopback_ip(ip: std::net::IpAddr) -> bool {
    match ip {
        std::net::IpAddr::V4(ipv4) => ipv4.is_loopback(),
        std::net::IpAddr::V6(ipv6) => {
            ipv6.is_loopback() || ipv6.to_ipv4_mapped().is_some_and(|mapped| mapped.is_loopback())
        }
    }
}

fn is_loopback_domain(domain_lower: &str) -> bool {
    domain_lower == "localhost"
        || domain_lower.ends_with(".localhost")
        || domain_lower == "127.0.0.1"
        || domain_lower == "::1"
}

fn is_blocked_loopback_port(url: &Url, blocked_loopback_ports: &[u16]) -> bool {
    let port = url.port_or_known_default().unwrap_or(0);
    blocked_loopback_ports.contains(&port)
}

/// 校验单个 IP 地址是否属于禁止访问的回环 / 私网 / CGNAT / 组播 / 保留 / 链路本地 / 唯一本地 / IPv4 映射私网地址（BUG-327）
pub(crate) fn check_disallowed_ssrf_ip(ip: std::net::IpAddr) -> Result<()> {
    let check_v4 = |ipv4: std::net::Ipv4Addr| -> Result<()> {
        let octets = ipv4.octets();
        let is_this_network = octets[0] == 0;
        let is_cgnat = octets[0] == 100 && (octets[1] & 0xc0) == 64;
        let is_reserved_e = octets[0] >= 240;
        // 注意：严禁屏蔽 198.18.0.0/15，因为 Clash Mini TUN 使用 `fake-ip-range: 198.18.0.1/16`，
        // TUN 开启期间系统 DNS 解析公网订阅域名会返回 198.18.x.x。
        if ipv4.is_loopback()
            || ipv4.is_private()
            || ipv4.is_unspecified()
            || ipv4.is_link_local()
            || ipv4.is_multicast()
            || ipv4.is_broadcast()
            || is_this_network
            || is_cgnat
            || is_reserved_e
        {
            bail!("cannot fetch subscription from private/loopback/reserved IP");
        }
        Ok(())
    };

    match ip {
        std::net::IpAddr::V4(ipv4) => check_v4(ipv4),
        std::net::IpAddr::V6(ipv6) => {
            if let Some(mapped_v4) = ipv6.to_ipv4_mapped() {
                check_v4(mapped_v4)?;
            }
            if ipv6.is_loopback() || ipv6.is_unspecified() || ipv6.is_multicast() {
                bail!("cannot fetch subscription from loopback/multicast IP");
            }
            let segments = ipv6.segments();
            // 链路本地地址 (fe80::/10)、唯一本地地址 ULA (fc00::/7) 与已废弃站点本地地址 (fec0::/10)
            // 注意：严禁屏蔽 2001:2::/64（TUN `fake-ip-range6`）。
            if (segments[0] & 0xffc0) == 0xfe80 || (segments[0] & 0xfe00) == 0xfc00 || (segments[0] & 0xffc0) == 0xfec0
            {
                bail!("cannot fetch subscription from local/link-local IP");
            }
            Ok(())
        }
    }
}

/// 严格 SSRF 防护：禁止访问一切内网/回环/私网/CGNAT/单标签域名地址（入口静态校验 + 本地预解析拦截，
/// 配合 `NetworkManager::get_with_ssrf_mode(SsrfGuardMode::Strict)` 的连接期 `SsrfSafeDnsResolver`
/// 与 30x 重定向逐跳复验形成多层防线，BUG-327）。
pub(crate) fn validate_url_no_ssrf(url: &Url) -> Result<()> {
    if !matches!(url.scheme(), "http" | "https") {
        bail!("unsupported subscription scheme: {}", url.scheme());
    }
    if let Some(host) = url.host() {
        // 1. 静态字符串与直接 IP 校验
        match host {
            url::Host::Domain(d) => {
                let lower = d.trim_end_matches('.').to_ascii_lowercase();
                if lower.is_empty()
                    || !lower.contains('.')
                    || lower == "localhost"
                    || lower.ends_with(".localhost")
                    || lower.ends_with(".local")
                    || lower.ends_with(".internal")
                    || lower.ends_with(".lan")
                    || lower.ends_with(".home.arpa")
                    || lower == "127.0.0.1"
                    || lower == "::1"
                    || lower == "0.0.0.0"
                    || lower.starts_with("169.254.")
                {
                    bail!("cannot fetch subscription from localhost/internal address");
                }
            }
            url::Host::Ipv4(ip) => {
                check_disallowed_ssrf_ip(std::net::IpAddr::V4(ip))?;
            }
            url::Host::Ipv6(ip) => {
                check_disallowed_ssrf_ip(std::net::IpAddr::V6(ip))?;
            }
        }

        // 2. 动态 DNS 预解析校验，拦截解析到回环/私网/ULA/IPv4-mapped 私网的域名。
        // 【多层防线与已知边界说明（BUG-327）】：
        // - 本地 `ToSocketAddrs` 在国内 ISP DNS 下对被污染/NXDOMAIN 的正规机场订阅域名会返回 Err，
        //   此处不直接拒绝，以便 `perform_profile_update` 后续回退至 `127.0.0.1:10801` 本地代理通道拉取；
        // - 直连请求（`ProxyType::None`）由 `NetworkManager` 挂载连接期 `SsrfSafeDnsResolver` 消除 DNS Rebinding TOCTOU；
        // - 直连与代理请求均挂载 `redirect::Policy::custom` 对每一跳 30x 重定向目标再次执行 `validate_url_no_ssrf`；
        // - 已知架构边界：当请求经 HTTP 代理隧道（`ProxyType::Localhost` / `ProxyType::System`）交由远端节点解析域名且未发生 HTTP 重定向时，
        //   客户端套接字层不可见远端 DNS 解析出的最终 IP，该场景依赖代理内核及出站节点侧策略隔离。
        use std::net::ToSocketAddrs as _;
        let host_str = match host {
            url::Host::Domain(d) => d.to_string(),
            url::Host::Ipv4(ip) => ip.to_string(),
            url::Host::Ipv6(ip) => ip.to_string(),
        };
        let port = url.port().unwrap_or(80);
        if let Ok(addrs) = (host_str.as_str(), port).to_socket_addrs() {
            for addr in addrs {
                check_disallowed_ssrf_ip(addr.ip())?;
            }
        }
    }
    Ok(())
}

/// 面向用户 UI 手动输入本机/私网自建转换服务（Sub-Store / subconverter 等）的安全边界校验：
/// 允许回环与内网目标，但仍严格阻断 Clash Mini 自身受控回环端口（`10801..10803`/`9098`/`33335`/`33336` 等）
/// 及云元数据 / `0.0.0.0/8` / `169.254.0.0/16` / `fe80::/10` / 组播保留段。
pub(crate) fn validate_url_local_safe(url: &Url, blocked_loopback_ports: &[u16]) -> Result<()> {
    if !matches!(url.scheme(), "http" | "https") {
        bail!("unsupported subscription scheme: {}", url.scheme());
    }
    let Some(host) = url.host() else {
        bail!("subscription URL missing host");
    };

    match host {
        url::Host::Domain(d) => {
            let lower = d.trim_end_matches('.').to_ascii_lowercase();
            if lower.is_empty() || lower == "0.0.0.0" || lower.starts_with("169.254.") || lower == "100.100.100.200" {
                bail!("cannot fetch subscription from cloud metadata/unspecified address");
            }
            if is_loopback_domain(&lower) && is_blocked_loopback_port(url, blocked_loopback_ports) {
                bail!("cannot fetch subscription from Clash Mini controlled port");
            }
        }
        url::Host::Ipv4(ip) => {
            let ip_addr = std::net::IpAddr::V4(ip);
            check_disallowed_local_safe_ip(ip_addr)?;
            if is_loopback_ip(ip_addr) && is_blocked_loopback_port(url, blocked_loopback_ports) {
                bail!("cannot fetch subscription from Clash Mini controlled port");
            }
        }
        url::Host::Ipv6(ip) => {
            let ip_addr = std::net::IpAddr::V6(ip);
            check_disallowed_local_safe_ip(ip_addr)?;
            if is_loopback_ip(ip_addr) && is_blocked_loopback_port(url, blocked_loopback_ports) {
                bail!("cannot fetch subscription from Clash Mini controlled port");
            }
        }
    }

    use std::net::ToSocketAddrs as _;
    let host_str = match host {
        url::Host::Domain(d) => d.to_string(),
        url::Host::Ipv4(ip) => ip.to_string(),
        url::Host::Ipv6(ip) => ip.to_string(),
    };
    let port = url.port_or_known_default().unwrap_or(80);
    if let Ok(addrs) = (host_str.as_str(), port).to_socket_addrs() {
        for addr in addrs {
            check_disallowed_local_safe_ip(addr.ip())?;
            if is_loopback_ip(addr.ip()) && is_blocked_loopback_port(url, blocked_loopback_ports) {
                bail!("cannot fetch subscription from Clash Mini controlled port");
            }
        }
    }

    Ok(())
}

/// 根据请求来源与初始 URL 确定本次 HTTP 会话应挂载的 SSRF 守卫模式：
/// - `Strict`（如外部深链 `clash://`）：全程强阻断所有私网/回环与内网重定向；
/// - `AllowUserPrivate`（如用户在 UI 手动输入）：若初始为公网 URL，则锁定 `Strict`（严禁 30x/DNS 跳转到内网）；
///   仅当用户显式输入私网/回环地址时，按 `LocalSafe` 放行并仍封锁自身受控端口与云元数据。
pub(crate) fn resolve_effective_ssrf_guard(
    url: &Url,
    policy: SsrfPolicy,
    blocked_loopback_ports: Vec<u16>,
) -> Result<SsrfGuardMode> {
    match policy {
        SsrfPolicy::Strict => {
            validate_url_no_ssrf(url)?;
            Ok(SsrfGuardMode::Strict)
        }
        SsrfPolicy::AllowUserPrivate => {
            if validate_url_no_ssrf(url).is_ok() {
                Ok(SsrfGuardMode::Strict)
            } else {
                validate_url_local_safe(url, &blocked_loopback_ports)?;
                Ok(SsrfGuardMode::LocalSafe { blocked_loopback_ports })
            }
        }
    }
}

/// 连接期异步 DNS 校验器（BUG-327）：在直连建连阶段实时解析并校验全部候选 IP，
/// 消除预检 `ToSocketAddrs` 与真实建连之间的 DNS Rebinding TOCTOU 窗口。
pub(super) struct SsrfSafeDnsResolver;

impl reqwest::dns::Resolve for SsrfSafeDnsResolver {
    fn resolve(&self, name: reqwest::dns::Name) -> reqwest::dns::Resolving {
        let host = name.as_str().to_owned();
        Box::pin(async move {
            let resolved: Vec<std::net::SocketAddr> = tokio::net::lookup_host((host.as_str(), 0)).await?.collect();
            for addr in &resolved {
                check_disallowed_ssrf_ip(addr.ip())
                    .map_err(|e| std::io::Error::new(std::io::ErrorKind::PermissionDenied, e.to_string()))?;
            }
            let iter: reqwest::dns::Addrs = Box::new(resolved.into_iter());
            Ok(iter)
        })
    }
}

/// 允许私网/回环但阻断云元数据/链路本地地址的连接期 DNS 校验器（Plan A 本机自建订阅模式）。
pub(super) struct LocalSafeDnsResolver;

impl reqwest::dns::Resolve for LocalSafeDnsResolver {
    fn resolve(&self, name: reqwest::dns::Name) -> reqwest::dns::Resolving {
        let host = name.as_str().to_owned();
        Box::pin(async move {
            let resolved: Vec<std::net::SocketAddr> = tokio::net::lookup_host((host.as_str(), 0)).await?.collect();
            for addr in &resolved {
                check_disallowed_local_safe_ip(addr.ip())
                    .map_err(|e| std::io::Error::new(std::io::ErrorKind::PermissionDenied, e.to_string()))?;
            }
            let iter: reqwest::dns::Addrs = Box::new(resolved.into_iter());
            Ok(iter)
        })
    }
}
