//! 通过 **`easytier-core` 子进程** 嵌入 EasyTier。
//! 若在 Windows 上以源码嵌入 `easytier` crate，需 protoc /（部分特性）LLVM / 官方构建脚本依赖的 `7z` 等完整工具链，故默认采用已安装二进制。

use std::path::{Path, PathBuf};

use crate::config::ResolvedTierflow;

pub fn resolve_easytier_binary(resolved: &ResolvedTierflow) -> Result<PathBuf, String> {
    if let Some(ref p) = resolved.easytier_core_bin {
        if p.exists() {
            return Ok(p.clone());
        }
        return Err(format!(
            "配置的 easytier_core_bin 不存在: {:?}",
            p
        ));
    }

    #[cfg(windows)]
    {
        for c in [
            r"C:\Program Files\EasyTier\easytier-core.exe",
            r"C:\Program Files (x86)\EasyTier\easytier-core.exe",
        ] {
            let p = PathBuf::from(c);
            if p.exists() {
                return Ok(p);
            }
        }
    }

    which::which(if cfg!(windows) {
        "easytier-core.exe"
    } else {
        "easytier-core"
    })
    .map_err(|_| {
        "未找到 easytier-core：请在 tierflow.toml 配置 tierflow.easytier_core_bin，或安装 EasyTier CLI 并将其加入 PATH"
            .to_string()
    })
}

pub fn build_command(binary: &Path, config_file: &Path) -> tokio::process::Command {
    let mut cmd = tokio::process::Command::new(binary);
    cmd.arg("--config-file").arg(config_file);
    cmd
}
