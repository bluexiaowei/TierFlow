use std::net::Ipv4Addr;
use std::process::Command;

use anyhow::Context;
use ipnet::IpNet;

/// BSD `route add -net`（通常需 root）。
pub fn install_proxy_routes(gateway: Ipv4Addr, cidrs: &[IpNet]) -> anyhow::Result<()> {
    for net in cidrs {
        if !net.addr().is_ipv4() {
            continue;
        }
        let spec = net.to_string();
        let out = Command::new("route")
            .args(["-n", "add", "-net", &spec, &gateway.to_string()])
            .output()
            .with_context(|| "执行 route add 失败（通常需 sudo）")?;
        if !out.status.success() {
            anyhow::bail!(
                "route add -net {} {} 失败: {}",
                spec,
                gateway,
                String::from_utf8_lossy(&out.stderr)
            );
        }
        tracing::info!(target: "tierflow", "已添加路由 -net {} {}", spec, gateway);
    }
    Ok(())
}

pub fn remove_proxy_routes(gateway: Ipv4Addr, cidrs: &[IpNet]) -> anyhow::Result<()> {
    for net in cidrs {
        if !net.addr().is_ipv4() {
            continue;
        }
        let spec = net.to_string();
        let out = Command::new("route")
            .args(["-n", "delete", "-net", &spec, &gateway.to_string()])
            .output();
        match out {
            Ok(o) if o.status.success() => {
                tracing::info!(target: "tierflow", "已删除路由 {}", spec);
            }
            Ok(o) => {
                tracing::warn!(
                    target: "tierflow",
                    "route delete {}: {}",
                    spec,
                    String::from_utf8_lossy(&o.stderr)
                );
            }
            Err(e) => tracing::warn!(target: "tierflow", "route delete: {e}"),
        }
    }
    let _ = gateway;
    Ok(())
}
