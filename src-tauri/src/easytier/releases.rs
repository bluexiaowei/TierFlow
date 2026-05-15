//! 从 EasyTier/EasyTier GitHub Release 枚举版本并下载、解压 **`easytier-core`** 至仓库根旁的 `bin/`。

use std::io::{Cursor, Read};
use std::path::{Path, PathBuf};

use reqwest::Client;
use serde::{Deserialize, Serialize};
use zip::ZipArchive;

use crate::config;

const GH_REPO_RELEASES: &str = "https://api.github.com/repos/EasyTier/EasyTier/releases";
/// GitHub REST 要求有意义的 User-Agent，否则可能返回 403。
const HTTP_USER_AGENT: &str =
    concat!(env!("CARGO_PKG_NAME"), "/", env!("CARGO_PKG_VERSION"), " (tierflow)");

#[derive(Debug, Deserialize)]
struct GhAsset {
    name: String,
    browser_download_url: String,
}

#[derive(Debug, Deserialize)]
struct GhRelease {
    tag_name: String,
    name: String,
    #[serde(default)]
    prerelease: bool,
    #[serde(default)]
    draft: bool,
    published_at: Option<String>,
    assets: Vec<GhAsset>,
}

#[derive(Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ReleaseListItem {
    pub tag: String,
    pub title: String,
    pub prerelease: bool,
    pub published_at: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EasytierInstallDone {
    pub installed_path: String,
}

fn http_client() -> Result<Client, String> {
    Client::builder()
        .user_agent(HTTP_USER_AGENT)
        .build()
        .map_err(|e| format!("初始化 HTTP 客户端失败: {e}"))
}

/// 压缩包前缀，与上游发布命名一致，例如 `easytier-windows-x86_64-{tag}.zip`。
fn platform_zip_prefix() -> Result<&'static str, String> {
    match (std::env::consts::OS, std::env::consts::ARCH) {
        ("windows", "x86_64") => Ok("easytier-windows-x86_64"),
        ("windows", "aarch64") => Ok("easytier-windows-arm64"),
        ("windows", "x86") => Ok("easytier-windows-i686"),
        ("linux", "x86_64") => Ok("easytier-linux-x86_64"),
        ("linux", "aarch64") => Ok("easytier-linux-aarch64"),
        ("macos", "aarch64") => Ok("easytier-macos-aarch64"),
        ("macos", "x86_64") => Ok("easytier-macos-x86_64"),
        (os, arch) => Err(format!(
            "当前平台暂未支持一键下载 zip：{os}-{arch}（请手动从 GitHub Release 解压）",
        )),
    }
}

fn easytier_exe_basename() -> &'static str {
    if cfg!(windows) {
        "easytier-core.exe"
    } else {
        "easytier-core"
    }
}

/// 在 Release zip 条目路径中判断是否为目标可执行文件。
fn zip_entry_matches_core_bin(entry_path: &str) -> bool {
    let normalized = entry_path.replace('\\', "/");
    let base = Path::new(&normalized)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if cfg!(windows) {
        base == "easytier-core.exe"
    } else {
        base == "easytier-core"
    }
}

/// 解压 zip 字节，`tierflow.toml` 所在目录的 `bin/` 下写入 easytier-core（覆盖已有同名文件）。
fn extract_easytier_core_from_zip(zip_bytes: &[u8]) -> Result<PathBuf, String> {
    let tf = config::discover_tierflow_toml_path().map_err(|e| e.to_string())?;
    let Some(parent) = tf.parent() else {
        return Err("无法推导 tierflow.toml 父目录".into());
    };
    let bin_dir = parent.join("bin");
    std::fs::create_dir_all(&bin_dir).map_err(|e| format!("创建 bin 目录失败: {e}"))?;

    let dest_name = easytier_exe_basename();
    let dest = bin_dir.join(dest_name);

    let cursor = Cursor::new(zip_bytes);
    let mut archive =
        ZipArchive::new(cursor).map_err(|e| format!("无法读取 zip（可能损坏）: {e}"))?;

    let mut extracted: Option<Vec<u8>> = None;
    for i in 0..archive.len() {
        let mut file = archive
            .by_index(i)
            .map_err(|e| format!("解压读取条目失败: {e}"))?;
        if file.is_dir() {
            continue;
        }
        let name = file.name().to_string();
        if !zip_entry_matches_core_bin(&name) {
            continue;
        }
        let mut buf = Vec::new();
        file
            .read_to_end(&mut buf)
            .map_err(|e| format!("解压读取二进制失败: {e}"))?;
        extracted = Some(buf);
        break;
    }

    let data =
        extracted.ok_or_else(|| "压缩包内未找到 easytier-core / easytier-core.exe".to_string())?;

    std::fs::write(&dest, data).map_err(|e| format!("写入二进制失败: {e}"))?;

    #[cfg(unix)]
    {
        use std::fs::Permissions;
        use std::os::unix::fs::PermissionsExt;
        let mode = Permissions::from_mode(0o755);
        std::fs::set_permissions(&dest, mode).map_err(|e| format!("设置可执行权限失败: {e}"))?;
    }

    Ok(dest)
}

