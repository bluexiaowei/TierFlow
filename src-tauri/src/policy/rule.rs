use std::net::IpAddr;

/// 预留：域名与进程维度在桌面端能力与 Phase 规划中单独落地。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Rule {
    Cidr(ipnet::IpNet),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Proxy,
    Direct,
}

impl Rule {
    pub fn matches(&self, ip: IpAddr) -> bool {
        match self {
            Rule::Cidr(net) => net.contains(&ip),
        }
    }
}
