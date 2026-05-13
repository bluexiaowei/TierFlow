mod config;
pub mod easytier;
pub mod forward;
pub mod platform;
pub mod policy;

use std::sync::Arc;

use easytier::runner::{build_command, resolve_easytier_binary};
use serde::Serialize;
use tokio::process::Child;
use tokio::sync::Mutex;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};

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
    Ok(())
}

#[tauri::command]
async fn stop_easytier(state: tauri::State<'_, Arc<EasyTierState>>) -> Result<(), String> {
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
        ])
        .run(tauri::generate_context!())
        .expect("error while running TierFlow");
}
