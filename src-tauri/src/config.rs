//! TierFlow 顶层配置：`tierflow.toml`（与 EasyTier 实例配置的 Toml schema 分开）。

use std::net::{IpAddr, Ipv4Addr};
use std::path::{Path, PathBuf};
use std::str::FromStr;

use anyhow::Context;
use serde::{Deserialize, Serialize};

use crate::policy::engine::PolicyEngine;
use crate::policy::rule::{Action, Rule};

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
    /// Phase 2 桌面路由将消费其中 `action = "proxy"` 的 CIDR；当前仅解析 / 预览。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub policy: Option<TierflowPolicyToml>,
}

/// `tierflow.toml` 中的 `[tierflow.policy]`，`[[tierflow.policy.rules]]`。
#[derive(Debug, Deserialize, Serialize, Clone, Default)]
pub struct TierflowPolicyToml {
    #[serde(default)]
    pub rules: Vec<TierflowPolicyRuleToml>,
    /// 安装静态路由时的下一跳（通常为出口/网关虚 IP，如 `10.144.144.1`）。仅 IPv4。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub route_gateway: Option<String>,
    /// 「解析域名 → 中国大陆 IPv4 直连，否则 tunnel」的补充逻辑（手写 CIDR 仍优先）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dns_geo: Option<TierflowPolicyDnsGeoToml>,
}

/// `[tierflow.policy.dns_geo]`：与科学上网类似的「境内外」粗略分流（依赖 DNS 与被解析 IPv4）。
#[derive(Debug, Deserialize, Serialize, Clone, Default)]
pub struct TierflowPolicyDnsGeoToml {
    #[serde(default)]
    pub enabled: bool,
    /// 可选。相对 `tierflow.toml` 所在目录的路径；省略则使用程序内置快照。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub china_ipv4_file: Option<String>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct TierflowPolicyRuleToml {
    pub cidr: String,
    pub action: PolicyActionToml,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum PolicyActionToml {
    Proxy,
    Direct,
}

/// Tauri / 前端交互用的表单字段（JSON camelCase）。
#[derive(Debug, Deserialize, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct TierflowFormFields {
    pub easytier_config_path: String,
    pub easytier_core_bin: Option<String>,
    #[serde(default)]
    pub policy_rules: Vec<PolicyRuleRowForm>,
    /// 与 `[tierflow.policy] route_gateway` 对应。
    #[serde(default)]
    pub policy_route_gateway: Option<String>,
    #[serde(default)]
    pub policy_dns_geo: PolicyDnsGeoForm,
}

/// 分流策略页的 DNS 境内外选项（写入 `[tierflow.policy.dns_geo]`）。
#[derive(Debug, Deserialize, Serialize, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct PolicyDnsGeoForm {
    #[serde(default)]
    pub enabled: bool,
    pub china_ipv4_file: Option<String>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct PolicyRuleRowForm {
    pub cidr: String,
    pub action: PolicyActionToml,
}

/// 由编辑器字段构建 `[tierflow.policy]`（全部为默认则 `None`，不写该段）。
pub fn tierflow_policy_from_parts(
    policy_rules: &[PolicyRuleRowForm],
    policy_route_gateway: &Option<String>,
    policy_dns_geo: &PolicyDnsGeoForm,
) -> Option<TierflowPolicyToml> {
    let rules: Vec<TierflowPolicyRuleToml> = policy_rules
        .iter()
        .map(|row| TierflowPolicyRuleToml {
            cidr: row.cidr.trim().to_string(),
            action: row.action,
        })
        .filter(|r| !r.cidr.is_empty())
        .collect();

    let route_gateway = policy_route_gateway
        .as_ref()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());

    let dns_geo_toml = if policy_dns_geo.enabled {
        Some(TierflowPolicyDnsGeoToml {
            enabled: true,
            china_ipv4_file: policy_dns_geo
                .china_ipv4_file
                .as_ref()
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty()),
        })
    } else {
        None
    };

    if rules.is_empty() && route_gateway.is_none() && dns_geo_toml.is_none() {
        None
    } else {
        Some(TierflowPolicyToml {
            rules,
            route_gateway,
            dns_geo: dns_geo_toml,
        })
    }
}

impl TierflowFormFields {
    pub fn to_doc(&self) -> TierflowTomlDoc {
        let policy = tierflow_policy_from_parts(
            &self.policy_rules,
            &self.policy_route_gateway,
            &self.policy_dns_geo,
        );

        TierflowTomlDoc {
            tierflow: TierflowRootEditable {
                easytier_config_path: self.easytier_config_path.trim().to_string(),
                easytier_core_bin: self
                    .easytier_core_bin
                    .as_ref()
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty()),
                policy,
            },
        }
    }
}

