import { useCallback, useEffect, useState } from 'react';
import { Cpu, Database, RefreshCw } from 'lucide-react';
import { api, type DbHealth, type SystemInfo } from '../api';

export default function Overview() {
  const [db, setDb] = useState<DbHealth | null>(null);
  const [sys, setSys] = useState<SystemInfo | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const refresh = useCallback(async () => {
    setLoading(true); setError(null);
    try {
      const [d, s] = await Promise.all([api.dbHealth(), api.systemInfo()]);
      setDb(d); setSys(s);
    } catch (e) { setError(String(e)); }
    finally { setLoading(false); }
  }, []);

  useEffect(() => { refresh(); }, [refresh]);

  return (
    <div className="page-container">
      <div className="page-header">
        <h1>Overview</h1>
        <button className="btn" onClick={refresh} disabled={loading}>
          <RefreshCw size={14} className={loading ? 'spin' : ''} />
          Refresh
        </button>
      </div>

      {error && <div className="alert error">Error: {error}</div>}

      <div className="grid">
        <section className="card">
          <div className="card-head">
            <Database size={16} className="accent" />
            <h2>Database</h2>
          </div>
          <div className="card-body">
            {!db ? <p className="muted">Loading…</p> : (
              <>
                <div className="kv"><span>Status</span><span className={db.connected ? 'ok' : 'err'}>{db.connected ? 'Connected' : 'Disconnected'}</span></div>
                {db.server_version && <div className="kv"><span>Server</span><span className="mono small">{db.server_version}</span></div>}
                {db.error && <div className="kv"><span>Error</span><span className="err small mono">{db.error}</span></div>}
              </>
            )}
          </div>
        </section>

        <section className="card">
          <div className="card-head">
            <Cpu size={16} className="accent" />
            <h2>System</h2>
          </div>
          <div className="card-body">
            {!sys ? <p className="muted">Loading…</p> : (
              <>
                <div className="kv"><span>CPU cores</span><span>{sys.cpu_count}</span></div>
                <div className="kv"><span>Total RAM</span><span>{fmtKb(sys.total_mem_kb)}</span></div>
                <div className="kv"><span>Available</span><span>{fmtKb(sys.available_mem_kb)}</span></div>
                <div className="kv"><span>Process RSS</span><span>{fmtKb(sys.process_rss_kb)}</span></div>
              </>
            )}
          </div>
        </section>
      </div>
    </div>
  );
}

function fmtKb(kb: number): string {
  if (kb >= 1024 * 1024) return (kb / 1024 / 1024).toFixed(2) + ' GiB';
  if (kb >= 1024) return (kb / 1024).toFixed(0) + ' MiB';
  return kb + ' KiB';
}
