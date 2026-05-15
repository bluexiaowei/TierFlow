---
name: TierFlow EasyTier 规范落地
overview: 按计划分阶段实现 Tauri v2 + React 桌面端；通过子进程拉起 easytier-core，tierflow.toml 承载路径与 CIDR 策略；路由安装与 DNS 规则随后续 Phase 落地。
todos:
  - id: scaffold-tauri-react
    content: 初始化 Tauri v2 + React/Vite；目录 src-tauri + src-web，tauri 与 Cargo 包名对齐
    status: completed
  - id: spike-easytier-exit-clash
    content: Phase 1：以子进程 + 官方 TOML 配置联调双虚拟 IP 与出口经 Clash SOCKS 127.0.0.1:7897（对照仓库 configs/*.example.toml 与上游文档）
    status: in_progress
  - id: rust-modules-layout
    content: easytier/ policy/ forward/ platform/ 模块骨架 + tierflow.toml 中 [tierflow.policy] 解析并接入 PolicyEngine
    status: in_progress
  - id: policy-routes-desktop
    content: Phase 2：PolicyEngine 驱动 Linux/Windows/macOS 路由安装/清理；route_gateway + 启停联动；崩溃恢复策略仍待细化
    status: in_progress
  - id: dns-domain-rules
    content: 域名+DNS：[tierflow.policy.dns_geo] 解析 IPv4 + 中国大陆表粗略分流（桌面仍无劫持 DNS）；与 PolicyEngine/CIDR、路由安装的关系见 plan
    status: in_progress
  - id: react-ui-phase3
    content: Phase 3：仪表盘日志、规则深化、系统托盘开关（当前已有配置三页 + CIDR UI）
    status: in_progress
  - id: packaging-mobile
    content: Phase 4：桌面安装包与各平台权限文档；Android VpnService+JNI；iOS 暂缓
    status: pending
isProject: false
---

# TierFlow：EasyTier 策略路由客户端实施计划

## 仓库当前进度（2026-05）

已实现（可运行、可提交）：

- **工程骨架**：Tauri v2 + React（`src-tauri/`、`src-web/`），侧栏主导航：运行概览 / 配置编辑 / 配置文件。
- **配置**：`tierflow.toml` — `easytier_config_path`、`easytier_core_bin`；**`[tierflow.policy]`** 与 UI 同步；保存接口分为 `config_save_tierflow_easytier`（仅路径/核心）与 `config_save_tierflow_policy`（仅策略），另有 `config_save_tierflow` 全量写入（备用）。
- **DNS 境内外分流（初版）**：`[tierflow.policy.dns_geo]` 启用后：本机 DNS 解析域名得到 IPv4，在手写 CIDR 均未判为 proxy 时，对照内置或自定义 **`data/china-ipv4.txt`** 风格列表判定境外 → proxy。命令 `policy_eval_domain`、分流策略页 UI 可调；**不改变**操作系统 DNS，也**不从 DNS 自动生成**静态路由。
- **EasyTier**：子进程 `easytier-core --config-file`，含 GitHub Release 下载解压至 `bin/`；示例见 `configs/easytier.client.example.toml`、`configs/easytier.exit.example.toml`。
- **路由（Phase 2 部分落地）**：`[tierflow.policy] route_gateway`（IPv4 下一跳）+ `action = "proxy"` 的 IPv4 CIDR → `platform/*` 安装/删除系统路由；启动 easytier 后延迟安装、停止前清理；配置页可手动「应用/清除系统路由」。需管理员/root 或等价权限。
- **未完成**：未将 `easytier` 以 **Git crate** 嵌入（避免 Windows 上 protoc/LLVM/7z 工具链）；**崩溃后路由残留**的恢复策略仍待产品化；无 DNS 劫持与托盘。

## 现状与前提（已更新）

- 源码已落地于本仓库；Phase 1 **验证 Clash 出口**仍依赖你在真实 VPS/本机按示例 TOML 联调并在本文档或 issue 记录结论。
- 文档中的 Rust 示例（如 `InstanceConfig::builder()`）需与 **上游 EasyTier 当前配置枚举**对照；本项目默认以 **`easytier-core` + TOML 文件** 为真源。
- **iOS** 暂缓；**Android** 按 Phase 4。

## 目标架构（与文档一致）

```mermaid
flowchart TB
  subgraph clientA [Client_A]
    Apps[Applications]
    Policy[PolicyEngine]
    RouteOrTun[Routes_or_Tunnel]
    ET_A[EasyTier_instance]
    Apps --> RouteOrTun
    RouteOrTun --> Policy
    Policy -->|"match_Proxy"| ET_A
    Policy -->|"match_Direct"| Uplink[Physical_uplink]
  end
  subgraph exitB [Exit_B]
    ET_B[EasyTier_proxy_mode]
    Clash[Clash_mihomo_SOCKS]
    WAN[Internet]
    ET_B --> Clash --> WAN
  end
  ET_A -->|"encrypted_tunnel"| ET_B
```

**桌面分流演进**（保持不变）：

1. **路由级分流**优先：`proxy` 动作的 CIDR 安装经 EasyTier 虚接口的路由（Phase 2 实现 `platform/*`）。
2. **单 TUN 用户态拆包**：不纳入 v1 承诺。
3. **域名规则**：DNS 拦截/缓存 → IP 集合 → 引擎（单独里程碑）。

## 目录与 Cargo 布局

- `src-tauri/`：Tauri 命令、`easytier` 子进程、`config`、`policy`、`platform`、`forward`。
- `src-web/`：React + Vite。
- 可选后续：根 workspace 拆分 `tierflow-core` crate（现为单包亦可）。

## 分阶段交付

### Phase 1：核心原型

- [x] Tauri + React 骨架、`tierflow.toml` 发现与保存。
- [x] `easytier-core` 子进程启动/停止；示例配置与 Release 下载器。
- [ ] **闭环验证**：客户端↔出口虚 IP，`exit_nodes`/`proxy_*`（按上游文档）与 **127.0.0.1:7897 SOCKS** — 记录在 `configs/` README 或本文件「验证纪要」小节（待补）。

### Phase 2：策略路由

- [x] `PolicyEngine`（CIDR，末条覆盖式匹配）。
- [x] `tierflow.toml` 策略段落与 UI 编辑；`route_gateway` 与「应用/清除系统路由」。
- [x] **`platform/linux|windows|macos`**：`install_proxy_routes` / `remove_proxy_routes`；**进程退出前清理**；启动后尝试安装（无网关或无私网 CIDR 则跳过）。
- [ ] **崩溃恢复**：应用异常退出后路由残留的安装/清理策略（例如下次启动对比、或持久化已安装集合）。

### Phase 3：图形界面

- [x] 配置编辑 / 配置文件分栏、简体中文。
- [ ] 运行仪表盘（日志摘录、更清晰的状态）、托盘快速开关。

### Phase 4：多平台打包

- Windows / Linux / macOS / Android（VpnService）；iOS 暂缓 — 仍为计划项。

## 风险与待验证项

- **出口 ↔ Clash**：须用当前 EasyTier TOML 实测；若 SOCKS 端口不可用，可考虑 `forward/tcp_proxy.rs` 薄转发，避免与上游 TcpProxy 重复 NAT。
- **UDP**： SOCKS + 上游 UDP 网关组合单独记实测结论。
- **进程规则**：Windows 高风险；v1 不包含（与默认选项一致）。

## 执行方默认选项摘要

（与原文档一致：路由级分流、v1 手工 CIDR、DNS 侧域名、简体中文、本地 TOML、无远程下发、无商用签名首发等 — 详见上文各 Phase。）

### tierflow.toml 策略格式示例

```toml
[tierflow]
easytier_config_path = "configs/easytier.client.example.toml"

[tierflow.policy]
# 桌面静态路由下一跳（IPv4），例如 EasyTier 隧道侧网关；仅在与下方 ≥1 条 proxy 的 IPv4 CIDR 同时存在时参与 `route add`
route_gateway = "10.144.144.1"

[[tierflow.policy.rules]]
cidr = "10.144.144.0/24"
action = "proxy"

[[tierflow.policy.rules]]
cidr = "0.0.0.0/0"
action = "direct"

# 可选：DNS 解析后按大陆 IPv4 表自动判境外走 proxy（详见仓库实现说明）
[tierflow.policy.dns_geo]
enabled = true
# china_ipv4_file = "data/china-ipv4.txt"
```

多条匹配时：**列表中越靠后的规则优先**；无匹配视为 `direct`。**`dns_geo`** 仅在「所有解析 IP 经 CIDR 引擎均为直连」时参与。

## 文档维护

- 本文件随迭代更新「仓库当前进度」与 frontmatter **todos** 状态。
- 用户规则：Git 提交说明使用 **中文**。
