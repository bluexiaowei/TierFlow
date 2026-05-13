import { useCallback, useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import "./App.css";

type BootstrapInfo = {
  tierflowFile: string;
  easytierConfig: string;
  easytierBinary: string;
};

function App() {
  const [bootstrap, setBootstrap] = useState<BootstrapInfo | null>(null);
  const [running, setRunning] = useState(false);
  const [message, setMessage] = useState<string>("");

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

  useEffect(() => {
    void refreshBootstrap();
    void refreshRunning();
  }, [refreshBootstrap, refreshRunning]);

  async function start() {
    setMessage("");
    try {
      await invoke("start_easytier");
      await refreshRunning();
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

  return (
    <main className="container">
      <h1>TierFlow</h1>
      <p className="hint">
        当前工作目录需存在 <code>tierflow.toml</code>，并已安装{" "}
        <code>easytier-core</code>（或于配置中指定路径）。
      </p>
      {bootstrap && (
        <dl className="paths">
          <dt>tierflow.toml</dt>
          <dd>{bootstrap.tierflowFile}</dd>
          <dt>EasyTier 配置</dt>
          <dd>{bootstrap.easytierConfig}</dd>
          <dt>easytier-core</dt>
          <dd>{bootstrap.easytierBinary}</dd>
        </dl>
      )}
      <div className="row actions">
        <button type="button" onClick={() => void refreshBootstrap()}>
          刷新路径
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
    </main>
  );
}

export default App;