impl From<&TierflowTomlDoc> for TierflowFormFields {
    fn from(d: &TierflowTomlDoc) -> Self {
        let policy_rules = d
            .tierflow
            .policy
            .as_ref()
            .map(|p| {
                p.rules
                    .iter()
                    .map(|r| PolicyRuleRowForm {
                        cidr: r.cidr.clone(),
                        action: r.action,
                    })
                    .collect()
            })
            .unwrap_or_default();
        Self {
            easytier_config_path: d.tierflow.easytier_config_path.clone(),
            easytier_core_bin: d.tierflow.easytier_core_bin.clone(),
            policy_rules,
            policy_route_gateway: d
                .tierflow
                .policy
                .as_ref()
                .and_then(|p| p.route_gateway.clone()),
            policy_dns_geo: d
                .tierflow
                .policy
                .as_ref()
                .and_then(|p| p.dns_geo.as_ref())
                .map(|g| PolicyDnsGeoForm {
                    enabled: g.enabled,
                    china_ipv4_file: g.china_ipv4_file.clone(),
                })
                .unwrap_or_default(),
        }
    }
}

/// 由磁盘上的 `tierflow` 段落构建 [`PolicyEngine`]；任一 CIDR 非法则报错。
pub fn policy_engine_from_tierflow(doc: &TierflowTomlDoc) -> Result<PolicyEngine, String> {
    let rules = doc
        .tierflow
        .policy
        .as_ref()
        .map(|p| p.rules.as_slice())
        .unwrap_or(&[]);
    let mut out = Vec::new();
    for (i, row) in rules.iter().enumerate() {
        let cidr = row.cidr.trim();
        if cidr.is_empty() {
            continue;
        }
        let net = ipnet::IpNet::from_str(cidr)
            .map_err(|e| format!("tierflow.policy.rules[{}]: 无效 CIDR `{cidr}`: {e}", i + 1))?;
        let action = match row.action {
            PolicyActionToml::Proxy => Action::Proxy,
            PolicyActionToml::Direct => Action::Direct,
        };
        out.push((Rule::Cidr(net), action));
    }
    Ok(PolicyEngine::from_rules(out))
}

/// 对 IP 套用当前 `tierflow.toml` 中的策略。
pub fn policy_evaluate(doc: &TierflowTomlDoc, ip: IpAddr) -> Result<Action, String> {
    let engine = policy_engine_from_tierflow(doc)?;
    Ok(engine.evaluate(ip))
}

#[derive(Debug, Clone)]
pub struct PolicyDomainEval {
    pub action: Action,
    pub resolved_ipv4: Vec<String>,
    pub detail: String,
}

/// 解析域名后对流量走向做试探：**手写 CIDR 优先**，否则在启用 `[tierflow.policy.dns_geo]` 时根据大陆 IPv4 表粗略判定。
pub fn policy_evaluate_domain(
    doc: &TierflowTomlDoc,
    tierflow_toml_parent: &Path,
    raw_host: &str,
) -> Result<PolicyDomainEval, String> {
    let host = raw_host.trim().trim_end_matches('.');
    if host.is_empty() {
        return Err("域名为空".into());
    }

    let engine = policy_engine_from_tierflow(doc)?;
    let addrs =
        crate::policy::dns_geo::lookup_host_addrs(host).map_err(|e| format!("DNS: {e}"))?;

    for addr in &addrs {
        if engine.evaluate(*addr) == Action::Proxy {
            let v4: Vec<String> = addrs
                .iter()
                .filter_map(|a| match a {
                    IpAddr::V4(v) => Some(v.to_string()),
                    IpAddr::V6(_) => None,
                })
                .collect();
            return Ok(PolicyDomainEval {
                action: Action::Proxy,
                resolved_ipv4: v4,
                detail:
                    "至少一个解析 IP 命中手写 CIDR（proxy）；DNS 境内外分流不参与覆盖该结果。".into(),
            });
        }
    }

    let dns_geo_on = doc
        .tierflow
        .policy
        .as_ref()
        .and_then(|p| p.dns_geo.as_ref())
        .is_some_and(|g| g.enabled);

    let v4_list: Vec<Ipv4Addr> = addrs
        .iter()
        .filter_map(|a| match a {
            IpAddr::V4(v) => Some(*v),
            IpAddr::V6(_) => None,
        })
        .collect();

    if !dns_geo_on {
        return Ok(PolicyDomainEval {
            action: Action::Direct,
            resolved_ipv4: v4_list.iter().map(|v| v.to_string()).collect(),
            detail: "未启用 [tierflow.policy.dns_geo]；手写规则下均为直连。".into(),
        });
    }

    let tbl = crate::policy::dns_geo::load_china_table_for_policy(
        tierflow_toml_parent,
        doc.tierflow
            .policy
            .as_ref()
            .and_then(|p| p.dns_geo.as_ref())
            .and_then(|g| g.china_ipv4_file.as_deref()),
    )?;

    if v4_list.is_empty() {
        return Ok(PolicyDomainEval {
            action: Action::Direct,
            resolved_ipv4: vec![],
            detail: format!(
                "仅解析到 IPv6 或无地址；当前仅以 IPv4 + 大陆表分流，此处保守按直连处理（原始记录 {:?}）。",
                addrs
            ),
        });
    }

    let foreign = v4_list
        .iter()
        .any(|ip| !tbl.ipv4_is_mainland_china(*ip));

    if foreign {
        Ok(PolicyDomainEval {
            action: Action::Proxy,
            resolved_ipv4: v4_list.iter().map(|v| v.to_string()).collect(),
            detail: "启用 dns_geo：存在非大陆 IPv4，按「境外走隧道」判定为 proxy。".into(),
        })
    } else {
        Ok(PolicyDomainEval {
            action: Action::Direct,
            resolved_ipv4: v4_list.iter().map(|v| v.to_string()).collect(),
            detail: "启用 dns_geo：全部解析到的 IPv4 落在大陆表内，按直连处理。".into(),
        })
    }
}

