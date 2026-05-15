#[cfg(target_os = "linux")]
pub mod linux;
#[cfg(target_os = "macos")]
pub mod macos;
#[cfg(target_os = "windows")]
pub mod windows;

use std::net::Ipv4Addr;

use ipnet::IpNet;

/// 为 `proxy` 策略 CIDR 写入 IPv4 系统静态路由（需管理员 / root / 密码）。
#[cfg(target_os = "windows")]
pub fn install_proxy_routes(gateway: Ipv4Addr, cidrs: &[IpNet]) -> anyhow::Result<()> {
    windows::install_proxy_routes(gateway, cidrs)
}

#[cfg(target_os = "linux")]
pub fn install_proxy_routes(gateway: Ipv4Addr, cidrs: &[IpNet]) -> anyhow::Result<()> {
    linux::install_proxy_routes(gateway, cidrs)
}

#[cfg(target_os = "macos")]
pub fn install_proxy_routes(gateway: Ipv4Addr, cidrs: &[IpNet]) -> anyhow::Result<()> {
    macos::install_proxy_routes(gateway, cidrs)
}

#[cfg(not(any(
    target_os = "windows",
    target_os = "linux",
    target_os = "macos"
)))]
pub fn install_proxy_routes(_gateway: Ipv4Addr, _cidrs: &[IpNet]) -> anyhow::Result<()> {
    anyhow::bail!("当前平台未实现系统路由")
}

/// 与 [`install_proxy_routes`] 对称删除（需同等权限）。
#[cfg(target_os = "windows")]
pub fn remove_proxy_routes(gateway: Ipv4Addr, cidrs: &[IpNet]) -> anyhow::Result<()> {
    windows::remove_proxy_routes(gateway, cidrs)
}

#[cfg(target_os = "linux")]
pub fn remove_proxy_routes(gateway: Ipv4Addr, cidrs: &[IpNet]) -> anyhow::Result<()> {
    linux::remove_proxy_routes(gateway, cidrs)
}

#[cfg(target_os = "macos")]
pub fn remove_proxy_routes(gateway: Ipv4Addr, cidrs: &[IpNet]) -> anyhow::Result<()> {
    macos::remove_proxy_routes(gateway, cidrs)
}

#[cfg(not(any(
    target_os = "windows",
    target_os = "linux",
    target_os = "macos"
)))]
pub fn remove_proxy_routes(_gateway: Ipv4Addr, _cidrs: &[IpNet]) -> anyhow::Result<()> {
    Ok(())
}
