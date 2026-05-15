mod config;
pub mod easytier;
pub mod forward;
pub mod platform;
pub mod policy;

use std::path::PathBuf;
use std::sync::Arc;

use easytier::runner::{build_command, resolve_easytier_binary};
use serde::{Deserialize, Serialize};
use tokio::process::Child;
use tokio::sync::Mutex;
use tokio::time::Duration;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};

use crate::config::TierflowFormFields;

struct EasyTierState {
    runner: Mutex<Option<Child>>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct TierflowBootstrapInfo {
    tierflow_file: String,
    easytier_config: String,
    easytier_binary: String,
}

#[tauri::command]
async fn easytier_started(state: tauri::State<'_, Arc<EasyTierState>>) -> Result<bool, String> {
    let mut guard = state.runner.lock().await;
    let Some(ch) = guard.as_mut() else {
        return Ok(false);
    };
    match ch.try_wait() {
        Ok(Some(status)) => {
            tracing::warn!(target: "easytier", "easytier-core 已退出: {status}");
            guard.take();
            Ok(false)
        }
        Ok(None) => Ok(true),
        Err(e) => {
            tracing::warn!(target: "easytier", "try_wait 失败: {e}");
            guard.take();
            Ok(false)
        }
    }
}

fn sync_apply_policy_routes_from_disk() -> Result<(), String> {
    let path = config::discover_tierflow_toml_path().map_err(|e| e.to_string())?;
    let doc = config::load_tierflow_doc(&path).map_err(|e| e.to_string())?;
    let gw = match config::policy_route_gateway_ipv4(&doc) {
        Some(g) => g,
        None => {
            tracing::debug!(target: "tierflow", "未配置 tierflow.policy.route_gateway，跳过安装策略路由");
            return Ok(());
        }
    };
    let nets = config::policy_proxy_ipv4_nets(&doc)?;
    if nets.is_empty() {
        tracing::debug!(target: "tierflow", "无 action=proxy 的 IPv4 CIDR，跳过路由");
        return Ok(());
    }
    crate::platform::install_proxy_routes(gw, &nets).map_err(|e| e.to_string())
}

fn sync_clear_policy_routes_from_disk() -> Result<(), String> {
    let path = config::discover_tierflow_toml_path().map_err(|e| e.to_string())?;
    let doc = config::load_tierflow_doc(&path).map_err(|e| e.to_string())?;
    let gw = match config::policy_route_gateway_ipv4(&doc) {
        Some(g) => g,
        None => return Ok(()),
    };
    let nets = config::policy_proxy_ipv4_nets(&doc)?;
    if nets.is_empty() {
        return Ok(());
    }
    crate::platform::remove_proxy_routes(gw, &nets).map_err(|e| e.to_string())
}

#[tauri::command]
fn policy_routes_apply() -> Result<(), String> {
    sync_apply_policy_routes_from_disk()
}

#[tauri::command]
fn policy_routes_clear() -> Result<(), String> {
    sync_clear_policy_routes_from_disk()
}

/// 在当前工作目录解析 `tierflow.toml`，拉起其中指向配置文件对应的 `easytier-core`。
#[tauri::command]
async fn start_easytier(state: tauri::State<'_, Arc<EasyTierState>>) -> Result<(), String> {
    let mut guard = state.runner.lock().await;
    if let Some(ch) = guard.as_mut() {
        match ch.try_wait() {
            Ok(None) => return Err("EasyTier（easytier-core）已在运行".into()),
            Ok(Some(status)) => {
                tracing::warn!(target: "easytier", "清理已结束的子进程（{status}）");
                guard.take();
            }
            Err(e) => {
                tracing::warn!(target: "easytier", "try_wait：{e}，重置状态");
                guard.take();
            }
        }
    }

    let resolved = config::resolve_default_tierflow().map_err(|e| e.to_string())?;
    if !resolved.easytier_config_path.exists() {
        return Err(format!(
            "EasyTier 配置文件不存在: {:?}",
            resolved.easytier_config_path
        ));
    }

    let bin = resolve_easytier_binary(&resolved).map_err(|e| e)?;
    tracing::info!(target: "easytier", "使用 {:?} 加载 {:?}", bin, resolved.easytier_config_path);

    let mut cmd = build_command(&bin, &resolved.easytier_config_path);
    cmd.stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::inherit())
        .stderr(std::process::Stdio::inherit());

    let child = cmd.spawn().map_err(|e| format!("启动 easytier-core 失败: {e}"))?;
    *guard = Some(child);
    drop(guard);

    tokio::time::sleep(Duration::from_millis(450)).await;
    if let Err(e) = sync_apply_policy_routes_from_disk() {
        tracing::warn!(target: "tierflow", "启动后安装策略路由失败（可稍后在界面手动「应用路由」）: {e}");
    }

    Ok(())
}