/// `action = proxy` 的 IPv4 CIDR（用于系统路由）；跳过 IPv6 并在日志中提示。
pub fn policy_proxy_ipv4_nets(doc: &TierflowTomlDoc) -> Result<Vec<ipnet::IpNet>, String> {
    let rules = doc
        .tierflow
        .policy
        .as_ref()
        .map(|p| p.rules.as_slice())
        .unwrap_or(&[]);
    let mut out = Vec::new();
    for row in rules {
        if row.action != PolicyActionToml::Proxy {
            continue;
        }
        let cidr = row.cidr.trim();
        if cidr.is_empty() {
            continue;
        }
        let net = ipnet::IpNet::from_str(cidr)
            .map_err(|e| format!("tierflow.policy 路由: 无效 CIDR `{cidr}`: {e}"))?;
        if net.addr().is_ipv4() {
            out.push(net);
        } else {
            tracing::warn!(target: "tierflow", "policy: 跳过 IPv6 路由 {cidr}（当前仅实现 IPv4 系统路由）");
        }
    }
    Ok(out)
}

/// `[tierflow.policy]` 中的 `route_gateway`，须为 IPv4。
pub fn policy_route_gateway_ipv4(doc: &TierflowTomlDoc) -> Option<std::net::Ipv4Addr> {
    let s = doc.tierflow.policy.as_ref()?.route_gateway.as_ref()?;
    let t = s.trim();
    if t.is_empty() {
        return None;
    }
    match t.parse::<IpAddr>().ok()? {
        IpAddr::V4(v4) => Some(v4),
        IpAddr::V6(_) => {
            tracing::warn!(target: "tierflow", "route_gateway 须为 IPv4，已忽略: {t}");
            None
        }
    }
}

#[derive(Debug, Clone)]
pub struct ResolvedTierflow {
    pub tierflow_file: PathBuf,
    pub easytier_config_path: PathBuf,
    pub easytier_core_bin: Option<PathBuf>,
}

/// 由已载入的 `[tierflow]` 文档推导解析路径（写入、启动子进程等与之一致）。
pub fn resolved_tierflow_from_doc(path: &Path, doc: &TierflowTomlDoc) -> anyhow::Result<ResolvedTierflow> {
    let base = path.parent().unwrap_or_else(|| Path::new("."));
    let et_raw = doc.tierflow.easytier_config_path.trim();
    if et_raw.is_empty() {
        anyhow::bail!("easytier_config_path 不能为空");
    }
    let et = PathBuf::from(et_raw);
    let easytier_config_path = if et.is_absolute() {
        et
    } else {
        base.join(et)
    };

    let easytier_core_bin = doc
        .tierflow
        .easytier_core_bin
        .as_ref()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(|s| {
            let b = PathBuf::from(s);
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

pub fn resolve_tierflow_toml(path: &Path) -> anyhow::Result<ResolvedTierflow> {
    let doc = load_tierflow_doc(path)?;
    resolved_tierflow_from_doc(path, &doc)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn policy_engine_from_example_doc() {
        let doc = TierflowTomlDoc {
            tierflow: TierflowRootEditable {
                easytier_config_path: "x.toml".into(),
                easytier_core_bin: None,
                policy: Some(TierflowPolicyToml {
                    route_gateway: None,
                    dns_geo: None,
                    rules: vec![
                        TierflowPolicyRuleToml {
                            cidr: "10.10.10.0/24".into(),
                            action: PolicyActionToml::Direct,
                        },
                        TierflowPolicyRuleToml {
                            cidr: "10.10.10.50/32".into(),
                            action: PolicyActionToml::Proxy,
                        },
                    ],
                }),
            },
        };
        let engine =
            policy_engine_from_tierflow(&doc).expect("engine");
        // 同属 10/24，靠后的 /32 proxy 胜出
        let ip: IpAddr = "10.10.10.50".parse().unwrap();
        assert_eq!(engine.evaluate(ip), crate::policy::rule::Action::Proxy);
    }
}
