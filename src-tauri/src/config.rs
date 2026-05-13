//! TierFlow 顶层配置：`tierflow.toml`（与 EasyTier 实例配置的 Toml schema 分开）。

use std::path::{Path, PathBuf};

use anyhow::Context;
use serde::{Deserialize, Serialize};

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

/// 用于读写 `tierflow.toml` 的文档结构（路径以字符串保留用户在文件中的写法）。
#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct TierflowTomlDoc {
    pub tierflow: TierflowRootEditable,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct TierflowRootEditable {
    pub easytier_config_path: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub easytier_core_bin: Option<String>,
}

/// Tauri / 前端交互用的表单字段（JSON camelCase）。
#[derive(Debug, Deserialize, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct TierflowFormFields {
    pub easytier_config_path: String,
    pub easytier_core_bin: Option<String>,
}

impl TierflowFormFields {
    pub fn to_doc(&self) -> TierflowTomlDoc {
        TierflowTomlDoc {
            tierflow: TierflowRootEditable {
                easytier_config_path: self.easytier_config_path.trim().to_string(),
                easytier_core_bin: self
                    .easytier_core_bin
                    .as_ref()
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty()),
            },
        }
    }
}

impl From<&TierflowTomlDoc> for TierflowFormFields {
    fn from(d: &TierflowTomlDoc) -> Self {
        Self {
            easytier_config_path: d.tierflow.easytier_config_path.clone(),
            easytier_core_bin: d.tierflow.easytier_core_bin.clone(),
        }
    }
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

pub fn load_tierflow_doc(path: &Path) -> anyhow::Result<TierflowTomlDoc> {
    let raw = std::fs::read_to_string(path).with_context(|| format!("读取 {:?}", path))?;
    toml::from_str(&raw).context("解析 tierflow.toml")
}

pub fn save_tierflow_doc(path: &Path, doc: &TierflowTomlDoc) -> anyhow::Result<()> {
    let s = toml::to_string_pretty(doc).context("序列化 tierflow.toml")?;
    std::fs::write(path, s).with_context(|| format!("写入 {:?}", path))
}

/// 自当前工作目录起，逐级向父目录查找 `tierflow.toml`。
/// `tauri dev` 若以 `src-tauri` 为工作目录启动，仍可解析到仓库根目录的配置。
pub fn discover_tierflow_toml_path() -> anyhow::Result<PathBuf> {
    let start = std::env::current_dir().context("获取当前工作目录")?;
    let mut dir = start.clone();
    loop {
        let candidate = dir.join("tierflow.toml");
        if candidate.is_file() {
            return Ok(candidate);
        }
        if !dir.pop() {
            break;
        }
    }
    anyhow::bail!(
        "未找到 tierflow.toml（已从 {:?} 向父目录逐级查找）。请将 tierflow.toml 放在项目根目录或从该目录启动。",
        start
    )
}

pub fn resolve_default_tierflow() -> anyhow::Result<ResolvedTierflow> {
    let p = discover_tierflow_toml_path()?;
    resolve_tierflow_toml(&p)
}
