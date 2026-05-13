#[cfg(target_os = "linux")]
pub mod linux;
#[cfg(target_os = "macos")]
pub mod macos;
#[cfg(target_os = "windows")]
pub mod windows;

#[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
pub mod stub {
    use anyhow::bail;
    pub fn install_routes(_cidrs: &[ipnet::IpNet]) -> anyhow::Result<()> {
        bail!("当前平台尚未实现路由安装")
    }
    pub fn remove_routes(_cidrs: &[ipnet::IpNet]) -> anyhow::Result<()> {
        Ok(())
    }
}
