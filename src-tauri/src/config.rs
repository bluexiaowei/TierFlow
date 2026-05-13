//! TierFlow 顶层配置：`tierflow.toml`（与 EasyTier 实例配置的 Toml schema 分开）。

use std::path::{Path, PathBuf};

use anyhow::Context;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct TierflowRootTable {
    /// EasyTier 实例配置路径（相对 `tierflow.toml` 所在目录，或绝对路径）。
    pub easytier_config_path: PathBuf,
    /// 可选：`easytier-core` 可执行文件（相对 `tierflow.toml` 父目录或绝对路径）。
    pub easytier_core_bin: Option<PathBuf>,
}

#[derive(Debug, Deserialize)]
pub struct TierflowTomlFile {
    pub tierflow: TierflowRootTable,
}

#[derive(Debug, Clone)]
pub struct ResolvedTierflow {
    pub tierflow_file: PathBuf,
    pub easytier_config_path: PathBuf,
    pub easytier_core_bin: Option<PathBuf>,
}

pub fn resolve_tierflow_toml(path: &Path) -> anyhow::Result<ResolvedTierflow> {
    let raw =
        std::fs::read_to_string(path).with_context(|| format!("读取 tierflow.toml: {:?}", path))?;
    let file: TierflowTomlFile = toml::from_str(&raw).context("解析 tierflow.toml")?;
    let base = path.parent().unwrap_or_else(|| Path::new("."));
    let et = file.tierflow.easytier_config_path;
    let easytier_config_path = if et.is_absolute() {
        et
    } else {
        base.join(et)
    };
    let easytier_core_bin = file.tierflow.easytier_core_bin.map(|b| {
        if b.is_absolute() {
            b
        } else {
            base.join(b)
        }
    });

    Ok(ResolvedTierflow {
        tierflow_file: path.to_path_buf(),
        easytier_config_path,
        easytier_core_bin,
    })
}

/// 在当前工作目录查找 `tierflow.toml`。
pub fn resolve_default_tierflow() -> anyhow::Result<ResolvedTierflow> {
    let cwd = std::env::current_dir()?;
    let p = cwd.join("tierflow.toml");
    resolve_tierflow_toml(&p)
}