/// 拉取最近若干条 Release；跳过 `draft`；若条目含大量草稿会多请求一页补满。
pub async fn list_releases(limit: usize) -> Result<Vec<ReleaseListItem>, String> {
    let client = http_client()?;
    let cap = limit.clamp(1, 50);
    // GitHub REST `per_page` 最大 100；略大于 cap 以避免草稿挤占首屏。
    let per_page = (cap.saturating_mul(2)).min(100).max(cap);

    let mut collected = Vec::<ReleaseListItem>::new();

    'pages: for page in 1u32..=3u32 {
        if collected.len() >= cap {
            break;
        }

        let url = format!("{GH_REPO_RELEASES}?per_page={per_page}&page={page}");
        let resp = client
            .get(&url)
            .send()
            .await
            .map_err(|e| format!("请求 GitHub API 失败: {e}\n若频次过高，请稍后再试或配置代理。"))?;

        let status = resp.status();
        if !status.is_success() {
            let body = resp.text().await.unwrap_or_default();
            return Err(format!(
                "GitHub API 返回 {status}: {body}\n请确认网络可访问 api.github.com。"
            ));
        }

        let page_items: Vec<GhRelease> = resp
            .json()
            .await
            .map_err(|e| format!("解析 GitHub Releases JSON 失败: {e}"))?;

        if page_items.is_empty() {
            break;
        }

        for rel in page_items {
            if rel.draft {
                continue;
            }
            collected.push(ReleaseListItem {
                tag: rel.tag_name,
                title: rel.name,
                prerelease: rel.prerelease,
                published_at: rel.published_at,
            });
            if collected.len() >= cap {
                break 'pages;
            }
        }
    }

    Ok(collected)
}

/// 下载指定 tag 的平台 zip，解压出 easytier-core 到 `tierflow.toml` 旁 `bin/`。
pub async fn download_install_tag(tag_name: String) -> Result<EasytierInstallDone, String> {
    let tag = tag_name.trim();
    if tag.is_empty() {
        return Err("版本 tag 不能为空".into());
    }

    let prefix = platform_zip_prefix()?.to_string();
    let tag_owned = tag.to_string();

    let client = http_client()?;

    let rel_url =
        reqwest::Url::parse(&format!("{GH_REPO_RELEASES}/tags/{tag_owned}",)).map_err(|e| {
            format!(
                "构造 Release URL 失败: {e}（tag={tag_owned}）。请使用形如 v2.6.4 的版本号。"
            )
        })?;

    let resp = client.get(rel_url).send().await.map_err(|e| {
        format!("请求 Release 详情失败 (tag={tag}): {e}\n请确认网络可访问 GitHub API。")
    })?;

    let status = resp.status();
    if status == reqwest::StatusCode::NOT_FOUND {
        return Err(format!("未找到该版本 Release: {}", tag_owned));
    }
    if !status.is_success() {
        let body = resp.text().await.unwrap_or_default();
        return Err(format!("GitHub API 返回 {status}: {body}"));
    }

    let rel: GhRelease = resp
        .json()
        .await
        .map_err(|e| format!("解析 Release JSON 失败 (tag={tag}): {e}"))?;

    let expected_zip = format!("{prefix}-{tag}.zip");

    let asset = rel.assets.iter().find(|a| a.name == expected_zip).or_else(|| {
        rel.assets
            .iter()
            .find(|a| a.name.starts_with(&prefix) && a.name.ends_with(".zip"))
    });

    let Some(asset) = asset else {
        return Err(format!(
            "该 Release 不包含当前平台的 zip（期望 `{expected_zip}` 或 `{prefix}-*.zip`）：{}",
            rel.tag_name
        ));
    };

    tracing::info!(target: "easytier", "下载 {} → 解压 {}", asset.browser_download_url, expected_zip);

    let zip_resp = client
        .get(&asset.browser_download_url)
        .send()
        .await
        .map_err(|e| format!("下载 zip 失败: {e}"))?;

    let zst = zip_resp.status();
    if !zst.is_success() {
        let body = zip_resp.text().await.unwrap_or_default();
        return Err(format!("下载 zip 失败 HTTP {zst}: {body}"));
    }

    let bytes = zip_resp
        .bytes()
        .await
        .map_err(|e| format!("读取 zip 字节失败: {e}"))?;
    let bytes_vec = bytes.to_vec();

    let dest = tokio::task::spawn_blocking(move || extract_easytier_core_from_zip(&bytes_vec))
        .await
        .map_err(|e| format!("解压任务崩溃: {e}"))??;

    Ok(EasytierInstallDone {
        installed_path: dest.display().to_string(),
    })
}
