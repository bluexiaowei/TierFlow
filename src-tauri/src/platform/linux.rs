use anyhow::bail;

/// Phase 2：通过 rtnetlink 安装经 EasyTier 接口的路由。
pub fn install_routes(_cidrs: &[ipnet::IpNet]) -> anyhow::Result<()> {
    bail!("Linux 路由安装尚未实现")
}

pub fn remove_routes(_cidrs: &[ipnet::IpNet]) -> anyhow::Result<()> {
    let _ = _cidrs;
    Ok(())
}
