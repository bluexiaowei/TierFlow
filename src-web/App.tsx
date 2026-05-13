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

type TierflowFields = {
  easytierConfigPath: string;
  easytierCoreBin: string | null;
};

type EditorLoaded = {
  tierflowFile: string;
  tierflow: TierflowFields;
  easytierResolvedPath: string;
  easytierFileExists: boolean;
  easytierToml: string | null;
};

type TabId = "overview" | "config";

function App() {
  const [tab, setTab] = useState<TabId>("overview");
  const [bootstrap, setBootstrap] = useState<BootstrapInfo | null>(null);
  const [running, setRunning] = useState(false);
  const [message, setMessage] = useState<string>("");
  const [configMsg, setConfigMsg] = useState<string>("");

  const [editor, setEditor] = useState<EditorLoaded | null>(null);
  const [configLoading, setConfigLoading] = useState(false);
  const [easytierPathInput, setEasytierPathInput] = useState("");
  const [coreBinInput, setCoreBinInput] = useState("");
  const [easytierToml, setEasytierToml] = useState("");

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
      setEasytierToml(data.easytierToml ?? "");
    } catch (e) {
      setEditor(null);
      setConfigMsg(String(e));
    } finally {
      setConfigLoading(false);
    }
  }, []);

  useEffect(() => {
    void refreshBootstrap();
    void refreshRunning();
  }, [refreshBootstrap, refreshRunning]);

  useEffect(() => {
    if (tab === "config") void loadEditor();
  }, [tab, loadEditor]);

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

  async function saveTierflowToml() {
    setConfigMsg("");
    try {
      await invoke("config_save_tierflow", {
        easytierConfigPath: easytierPathInput.trim(),
        easytierCoreBin: coreBinInput.trim()
          ? coreBinInput.trim()
          : null,
      });
      setConfigMsg("已保存 tierflow.toml");
      await loadEditor();
      await refreshBootstrap();
    } catch (e) {
      setConfigMsg(String(e));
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
    return configMsg.startsWith("已保存")
      ? "tf-alert tf-alert--success"
      : "tf-alert tf-alert--error";
  }

  return (
    <main className="tf-shell">
      <header className="tf-brand-bar">
        <div className="tf-brand-mark" aria-hidden />
        <div className="tf-brand-text">
          <h1 className="tf-brand-title">TierFlow</h1>
          <p className="tf-brand-sub">EasyTier 策略与启动 companion</p>
        </div>
      </header>

      <nav className="tf-tabs" aria-label="主导航">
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
          aria-selected={tab === "config"}
          className={tab === "config" ? "tf-tab tf-tab--active" : "tf-tab"}
          onClick={() => setTab("config")}
        >
          配置编辑
        </button>
      </nav>

      {tab === "overview" && (
        <div className="tf-stack">
          <div className="tf-intro">
            <h2 className="tf-page-title">连接与进程</h2>
            <p className="tf-lede">
              自当前目录向上查找{" "}
              <code className="tf-inline-code">tierflow.toml</code>，并启动子进程{" "}
              <code className="tf-inline-code">easytier-core</code>。路径与二进制解析规则见「配置编辑」。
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

      {tab === "config" && (
        <div className="tf-stack">
          <div className="tf-intro">
            <h2 className="tf-page-title">配置编辑</h2>
            <p className="tf-lede">
              「TierFlow」保存为根目录{" "}
              <code className="tf-inline-code">tierflow.toml</code>{" "}
              （保存后原注释可能被移除）。修改 EasyTier 路径后请先保存 TierFlow，再保存 EasyTier 正文。
            </p>
          </div>

          {configLoading ? (
            <p className="tf-muted">正在加载…</p>
          ) : null}

          {!configLoading && editor ? (
            <>
              <section className="tf-panel">
                <h3 className="tf-panel__title">tierflow.toml</h3>
                <p className="tf-muted tf-muted--tight">配置文件位置（只读）</p>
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
                    onClick={() => void saveTierflowToml()}
                  >
                    保存 TierFlow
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
    </main>
  );
}

export default App;
