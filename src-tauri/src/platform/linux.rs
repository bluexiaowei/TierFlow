use std::net::Ipv4Addr;
use std::process::Command;

use anyhow::Context;
use ipnet::IpNet;

/// `ip route add <prefix> via <gw>`（通常需 CAP_NET_ADMIN / sudo）。
pub fn install_proxy_routes(gateway: Ipv4Addr, cidrs: &[IpNet]) -> anyhow::Result<()> {
    for net in cidrs {
        let spec = net.to_string();
        let out = Command::new("ip")
            .args(["route", "add", &spec, "via", &gateway.to_string()])
            .output()
            .with_context(|| "执行 ip route 失败（需 iproute2，且通常要 root）")?;
        if !out.status.success() {
            anyhow::bail!(
                "ip route add {} via {} 失败: {}",
                spec,
                gateway,
                String::from_utf8_lossy(&out.stderr)
            );
        }
        tracing::info!(target: "tierflow", "已添加路由 {} via {}", spec, gateway);
    }
    Ok(())
}

pub fn remove_proxy_routes(gateway: Ipv4Addr, cidrs: &[IpNet]) -> anyhow::Result<()> {
    for net in cidrs {
        let spec = net.to_string();
        let out = Command::new("ip")
            .args(["route", "del", &spec, "via", &gateway.to_string()])
            .output();
        match out {
            Ok(o) if o.status.success() => {
                tracing::info!(target: "tierflow", "已删除路由 {}", spec);
            }
            Ok(o) => {
                let try_plain = Command::new("ip")
                    .args(["route", "del", &spec])
                    .output();
                if let Ok(p) = try_plain {
                    if p.status.success() {
                        tracing::info!(target: "tierflow", "已删除路由 {}（无 via 匹配）", spec);
                    } else {
                        tracing::warn!(
                            target: "tierflow",
                            "ip route del {} 失败: {}",
                            spec,
                            String::from_utf8_lossy(&o.stderr)
                        );
                    }
                }
            }
            Err(e) => tracing::warn!(target: "tierflow", "ip route del: {e}"),
        }
    }
    let _ = gateway;
    Ok(())
}
