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

  return (
    <main className="container">
      <nav className="tabs" aria-label="主标签">
        <button
          type="button"
          className={tab === "overview" ? "tab active" : "tab"}
          onClick={() => setTab("overview")}
        >
          运行概览
        </button>
        <button
          type="button"
          className={tab === "config" ? "tab active" : "tab"}
          onClick={() => setTab("config")}
        >
          配置编辑
        </button>
      </nav>

      {tab === "overview" && (
        <>
          <h1>TierFlow</h1>
          <p className="hint">
            应用自当前目录向上查找 <code>tierflow.toml</code>，并调用{" "}
            <code>easytier-core</code>。详细路径请见「配置编辑」。
          </p>
          {bootstrap && (
            <dl className="paths">
              <dt>tierflow.toml</dt>
              <dd>{bootstrap.tierflowFile}</dd>
              <dt>EasyTier 配置（解析后）</dt>
              <dd>{bootstrap.easytierConfig}</dd>
              <dt>easytier-core</dt>
              <dd>{bootstrap.easytierBinary}</dd>
            </dl>
          )}
          <div className="row actions">
            <button type="button" onClick={() => void refreshBootstrap()}>
              刷新
            </button>
            <button type="button" disabled={running} onClick={() => void start()}>
              启动 EasyTier
            </button>
            <button type="button" disabled={!running} onClick={() => void stop()}>
              停止
            </button>
          </div>
          <p className="status">状态：{running ? "运行中" : "未运行"}</p>
          {message && <p className="error">{message}</p>}
        </>
      )}

      {tab === "config" && (
        <>
          <h1>配置编辑</h1>
          <p className="hint subtle">
            修改「TierFlow」会写入 <code>tierflow.toml</code>（保存后注释可能被移除）。
            「EasyTier」为完整 TOML 文本；若更改了上方的 EasyTier
            文件路径，请先保存 TierFlow，再保存 EasyTier。
          </p>

          {configLoading && <p className="muted">正在加载…</p>}

          {!configLoading && editor && (
            <>
              <section className="panel">
                <h2>tierflow.toml</h2>
                <p className="muted small">文件路径（只读）</p>
                <code className="path-readonly">{editor.tierflowFile}</code>

                <label className="field">
                  EasyTier 配置路径
                  <input
                    type="text"
                    value={easytierPathInput}
                    onChange={(e) => setEasytierPathInput(e.target.value)}
                    placeholder="configs/easytier.client.toml"
                    spellCheck={false}
                  />
                </label>

                <label className="field">
                  easytier-core 可执行文件（可选）
                  <input
                    type="text"
                    value={coreBinInput}
                    onChange={(e) => setCoreBinInput(e.target.value)}
                    placeholder="留空则使用默认安装目录或 PATH"
                    spellCheck={false}
                  />
                </label>

                <div className="row actions">
                  <button type="button" onClick={() => void loadEditor()}>
                    重新加载
                  </button>
                  <button type="button" onClick={() => void saveTierflowToml()}>
                    保存 TierFlow 配置
                  </button>
                </div>
              </section>

              <section className="panel">
                <h2>EasyTier 实例配置（TOML）</h2>
                <p className="muted small">
                  解析后写入路径（只读）：
                  <code className="path-inline">{editor.easytierResolvedPath}</code>
                  {!editor.easytierFileExists && (
                    <span className="warn-label"> （当前文件不存在，保存时将创建）</span>
                  )}
                </p>

                <label className="field block">
                  <textarea
                    className="toml-editor"
                    value={easytierToml}
                    onChange={(e) => setEasytierToml(e.target.value)}
                    rows={18}
                    spellCheck={false}
                  />
                </label>

                <div className="row actions">
                  <button type="button" onClick={() => void saveEasytierToml()}>
                    保存 EasyTier 配置
                  </button>
                </div>
              </section>
            </>
          )}

          {!configLoading && !editor && configMsg && (
            <p className="error">{configMsg}</p>
          )}

          {!configLoading && editor && configMsg && (
            <p
              className={
                configMsg.startsWith("已保存") ? "success" : "error"
              }
            >
              {configMsg}
            </p>
          )}
        </>
      )}
    </main>
  );
}

export default App;
