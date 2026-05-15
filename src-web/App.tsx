/**
 * TierFlow 主界面。
 * 样式类名统一为 `tf-*`；设计令牌见 `src-web/ui/tokens.css`，约定见 `src-web/ui/UI_CONVENTIONS.md`。
 */
import { useCallback, useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import "./App.css";

type BootstrapInfo = {
  tierflowFile: string;
  easytierConfig: string;
  easytierBinary: string;
};

type PolicyAction = "proxy" | "direct";

type PolicyRuleRowForm = {
  cidr: string;
  action: PolicyAction;
};

type PolicyDnsGeoForm = {
  /** 写入 [tierflow.policy.dns_geo].enabled */
  enabled: boolean;
  /** china_ipv4_file，相对 tierflow.toml 目录；嵌套 JSON 字段名 */
  chinaIpv4File: string | null;
};

type TierflowFields = {
  easytierConfigPath: string;
  easytierCoreBin: string | null;
  policyRules: PolicyRuleRowForm[];
  /** 与 `[tierflow.policy] route_gateway` 对应 */
  policyRouteGateway?: string | null;
  policyDnsGeo?: PolicyDnsGeoForm;
};

type EditorLoaded = {
  tierflowFile: string;
  tierflowTomlBody: string;
  tierflow: TierflowFields;
  easytierResolvedPath: string;
  easytierFileExists: boolean;
  easytierToml: string | null;
};

type GithubReleaseItem = {
  tag: string;
  title: string;
  prerelease: boolean;
  publishedAt: string | null;
};

type EasytierInstallResult = {
  installedPath: string;
};

type DiskPreviewLoaded = {
  tierflowFile: string;
  tierflowTomlBody: string;
  easytierResolvedPath: string;
  easytierFileExists: boolean;
  easytierToml: string | null;
};

type TabId = "overview" | "configure" | "configView";

/** 「配置编辑」内：EasyTier 与分流策略分栏 */
type ConfigureSubTabId = "easytier" | "policy";

function App() {
  const [tab, setTab] = useState<TabId>("overview");
  const [configureSubTab, setConfigureSubTab] =
    useState<ConfigureSubTabId>("easytier");
  const [bootstrap, setBootstrap] = useState<BootstrapInfo | null>(null);
  const [running, setRunning] = useState(false);
  const [message, setMessage] = useState<string>("");
  const [configMsg, setConfigMsg] = useState<string>("");

  const [editor, setEditor] = useState<EditorLoaded | null>(null);
  const [configLoading, setConfigLoading] = useState(false);
  const [easytierPathInput, setEasytierPathInput] = useState("");
  const [coreBinInput, setCoreBinInput] = useState("");
  const [easytierToml, setEasytierToml] = useState("");

  const [ghReleases, setGhReleases] = useState<GithubReleaseItem[]>([]);
  const [ghReleaseTag, setGhReleaseTag] = useState("");
  const [ghListLoading, setGhListLoading] = useState(false);
  const [ghDownloadBusy, setGhDownloadBusy] = useState(false);
  const [ghMsg, setGhMsg] = useState("");

  const [policyRules, setPolicyRules] = useState<PolicyRuleRowForm[]>([]);
  const [policyRouteGateway, setPolicyRouteGateway] = useState("");
  const [policyDnsGeo, setPolicyDnsGeo] = useState<{
    enabled: boolean;
    chinaIpv4File: string;
  }>({ enabled: false, chinaIpv4File: "" });
  const [policyProbeIp, setPolicyProbeIp] = useState("");
  const [policyEvalMsg, setPolicyEvalMsg] = useState("");
  const [policyProbeDomain, setPolicyProbeDomain] = useState("");
  const [policyDomainMsg, setPolicyDomainMsg] = useState("");
  const [policyRoutesBusy, setPolicyRoutesBusy] = useState(false);
  const [policyRoutesMsg, setPolicyRoutesMsg] = useState("");

  const [diskPreview, setDiskPreview] = useState<DiskPreviewLoaded | null>(
    null,
  );
  const [previewLoading, setPreviewLoading] = useState(false);
  const [previewMsg, setPreviewMsg] = useState("");

  const refreshBootstrap = useCallback(async () => {
    try {
      const p = await invoke<BootstrapInfo>("tierflow_bootstrap_info");
      setBootstrap(p);
      setMessage("");
    } catch (e) {
      setMessage(String(e));
    }
  }, []);

  const refreshRunning = useCallback(async () => {
    try {
      const s = await invoke<boolean>("easytier_started");
      setRunning(s);
    } catch {
      setRunning(false);
    }
  }, []);

  const loadEditor = useCallback(async () => {
    setConfigMsg("");
    setConfigLoading(true);
    try {
      const data = await invoke<EditorLoaded>("config_load_editor");
      setEditor(data);
      setEasytierPathInput(data.tierflow.easytierConfigPath);
      setCoreBinInput(data.tierflow.easytierCoreBin ?? "");
      setPolicyRules(
        Array.isArray(data.tierflow.policyRules)
          ? data.tierflow.policyRules
          : [],
      );
      setPolicyRouteGateway(
        (data.tierflow.policyRouteGateway ?? "").trim(),
      );
      const pg = data.tierflow.policyDnsGeo;
      setPolicyDnsGeo({
        enabled: Boolean(pg?.enabled),
        chinaIpv4File: (pg?.chinaIpv4File ?? "").trim(),
      });
      setPolicyRoutesMsg("");
      setEasytierToml(data.easytierToml ?? "");
    } catch (e) {
      setEditor(null);
      setConfigMsg(String(e));
    } finally {
      setConfigLoading(false);
    }
  }, []);

  const loadGithubReleases = useCallback(async () => {
    setGhMsg("");
    setGhListLoading(true);
    try {
      const list = await invoke<GithubReleaseItem[]>("easytier_list_releases", {
        limit: 30,
      });
      setGhReleases(list);
      const firstStable = list.find((r) => !r.prerelease);
      setGhReleaseTag(firstStable?.tag ?? list[0]?.tag ?? "");
    } catch (e) {
      setGhReleases([]);
      setGhReleaseTag("");
      setGhMsg(String(e));
    } finally {
      setGhListLoading(false);
    }
  }, []);

  const loadDiskPreview = useCallback(async () => {
    setPreviewMsg("");
    setPreviewLoading(true);
    try {
      const data = await invoke<DiskPreviewLoaded>("config_load_disk_preview");
      setDiskPreview(data);
    } catch (e) {
      setDiskPreview(null);
      setPreviewMsg(String(e));
    } finally {
      setPreviewLoading(false);
    }
  }, []);

  useEffect(() => {
    void refreshBootstrap();
    void refreshRunning();
  }, [refreshBootstrap, refreshRunning]);

  useEffect(() => {
    if (tab === "configure") {
      void loadEditor();
      void loadGithubReleases();
    } else if (tab === "configView") {
      void loadDiskPreview();
    }
  }, [tab, loadEditor, loadGithubReleases, loadDiskPreview]);

  async function start() {
    setMessage("");
    try {
      await invoke("start_easytier");
      await refreshRunning();
      await refreshBootstrap();
    } catch (e) {
      setMessage(String(e));
    }
  }

  async function stop() {
    setMessage("");
    try {
      await invoke("stop_easytier");
      await refreshRunning();
    } catch (e) {
      setMessage(String(e));
    }
  }

  async function saveTierflowEasytier() {
    setConfigMsg("");
    try {
      await invoke("config_save_tierflow_easytier", {
        easytierConfigPath: easytierPathInput.trim(),
        easytierCoreBin: coreBinInput.trim()
          ? coreBinInput.trim()
          : null,
      });
      setConfigMsg("已保存 EasyTier 路径与核心程序（tierflow.toml）。");
      await loadEditor();
      await refreshBootstrap();
    } catch (e) {
      setConfigMsg(String(e));
    }
  }

  async function saveTierflowPolicy() {
    setConfigMsg("");
    try {
      await invoke("config_save_tierflow_policy", {
        policyRules,
        policyRouteGateway: policyRouteGateway.trim()
          ? policyRouteGateway.trim()
          : null,
        policyDnsGeo: {
          enabled: policyDnsGeo.enabled,
          chinaIpv4File: policyDnsGeo.chinaIpv4File.trim()
            ? policyDnsGeo.chinaIpv4File.trim()
            : null,
        },
      });
      setConfigMsg("已保存分流策略（tierflow.toml 中 [tierflow.policy]）。");
      await loadEditor();
      await refreshBootstrap();
    } catch (e) {
      setConfigMsg(String(e));
    }
  }

  async function downloadEasytierCoreRelease() {
    if (!ghReleaseTag.trim()) {
      setGhMsg("请先选择一个 Release 版本（tag）。");
      return;
    }
    setGhMsg("");
    setGhDownloadBusy(true);
    try {
      const r = await invoke<EasytierInstallResult>("easytier_download_core_install", {
        tag: ghReleaseTag.trim(),
      });
      setCoreBinInput(r.installedPath);
      setConfigMsg(
        "已下载并解压到 tierflow.toml 同级的 bin/，并已填入「easytier-core 可执行文件」。请在「EasyTier 配置」中点击「保存路径与核心程序」写入磁盘。",
      );
    } catch (e) {
      setGhMsg(String(e));
    } finally {
      setGhDownloadBusy(false);
    }
  }

  async function applyPolicyRoutes() {
    setPolicyRoutesMsg("");
    setPolicyRoutesBusy(true);
    try {
      await invoke("policy_routes_apply");
      setPolicyRoutesMsg("已按当前磁盘上的 tierflow.toml 安装 proxy IPv4 系统路由。");
    } catch (e) {
      setPolicyRoutesMsg(
        `${String(e)} 若失败与权限相关，Windows 请以管理员运行，Linux/macOS 使用具备改路由权限的用户。`,
      );
    } finally {
      setPolicyRoutesBusy(false);
    }
  }

  async function clearPolicyRoutes() {
    setPolicyRoutesMsg("");
    setPolicyRoutesBusy(true);
    try {
      await invoke("policy_routes_clear");
      setPolicyRoutesMsg("已尝试清除由 TierFlow 安装的对应系统路由。");
    } catch (e) {
      setPolicyRoutesMsg(
        `${String(e)} 若失败与权限相关，请以管理员/root 或具备网络管理权限运行。`,
      );
    } finally {
      setPolicyRoutesBusy(false);
    }
  }

  async function runPolicyEval() {
    setPolicyEvalMsg("");
    const ip = policyProbeIp.trim();
    if (!ip) {
      setPolicyEvalMsg("请输入要试探的 IP。");
      return;
    }
    try {
      const r = await invoke<{ ip: string; action: string }>("policy_eval_ip", {
        ip,
      });
      setPolicyEvalMsg(`结果：${r.ip} → ${r.action}`);
    } catch (e) {
      setPolicyEvalMsg(String(e));
    }
  }

  async function runPolicyEvalDomain() {
    setPolicyDomainMsg("");
    const d = policyProbeDomain.trim();
    if (!d) {
      setPolicyDomainMsg("请输入域名。");
      return;
    }
    try {
      type Out = {
        domain: string;
        action: string;
        resolvedIpv4: string[];
        detail: string;
      };
      const r = await invoke<Out>("policy_eval_domain", {
        domain: d,
      });
      const ips =
        r.resolvedIpv4.length > 0
          ? ` A 记录 IPv4：[${r.resolvedIpv4.join(", ")}]`
          : "（无 IPv4）";
      setPolicyDomainMsg(`结果：${r.domain} → ${r.action}。${ips}。${r.detail}`);
    } catch (e) {
      setPolicyDomainMsg(String(e));
    }
  }

  async function saveEasytierToml() {
    setConfigMsg("");
    try {
      await invoke("config_save_easytier", {
        content: easytierToml,
      });
      setConfigMsg("已保存 EasyTier 配置文件（见下方解析路径）");
      await loadEditor();
      await refreshBootstrap();
    } catch (e) {
      setConfigMsg(String(e));
    }
  }

  function configAlertClass(): string {
    if (!configMsg) return "tf-alert";
    return configMsg.startsWith("已保存") ||
      configMsg.startsWith("已下载并解压")
      ? "tf-alert tf-alert--success"
      : "tf-alert tf-alert--error";
  }

  return (
    <main className="tf-shell">
      <aside className="tf-sidebar" aria-label="应用侧栏">
        <header className="tf-brand-bar tf-brand-bar--sidebar">
          <div className="tf-brand-mark" aria-hidden />
          <div className="tf-brand-text">
            <h1 className="tf-brand-title">TierFlow</h1>
            <p className="tf-brand-sub">EasyTier 策略与启动 companion</p>
          </div>
        </header>

        <nav className="tf-tabs tf-tabs--vertical" aria-label="主导航">
          <button
            type="button"
            role="tab"
            aria-selected={tab === "overview"}
            className={tab === "overview" ? "tf-tab tf-tab--active" : "tf-tab"}
            onClick={() => setTab("overview")}
          >
            运行概览
          </button>
          <button
            type="button"
            role="tab"
            aria-selected={tab === "configure"}
            className={tab === "configure" ? "tf-tab tf-tab--active" : "tf-tab"}
            onClick={() => setTab("configure")}
          >
            配置编辑
          </button>
          <button
            type="button"
            role="tab"
            aria-selected={tab === "configView"}
            className={tab === "configView" ? "tf-tab tf-tab--active" : "tf-tab"}
            onClick={() => setTab("configView")}
          >
            配置文件
          </button>
        </nav>
      </aside>

      <div className="tf-shell-main">
      {tab === "overview" && (
        <div className="tf-stack">
          <div className="tf-intro">
            <h2 className="tf-page-title">连接与进程</h2>
            <p className="tf-lede">
              自当前目录向上查找{" "}
              <code className="tf-inline-code">tierflow.toml</code>，并启动子进程{" "}
              <code className="tf-inline-code">easytier-core</code>
              。编辑项见「配置编辑」；磁盘上当前配置文件原文见「配置文件」。
            </p>
          </div>

          {bootstrap && (
            <section className="tf-panel">
              <h3 className="tf-panel__title">当前解析结果</h3>
              <dl className="tf-kv">
                <dt>tierflow.toml</dt>
                <dd>{bootstrap.tierflowFile}</dd>
                <dt>EasyTier 配置（解析后）</dt>
                <dd>{bootstrap.easytierConfig}</dd>
                <dt>easytier-core</dt>
                <dd>{bootstrap.easytierBinary}</dd>
              </dl>
            </section>
          )}

          <div className="tf-status-row">
            <span
              className={
                running ? "tf-badge tf-badge--running" : "tf-badge"
              }
              aria-live="polite"
            >
              {running ? "运行中" : "已停止"}
            </span>
            <p className="tf-status-label">
              按需 <strong>刷新</strong> 以同步磁盘上的配置。
            </p>
          </div>

          <div className="tf-actions">
            <button
              type="button"
              className="tf-btn tf-btn--ghost"
              onClick={() => void refreshBootstrap()}
            >
              刷新信息
            </button>
            <button
              type="button"
              className="tf-btn tf-btn--primary"
              disabled={running}
              onClick={() => void start()}
            >
              启动 EasyTier
            </button>
            <button
              type="button"
              className="tf-btn"
              disabled={!running}
              onClick={() => void stop()}
            >
              停止
            </button>
          </div>

          {message ? (
            <p className="tf-alert tf-alert--error" role="alert">
              {message}
            </p>
          ) : null}
        </div>
      )}

      {tab === "configView" && (
        <div className="tf-stack">
          <div className="tf-intro">
            <h2 className="tf-page-title">配置文件</h2>
            <p className="tf-lede">
              以下内容均为当前磁盘上的最终文件正文（与「配置编辑」里未保存的草稿无关）。
              <span className="tf-warn-text">
                {" "}
                若在编辑页保存了 tierflow.toml，注释可能被移除。
              </span>
            </p>
          </div>

          {previewLoading ? (
            <p className="tf-muted">正在从磁盘读取…</p>
          ) : null}

          {!previewLoading && diskPreview ? (
            <>
              <section className="tf-panel">
                <h3 className="tf-panel__title">tierflow.toml</h3>
                <code className="tf-code-block">{diskPreview.tierflowFile}</code>
                <pre
                  className="tf-tierflow-source tf-tierflow-source--after-path"
                  aria-label="tierflow.toml 磁盘正文"
                >
                  {diskPreview.tierflowTomlBody.trimEnd() || "（文件为空）"}
                </pre>
              </section>

              <section className="tf-panel">
                <h3 className="tf-panel__title">EasyTier 实例 TOML</h3>
                <p className="tf-muted tf-muted--block">
                  解析路径（解析后只读）：{" "}
                  <code className="tf-inline-code">
                    {diskPreview.easytierResolvedPath}
                  </code>
                  {!diskPreview.easytierFileExists ? (
                    <span className="tf-warn-text">
                      {" "}
                      · 文件尚不存在；可在「配置编辑」保存实例配置以创建。
                    </span>
                  ) : null}
                </p>
                {diskPreview.easytierToml != null ? (
                  <pre
                    className="tf-tierflow-source"
                    aria-label="EasyTier 实例 TOML 磁盘正文"
                  >
                    {diskPreview.easytierToml.trimEnd() || "（文件为空）"}
                  </pre>
                ) : (
                  <p className="tf-muted">（配置文件不存在或未读取）</p>
                )}
              </section>

              <div className="tf-actions">
                <button
                  type="button"
                  className="tf-btn tf-btn--ghost"
                  onClick={() => void loadDiskPreview()}
                >
                  从磁盘重新读取
                </button>
              </div>
            </>
          ) : null}

          {!previewLoading && !diskPreview && previewMsg ? (
            <p className="tf-alert tf-alert--error" role="alert">
              {previewMsg}
            </p>
          ) : null}
        </div>
      )}

      {tab === "configure" && (
        <div className="tf-stack">
          <div className="tf-intro">
            <h2 className="tf-page-title">配置编辑</h2>
            <p className="tf-lede">
              使用子标签分别管理 <strong>EasyTier</strong> 与 <strong>分流策略</strong>。
              二者写入同一{" "}
              <code className="tf-inline-code">tierflow.toml</code>，但保存按钮相互独立，不会覆盖对方已落盘内容。EasyTier 实例 TOML 仍为单独文件；保存后部分注释可能被移除，正文以「配置文件」页为准。
            </p>
          </div>

          {configLoading ? (
            <p className="tf-muted">正在加载…</p>
          ) : null}

          {!configLoading && editor ? (
            <>
              <nav
                className="tf-tabs tf-config-subtabs"
                role="tablist"
                aria-label="配置分类"
              >
                <button
                  type="button"
                  role="tab"
                  aria-selected={configureSubTab === "easytier"}
                  className={
                    configureSubTab === "easytier"
                      ? "tf-tab tf-tab--active"
                      : "tf-tab"
                  }
                  onClick={() => setConfigureSubTab("easytier")}
                >
                  EasyTier 配置
                </button>
                <button
                  type="button"
                  role="tab"
                  aria-selected={configureSubTab === "policy"}
                  className={
                    configureSubTab === "policy"
                      ? "tf-tab tf-tab--active"
                      : "tf-tab"
                  }
                  onClick={() => setConfigureSubTab("policy")}
                >
                  分流策略
                </button>
              </nav>

              {configureSubTab === "easytier" && (
                <>
                  <section className="tf-panel">
                    <h3 className="tf-panel__title">路径与 easytier-core</h3>
                    <p className="tf-muted tf-muted--tight">
                      根配置位置（只读）
                    </p>
                    <code className="tf-code-block">{editor.tierflowFile}</code>

                    <label className="tf-field">
                      <span className="tf-field__label">EasyTier 配置路径</span>
                      <input
                        className="tf-input"
                        type="text"
                        value={easytierPathInput}
                        onChange={(e) => setEasytierPathInput(e.target.value)}
                        placeholder="configs/easytier.client.toml"
                        spellCheck={false}
                      />
                    </label>

                    <label className="tf-field">
                      <span className="tf-field__label">
                        easytier-core 可执行文件（可选）
                      </span>
                      <input
                        className="tf-input"
                        type="text"
                        value={coreBinInput}
                        onChange={(e) => setCoreBinInput(e.target.value)}
                        placeholder="留空则使用默认安装目录或 PATH"
                        spellCheck={false}
                      />
                    </label>

                    <p className="tf-muted tf-muted--block tf-download-hint">
                      <strong>从 GitHub 下载</strong>
                      ：从{" "}
                      <code className="tf-inline-code">EasyTier/EasyTier</code>{" "}
                      Releases 获取与本机匹配的 zip，将{" "}
                      <code className="tf-inline-code">easytier-core</code>
                      （或 Windows 下的{" "}
                      <code className="tf-inline-code">.exe</code>
                      ）解压到 tierflow.toml <strong>同级</strong>{" "}
                      <code className="tf-inline-code">bin/</code>
                      ，并填入上方字段；完成后请点击「保存路径与核心程序」写入磁盘。
                    </p>

                    {ghListLoading ? (
                      <p className="tf-muted tf-muted--tight">
                        正在获取 Release 列表…
                      </p>
                    ) : ghReleases.length === 0 && !ghMsg ? (
                      <p className="tf-muted tf-muted--tight">
                        暂无版本缓存。请点击「刷新版本列表」，或确认可访问 GitHub API。
                      </p>
                    ) : (
                      <label className="tf-field">
                        <span className="tf-field__label">选择版本（tag）</span>
                        <select
                          className="tf-input"
                          aria-label="选择 EasyTier Release 版本"
                          value={ghReleaseTag}
                          disabled={ghReleases.length === 0}
                          onChange={(e) => setGhReleaseTag(e.target.value)}
                        >
                          {ghReleases.map((r) => (
                            <option key={r.tag} value={r.tag}>
                              {r.tag}
                              {r.prerelease ? "（预发布）" : ""}
                              {r.publishedAt
                                ? ` · ${new Date(r.publishedAt).toLocaleDateString()}`
                                : ""}
                              {r.title && r.title !== r.tag
                                ? ` — ${r.title}`
                                : ""}
                            </option>
                          ))}
                        </select>
                      </label>
                    )}

                    <div className="tf-actions tf-actions--spaced">
                      <button
                        type="button"
                        className="tf-btn tf-btn--ghost"
                        disabled={ghListLoading || ghDownloadBusy}
                        onClick={() => void loadGithubReleases()}
                      >
                        刷新版本列表
                      </button>
                      <button
                        type="button"
                        className="tf-btn"
                        disabled={
                          ghDownloadBusy ||
                          ghListLoading ||
                          !ghReleaseTag.trim() ||
                          ghReleases.length === 0
                        }
                        onClick={() => void downloadEasytierCoreRelease()}
                      >
                        {ghDownloadBusy ? "下载中…" : "下载并解压到 bin/"}
                      </button>
                    </div>

                    {ghMsg ? (
                      <p className="tf-alert tf-alert--error" role="alert">
                        {ghMsg}
                      </p>
                    ) : null}

                    <div className="tf-actions tf-actions--spaced">
                      <button
                        type="button"
                        className="tf-btn tf-btn--ghost"
                        onClick={() => void loadEditor()}
                      >
                        重新加载
                      </button>
                      <button
                        type="button"
                        className="tf-btn tf-btn--primary"
                        onClick={() => void saveTierflowEasytier()}
                      >
                        保存路径与核心程序
                      </button>
                    </div>
                  </section>

                  <section className="tf-panel">
                    <h3 className="tf-panel__title">EasyTier 实例（TOML 全文）</h3>
                    <p className="tf-muted tf-muted--block">
                      写入路径（解析后只读）：
                      <code className="tf-inline-code">
                        {editor.easytierResolvedPath}
                      </code>
                      {!editor.easytierFileExists ? (
                        <span className="tf-warn-text">
                          {" "}
                          · 文件尚不存在，保存时将创建
                        </span>
                      ) : null}
                    </p>

                    <label className="tf-field tf-field--stretch">
                      <textarea
                        className="tf-textarea"
                        value={easytierToml}
                        onChange={(e) => setEasytierToml(e.target.value)}
                        rows={18}
                        spellCheck={false}
                        aria-label="EasyTier TOML"
                      />
                    </label>

                    <div className="tf-actions">
                      <button
                        type="button"
                        className="tf-btn tf-btn--primary"
                        onClick={() => void saveEasytierToml()}
                      >
                        保存 EasyTier 配置
                      </button>
                    </div>
                  </section>
                </>
              )}

              {configureSubTab === "policy" && (
                <section className="tf-panel">
                  <h3 className="tf-panel__title">分流策略（CIDR）</h3>
                  <p className="tf-muted tf-muted--block">
                    写入 <code className="tf-inline-code">tierflow.toml</code> 的{" "}
                    <code className="tf-inline-code">[tierflow.policy]</code>
                    。同一 IP 命中多条时，<strong>列表中越靠下的规则优先</strong>
                    ；全无匹配则{" "}
                    <code className="tf-inline-code">direct</code>
                    。系统级静态路由针对{" "}
                    <code className="tf-inline-code">
                      action = &quot;proxy&quot;
                    </code>{" "}
                    的 <strong>IPv4</strong> CIDR，经「路由下一跳」发往 EasyTier 侧（需先保存本分页）。
                  </p>

                  <label className="tf-field">
                    <span className="tf-field__label">路由下一跳（IPv4）</span>
                    <input
                      className="tf-input"
                      type="text"
                      value={policyRouteGateway}
                      onChange={(e) => setPolicyRouteGateway(e.target.value)}
                      placeholder="如虚接口网关 10.144.144.1（写入 route_gateway）"
                      spellCheck={false}
                      aria-label="策略路由下一跳 IPv4"
                    />
                    <span className="tf-muted tf-muted--tight">
                      对应 TOML{" "}
                      <code className="tf-inline-code">
                        [tierflow.policy] route_gateway
                      </code>
                      ；留空则不会安装静态路由。修改后请先「保存分流策略」。
                    </span>
                  </label>

                  <div className="tf-dnsgeo-block">
                    <label className="tf-field tf-field--checkbox-row">
                      <input
                        type="checkbox"
                        checked={policyDnsGeo.enabled}
                        onChange={(e) =>
                          setPolicyDnsGeo((prev) => ({
                            ...prev,
                            enabled: e.target.checked,
                          }))
                        }
                        aria-label="启用 DNS 境内外分流"
                      />
                      <span className="tf-field__label tf-field__label--inline">
                        DNS 境内外分流（类科学上网粗略模式）
                      </span>
                    </label>
                    <p className="tf-muted tf-muted--tight">
                      勾选并保存后，对<strong>手写规则均为直连</strong>的流量，再根据本机
                      DNS 解析到的 <strong>IPv4</strong> 是否落入「中国大陆」前缀表判定：境外
                      IPv4 → <code className="tf-inline-code">proxy</code>，否则{" "}
                      <code className="tf-inline-code">direct</code>。不写入手写 CIDR 的域名可走此逻辑；不劫持系统
                      DNS、不自动生成系统路由。
                    </p>
                    <label className="tf-field">
                      <span className="tf-field__label">
                        自定义大陆 IPv4 列表路径（可选）
                      </span>
                      <input
                        className="tf-input"
                        type="text"
                        value={policyDnsGeo.chinaIpv4File}
                        onChange={(e) =>
                          setPolicyDnsGeo((prev) => ({
                            ...prev,
                            chinaIpv4File: e.target.value,
                          }))
                        }
                        placeholder="留空则用程序内置快照（详见仓库 data/china-ipv4.txt）"
                        spellCheck={false}
                        aria-label="大陆 IPv4 CIDR 文件路径"
                      />
                      <span className="tf-muted tf-muted--tight">
                        相对 <code className="tf-inline-code">tierflow.toml</code>
                        所在目录；一行一个 CIDR。
                      </span>
                    </label>
                  </div>

                  <div className="tf-policy-head" aria-hidden>
                    <span>CIDR</span>
                    <span>动作</span>
                    <span className="tf-policy-head__ops">操作</span>
                  </div>

                  <ul className="tf-policy-list">
                    {policyRules.map((row, idx) => (
                      <li key={idx} className="tf-policy-row">
                        <input
                          className="tf-input"
                          type="text"
                          value={row.cidr}
                          onChange={(e) => {
                            const v = e.target.value;
                            setPolicyRules((prev) =>
                              prev.map((r, j) =>
                                j === idx ? { ...r, cidr: v } : r,
                              ),
                            );
                          }}
                          placeholder="例：203.0.113.0/24"
                          spellCheck={false}
                          aria-label={`规则 ${idx + 1} CIDR`}
                        />
                        <select
                          className="tf-input"
                          value={row.action}
                          onChange={(e) => {
                            const v = e.target.value as PolicyAction;
                            setPolicyRules((prev) =>
                              prev.map((r, j) =>
                                j === idx ? { ...r, action: v } : r,
                              ),
                            );
                          }}
                          aria-label={`规则 ${idx + 1} 动作`}
                        >
                          <option value="proxy">proxy（经隧道）</option>
                          <option value="direct">direct（直连）</option>
                        </select>
                        <button
                          type="button"
                          className="tf-btn tf-btn--ghost tf-policy-row__remove"
                          onClick={() =>
                            setPolicyRules((prev) =>
                              prev.filter((_, j) => j !== idx),
                            )
                          }
                        >
                          删除
                        </button>
                      </li>
                    ))}
                  </ul>

                  <div className="tf-actions tf-actions--spaced">
                    <button
                      type="button"
                      className="tf-btn tf-btn--ghost"
                      onClick={() =>
                        setPolicyRules((prev) => [
                          ...prev,
                          { cidr: "", action: "direct" },
                        ])
                      }
                    >
                      添加规则
                    </button>
                  </div>

                  <div className="tf-actions tf-actions--spaced">
                    <button
                      type="button"
                      className="tf-btn tf-btn--ghost"
                      onClick={() => void loadEditor()}
                    >
                      重新加载
                    </button>
                    <button
                      type="button"
                      className="tf-btn tf-btn--primary"
                      onClick={() => void saveTierflowPolicy()}
                    >
                      保存分流策略
                    </button>
                  </div>

                  <div className="tf-field tf-field--inline-probe">
                    <span className="tf-field__label">按 IP 试探当前策略</span>
                    <div className="tf-policy-probe">
                      <input
                        className="tf-input"
                        type="text"
                        value={policyProbeIp}
                        onChange={(e) => setPolicyProbeIp(e.target.value)}
                        placeholder="如 198.51.100.7"
                        spellCheck={false}
                        aria-label="试探 IP"
                      />
                      <button
                        type="button"
                        className="tf-btn"
                        onClick={() => void runPolicyEval()}
                      >
                        试探
                      </button>
                    </div>
                  </div>
                  {policyEvalMsg ? (
                    <p className="tf-muted tf-muted--tight" role="status">
                      {policyEvalMsg}
                    </p>
                  ) : null}

                  <div className="tf-field tf-field--inline-probe">
                    <span className="tf-field__label">按域名试探（DNS→大陆表）</span>
                    <div className="tf-policy-probe">
                      <input
                        className="tf-input"
                        type="text"
                        value={policyProbeDomain}
                        onChange={(e) => setPolicyProbeDomain(e.target.value)}
                        placeholder="例：example.com"
                        spellCheck={false}
                        aria-label="试探域名"
                      />
                      <button
                        type="button"
                        className="tf-btn"
                        onClick={() => void runPolicyEvalDomain()}
                      >
                        试探域名
                      </button>
                    </div>
                  </div>
                  {policyDomainMsg ? (
                    <p className="tf-muted tf-muted--tight" role="status">
                      {policyDomainMsg}
                    </p>
                  ) : null}

                  <div className="tf-actions tf-actions--spaced">
                    <button
                      type="button"
                      className="tf-btn tf-btn--primary"
                      disabled={policyRoutesBusy}
                      onClick={() => void applyPolicyRoutes()}
                    >
                      {policyRoutesBusy ? "处理中…" : "应用系统路由"}
                    </button>
                    <button
                      type="button"
                      className="tf-btn"
                      disabled={policyRoutesBusy}
                      onClick={() => void clearPolicyRoutes()}
                    >
                      {policyRoutesBusy ? "处理中…" : "清除系统路由"}
                    </button>
                  </div>
                  {policyRoutesMsg ? (
                    <p
                      className={
                        policyRoutesMsg.startsWith("已")
                          ? "tf-muted tf-muted--tight"
                          : "tf-alert tf-alert--error"
                      }
                      role="status"
                    >
                      {policyRoutesMsg}
                    </p>
                  ) : null}

                  <p className="tf-muted tf-muted--tight">
                    「应用系统路由」读取的是磁盘上<strong>已保存</strong>的策略；请先「保存分流策略」再应用。
                  </p>
                </section>
              )}
            </>
          ) : null}

          {!configLoading && !editor && configMsg ? (
            <p className="tf-alert tf-alert--error" role="alert">
              {configMsg}
            </p>
          ) : null}

          {!configLoading && editor && configMsg ? (
            <p className={configAlertClass()} role="status">
              {configMsg}
            </p>
          ) : null}
        </div>
      )}
      </div>
    </main>
  );
}

export default App;
