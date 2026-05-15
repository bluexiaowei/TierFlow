use std::net::Ipv4Addr;
use std::process::Command;

use anyhow::Context;
use ipnet::IpNet;

/// `route ADD <net> MASK <mask> <gateway>`（通常需管理员）。
pub fn install_proxy_routes(gateway: Ipv4Addr, cidrs: &[IpNet]) -> anyhow::Result<()> {
    for net in cidrs {
        let IpNet::V4(v4) = net else {
            continue;
        };
        let dest = v4.network();
        let mask = v4.netmask();
        let out = Command::new("route")
            .args([
                "ADD",
                &dest.to_string(),
                "MASK",
                &mask.to_string(),
                &gateway.to_string(),
                "METRIC",
                "10",
            ])
            .output()
            .with_context(|| "执行 route ADD 失败（请使用管理员身份运行 TierFlow）")?;
        if !out.status.success() {
            let stderr = String::from_utf8_lossy(&out.stderr);
            let stdout = String::from_utf8_lossy(&out.stdout);
            anyhow::bail!(
                "route ADD {} 失败: {}{}",
                dest,
                stderr,
                if stdout.is_empty() {
                    String::new()
                } else {
                    format!(" ({stdout})")
                }
            );
        }
        tracing::info!(target: "tierflow", "已添加路由 {} MASK {} via {}", dest, mask, gateway);
    }
    Ok(())
}

/// 与安装时参数一致删除。
pub fn remove_proxy_routes(gateway: Ipv4Addr, cidrs: &[IpNet]) -> anyhow::Result<()> {
    for net in cidrs {
        let IpNet::V4(v4) = net else {
            continue;
        };
        let dest = v4.network();
        let mask = v4.netmask();
        let out = Command::new("route")
            .args([
                "DELETE",
                &dest.to_string(),
                "MASK",
                &mask.to_string(),
                &gateway.to_string(),
            ])
            .output();
        match out {
            Ok(o) if o.status.success() => {
                tracing::info!(target: "tierflow", "已删除路由 {} MASK {}", dest, mask);
            }
            Ok(o) => {
                tracing::warn!(
                    target: "tierflow",
                    "route DELETE {} 非零退出: {}",
                    dest,
                    String::from_utf8_lossy(&o.stderr)
                );
            }
            Err(e) => tracing::warn!(target: "tierflow", "route DELETE 调用失败: {e}"),
        }
    }
    Ok(())
}