#[tauri::command]
async fn stop_easytier(state: tauri::State<'_, Arc<EasyTierState>>) -> Result<(), String> {
    if let Err(e) = sync_clear_policy_routes_from_disk() {
        tracing::warn!(target: "tierflow", "停止前清理策略路由: {e}");
    }

    let mut guard = state.runner.lock().await;
    if let Some(mut ch) = guard.take() {
        let _ = ch.kill().await;
    }
    Ok(())
}

#[tauri::command]
fn tierflow_bootstrap_info() -> Result<TierflowBootstrapInfo, String> {
    let r = config::resolve_default_tierflow().map_err(|e| e.to_string())?;
    let bin = resolve_easytier_binary(&r).map_err(|e| e)?;
    Ok(TierflowBootstrapInfo {
        tierflow_file: r.tierflow_file.display().to_string(),
        easytier_config: r.easytier_config_path.display().to_string(),
        easytier_binary: bin.display().to_string(),
    })
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ConfigEditorLoaded {
    tierflow_file: String,
    /// 磁盘上的 `tierflow.toml` 原文（含注释）；「配置文件」页亦通过独立接口拉取同源数据。
    tierflow_toml_body: String,
    tierflow: TierflowFormFields,
    easytier_resolved_path: String,
    easytier_file_exists: bool,
    easytier_toml: Option<String>,
}

/// 从磁盘读取 `tierflow.toml`、解析路径并尽可能读取实例 TOML（供编辑器与预览共用）。
fn load_config_from_disk_inner() -> Result<ConfigEditorLoaded, String> {
    let path = config::discover_tierflow_toml_path().map_err(|e| e.to_string())?;
    let tierflow_toml_body =
        std::fs::read_to_string(&path).map_err(|e| format!("读取 tierflow.toml: {e}"))?;
    let doc: config::TierflowTomlDoc =
        toml::from_str(&tierflow_toml_body).map_err(|e| format!("解析 tierflow.toml: {e}"))?;
    let resolved =
        config::resolved_tierflow_from_doc(&path, &doc).map_err(|e| e.to_string())?;
    let exists = resolved.easytier_config_path.exists();
    let easytier_toml = if exists {
        Some(
            std::fs::read_to_string(&resolved.easytier_config_path)
                .map_err(|e| format!("读取 EasyTier 配置: {e}"))?,
        )
    } else {
        None
    };
    Ok(ConfigEditorLoaded {
        tierflow_file: path.display().to_string(),
        tierflow_toml_body,
        tierflow: (&doc).into(),
        easytier_resolved_path: resolved.easytier_config_path.display().to_string(),
        easytier_file_exists: exists,
        easytier_toml,
    })
}

#[tauri::command]
fn config_load_editor() -> Result<ConfigEditorLoaded, String> {
    load_config_from_disk_inner()
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ConfigDiskPreview {
    tierflow_file: String,
    tierflow_toml_body: String,
    easytier_resolved_path: String,
    easytier_file_exists: bool,
    easytier_toml: Option<String>,
}

/// 仅用于「配置文件」页：从磁盘读取当前生效文件正文，不修改编辑页状态（由前端单独拉取）。
#[tauri::command]
fn config_load_disk_preview() -> Result<ConfigDiskPreview, String> {
    let b = load_config_from_disk_inner()?;
    Ok(ConfigDiskPreview {
        tierflow_file: b.tierflow_file,
        tierflow_toml_body: b.tierflow_toml_body,
        easytier_resolved_path: b.easytier_resolved_path,
        easytier_file_exists: b.easytier_file_exists,
        easytier_toml: b.easytier_toml,
    })
}

#[tauri::command]
fn config_save_tierflow(tierflow: TierflowFormFields) -> Result<(), String> {
    if tierflow.easytier_config_path.trim().is_empty() {
        return Err("EasyTier 配置路径不能为空".into());
    }
    let path = config::discover_tierflow_toml_path().map_err(|e| e.to_string())?;
    let doc = tierflow.to_doc();
    config::save_tierflow_doc(&path, &doc).map_err(|e| e.to_string())
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct TierflowEasytierSave {
    easytier_config_path: String,
    easytier_core_bin: Option<String>,
}

/// 仅更新 `tierflow.toml` 中的 EasyTier 配置路径与核心二进制路径，不改动 `[tierflow.policy]`。
#[tauri::command]
fn config_save_tierflow_easytier(patch: TierflowEasytierSave) -> Result<(), String> {
    if patch.easytier_config_path.trim().is_empty() {
        return Err("EasyTier 配置路径不能为空".into());
    }
    let path = config::discover_tierflow_toml_path().map_err(|e| e.to_string())?;
    let mut doc = config::load_tierflow_doc(&path).map_err(|e| e.to_string())?;
    doc.tierflow.easytier_config_path = patch.easytier_config_path.trim().to_string();
    doc.tierflow.easytier_core_bin = patch
        .easytier_core_bin
        .as_ref()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    config::save_tierflow_doc(&path, &doc).map_err(|e| e.to_string())
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct TierflowPolicySave {
    policy_rules: Vec<config::PolicyRuleRowForm>,
    policy_route_gateway: Option<String>,
    #[serde(default)]
    policy_dns_geo: config::PolicyDnsGeoForm,
}

/// 仅更新 `tierflow.toml` 中的 `[tierflow.policy]`，不改动路径与核心程序字段。
#[tauri::command]
fn config_save_tierflow_policy(patch: TierflowPolicySave) -> Result<(), String> {
    let path = config::discover_tierflow_toml_path().map_err(|e| e.to_string())?;
    let mut doc = config::load_tierflow_doc(&path).map_err(|e| e.to_string())?;
    doc.tierflow.policy = config::tierflow_policy_from_parts(
        &patch.policy_rules,
        &patch.policy_route_gateway,
        &patch.policy_dns_geo,
    );
    config::save_tierflow_doc(&path, &doc).map_err(|e| e.to_string())
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PolicyEvalOut {
    ip: String,
    action: String,
}

#[tauri::command]
fn policy_eval_ip(ip: String) -> Result<PolicyEvalOut, String> {
    let trimmed = ip.trim();
    let ip_addr: std::net::IpAddr =
        trimmed.parse().map_err(|_| format!("无法解析 IP: `{trimmed}`"))?;
    let path = config::discover_tierflow_toml_path().map_err(|e| e.to_string())?;
    let doc = config::load_tierflow_doc(&path).map_err(|e| e.to_string())?;
    let action = config::policy_evaluate(&doc, ip_addr)?;
    let action_s = match action {
        crate::policy::rule::Action::Proxy => "proxy".to_string(),
        crate::policy::rule::Action::Direct => "direct".to_string(),
    };
    Ok(PolicyEvalOut {
        ip: trimmed.to_string(),
        action: action_s,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PolicyDomainEvalOut {
    domain: String,
    action: String,
    resolved_ipv4: Vec<String>,
    detail: String,
}

#[tauri::command]
fn policy_eval_domain(domain: String) -> Result<PolicyDomainEvalOut, String> {
    let trimmed = domain.trim().to_string();
    if trimmed.is_empty() {
        return Err("域名为空".into());
    }
    let path = config::discover_tierflow_toml_path().map_err(|e| e.to_string())?;
    let doc = config::load_tierflow_doc(&path).map_err(|e| e.to_string())?;
    let parent = path
        .parent()
        .map(|p| p.to_path_buf())
        .unwrap_or_else(|| PathBuf::from("."));
    let r = config::policy_evaluate_domain(&doc, &parent, &trimmed)?;
    let action_s = match r.action {
        crate::policy::rule::Action::Proxy => "proxy".to_string(),
        crate::policy::rule::Action::Direct => "direct".to_string(),
    };
    Ok(PolicyDomainEvalOut {
        domain: trimmed,
        action: action_s,
        resolved_ipv4: r.resolved_ipv4,
        detail: r.detail,
    })
}

#[tauri::command]
fn config_save_easytier(content: String) -> Result<(), String> {
    let resolved = config::resolve_default_tierflow().map_err(|e| e.to_string())?;
    if let Some(parent) = resolved.easytier_config_path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("创建目录失败: {e}"))?;
    }
    std::fs::write(&resolved.easytier_config_path, content.as_bytes())
        .map_err(|e| format!("写入 EasyTier 配置失败: {e}"))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct EasytierDownloadArgs {
    tag: String,
}

/// 枚举 EasyTier/EasyTier GitHub Release（草稿已过滤），便于 UI 下拉选择版本。
#[tauri::command]
async fn easytier_list_releases(
    limit: Option<usize>,
) -> Result<Vec<easytier::releases::ReleaseListItem>, String> {
    easytier::releases::list_releases(limit.unwrap_or(24)).await
}

/// 下载所选 tag 的平台 zip，解压 `easytier-core` 至 `tierflow.toml` 同级的 `bin/` 目录。
#[tauri::command]
async fn easytier_download_core_install(
    args: EasytierDownloadArgs,
) -> Result<easytier::releases::EasytierInstallDone, String> {
    easytier::releases::download_install_tag(args.tag).await
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let _ = tracing_subscriber::registry()
        .with(EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")))
        .with(tracing_subscriber::fmt::layer())
        .try_init();

    let et_state = Arc::new(EasyTierState {
        runner: Mutex::new(None),
    });

    tauri::Builder::default()
        .manage(et_state)
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            start_easytier,
            stop_easytier,
            easytier_started,
            tierflow_bootstrap_info,
            config_load_editor,
            config_load_disk_preview,
            config_save_tierflow,
            config_save_tierflow_easytier,
            config_save_tierflow_policy,
            config_save_easytier,
            easytier_list_releases,
            easytier_download_core_install,
            policy_eval_ip,
            policy_eval_domain,
            policy_routes_apply,
            policy_routes_clear,
        ])
        .run(tauri::generate_context!())
        .expect("error while running TierFlow");
}
