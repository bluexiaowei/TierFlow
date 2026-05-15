//! DNS 解析 + 中国大陆 IPv4 表，用于「大陆直连 / 境外走隧道」试探（非系统劫持 DNS）。
//!
//! 内置快照位于仓库根 `data/china-ipv4.txt`（来源：ISP/地理位置汇总列表，可自行更新）。

use std::collections::HashSet;
use std::net::{IpAddr, Ipv4Addr, ToSocketAddrs};
use std::path::{Path, PathBuf};
use std::str::FromStr;
use std::sync::OnceLock;

use ipnet::IpNet;

pub const EMBEDDED_CHINA_IPV4_LIST: &str =
    include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../data/china-ipv4.txt"));

static EMBEDDED_TABLE: OnceLock<ChinaIpv4Table> = OnceLock::new();

#[derive(Debug, Clone)]
pub struct ChinaIpv4Table {
    nets: Vec<IpNet>,
}

impl ChinaIpv4Table {
    /// 从「一行一个 CIDR」解析；忽略空行、`#` 起始的注释残余。
    pub fn parse(text: &str) -> Result<Self, String> {
        let mut nets = Vec::new();
        for (i, raw) in text.lines().enumerate() {
            let line = raw.split('#').next().unwrap_or("").trim();
            if line.is_empty() {
                continue;
            }
            let net =
                IpNet::from_str(line).map_err(|e| format!("第 {} 行 CIDR `{}` 无效: {e}", i + 1, line))?;
            match net {
                IpNet::V4(_) => nets.push(net),
                IpNet::V6(_) => {
                    tracing::warn!(target: "tierflow", "dns_geo: 跳过内置表中的 IPv6 行: {line}");
                }
            }
        }
        if nets.is_empty() {
            return Err("中国大陆 IPv4 表为空或未解析出任何前缀".into());
        }
        Ok(Self { nets })
    }

    pub fn embedded() -> &'static Self {
        EMBEDDED_TABLE.get_or_init(|| {
            ChinaIpv4Table::parse(EMBEDDED_CHINA_IPV4_LIST).expect(
                "随程序内置的 china-ipv4 表格式错误（构建或资源损坏）",
            )
        })
    }

    pub fn load_file(path: &Path) -> Result<Self, String> {
        let s = std::fs::read_to_string(path)
            .map_err(|e| format!("读取大陆 IPv4 列表 {:?}: {e}", path))?;
        Self::parse(&s)
    }

    pub fn ipv4_is_mainland_china(&self, ip: Ipv4Addr) -> bool {
        self.nets.iter().any(|n| match n {
            IpNet::V4(n4) => n4.contains(&ip),
            IpNet::V6(_) => false,
        })
    }
}

pub fn load_china_table_for_policy(
    tierflow_dir: &Path,
    custom_rel: Option<&str>,
) -> Result<ChinaIpv4Table, String> {
    match custom_rel.map(str::trim).filter(|s| !s.is_empty()) {
        None => Ok(ChinaIpv4Table::embedded().clone()),
        Some(rel) => {
            let p = resolve_under_tierflow_dir(tierflow_dir, rel)?;
            ChinaIpv4Table::load_file(&p)
        }
    }
}

fn resolve_under_tierflow_dir(base: &Path, rel_or_abs: &str) -> Result<PathBuf, String> {
    let p = PathBuf::from(rel_or_abs);
    Ok(if p.is_absolute() {
        p
    } else {
        base.join(p)
    })
}

pub fn lookup_host_addrs(hostname: &str) -> Result<Vec<IpAddr>, String> {
    let name = hostname.trim().trim_end_matches('.');
    if name.is_empty() {
        return Err("域名为空".into());
    }
    let spec = format!("{name}:0");
    let set: HashSet<IpAddr> = spec
        .to_socket_addrs()
        .map_err(|e| format!("DNS 解析 `{name}` 失败: {e}"))?
        .map(|sa| sa.ip())
        .collect();
    if set.is_empty() {
        return Err(format!("DNS 解析 `{name}` 未返回地址"));
    }
    Ok(set.into_iter().collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_china_list_nonempty() {
        let t = ChinaIpv4Table::parse(EMBEDDED_CHINA_IPV4_LIST).expect("parse");
        assert!(t.nets.len() > 100);
        assert!(t.ipv4_is_mainland_china(Ipv4Addr::new(1, 1, 8, 1)));
        assert!(!t.ipv4_is_mainland_china(Ipv4Addr::new(8, 8, 8, 8)));
    }
}
