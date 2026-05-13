use std::net::IpAddr;

use super::rule::{Action, Rule};

/// 基于 CIDR 列表的最长匹配之前策略：末条规则优先（便于 UI 调整顺序时可改为显式优先级）。
#[derive(Debug, Default, Clone)]
pub struct PolicyEngine {
    rules: Vec<(Rule, Action)>,
}

impl PolicyEngine {
    pub fn from_rules(rules: Vec<(Rule, Action)>) -> Self {
        Self { rules }
    }

    /// 无匹配时默认直连，避免误伤整网。
    pub fn evaluate(&self, ip: IpAddr) -> Action {
        self.rules
            .iter()
            .rev()
            .find(|(r, _)| r.matches(ip))
            .map(|(_, a)| *a)
            .unwrap_or(Action::Direct)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    #[test]
    fn cidr_proxy_default_direct() {
        let engine = PolicyEngine::from_rules(vec![(
            Rule::Cidr(ipnet::IpNet::from_str("203.0.113.0/24").unwrap()),
            Action::Proxy,
        )]);
        assert_eq!(
            engine.evaluate("203.0.113.1".parse().unwrap()),
            Action::Proxy
        );
        assert_eq!(
            engine.evaluate("198.51.100.1".parse().unwrap()),
            Action::Direct
        );
    }
}
