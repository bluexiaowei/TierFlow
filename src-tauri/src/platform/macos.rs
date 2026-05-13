use anyhow::bail;

pub fn install_routes(_cidrs: &[ipnet::IpNet]) -> anyhow::Result<()> {
    bail!("macOS 路由安装尚未实现")
}

pub fn remove_routes(_cidrs: &[ipnet::IpNet]) -> anyhow::Result<()> {
    let _ = _cidrs;
    Ok(())
}
