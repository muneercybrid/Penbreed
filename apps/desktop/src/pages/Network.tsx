import { useEffect, useState } from 'react';
import { Network, Play, RefreshCw, Loader2, Server } from 'lucide-react';

interface Asset { ip_address: string; hostname: string | null; ports: string; }

export default function NetworkScan() {
  const [target, setTarget] = useState('127.0.0.1');
  const [scanning, setScanning] = useState(false);
  const [assets, setAssets] = useState<Asset[]>([]);
  const [error, setError] = useState<string | null>(null);

  const loadAssets = async () => {
    try {
      const res = await fetch('/api/assets');
      const data = await res.json();
      if (!Array.isArray(data)) return;
      setAssets(data.map((row: [string, string | null, string]) => ({
        ip_address: row[0], hostname: row[1], ports: row[2],
      })));
    } catch (e) { console.error(e); }
  };

  useEffect(() => { loadAssets(); }, []);

  const runScan = async () => {
    setScanning(true); setError(null);
    try {
      const res = await fetch('/api/network/scan', {
        method: 'POST', headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ target }),
      });
      const data = await res.json();
      if (data.error) setError(data.error);
      else await loadAssets();
    } catch (e) { setError(String(e)); }
    finally { setScanning(false); }
  };

  return (
    <div className="page-container">
      <div className="page-header">
        <h1>Network Security</h1>
        <button className="btn" onClick={loadAssets}><RefreshCw size={14} /> Refresh Assets</button>
      </div>

      <div className="card" style={{ marginBottom: '24px' }}>
        <div className="card-head"><Network size={16} className="accent" /><h2>Asset Discovery (Nmap -sV)</h2></div>
        <div className="card-body">
          <div style={{ display: 'flex', gap: '12px', alignItems: 'flex-end' }}>
            <div className="form-group" style={{ flex: 1 }}>
              <label>Target</label>
              <input type="text" value={target} onChange={(e) => setTarget(e.target.value)} />
            </div>
            <button className="btn" onClick={runScan} disabled={scanning}>
              {scanning ? <Loader2 size={14} className="spin" /> : <Play size={14} />}
              {scanning ? 'Scanning…' : 'Start Scan'}
            </button>
          </div>
          {error && <p className="err small" style={{ marginTop: '12px' }}>{error}</p>}
        </div>
      </div>

      <div className="card">
        <div className="card-head"><Server size={16} className="accent" /><h2>Discovered Assets</h2></div>
        <div className="card-body" style={{ padding: 0 }}>
          {assets.length === 0 ? (
            <p className="muted" style={{ padding: '24px' }}>No assets discovered yet.</p>
          ) : (
            <table style={{ width: '100%', borderCollapse: 'collapse', textAlign: 'left', fontSize: '13px' }}>
              <thead>
                <tr style={{ borderBottom: '1px solid var(--border)', color: 'var(--muted)' }}>
                  <th style={{ padding: '12px 16px', fontWeight: 500 }}>IP</th>
                  <th style={{ padding: '12px 16px', fontWeight: 500 }}>Hostname</th>
                  <th style={{ padding: '12px 16px', fontWeight: 500 }}>Services</th>
                </tr>
              </thead>
              <tbody>
                {assets.map((a) => (
                  <tr key={a.ip_address} style={{ borderBottom: '1px solid var(--border)' }}>
                    <td style={{ padding: '12px 16px' }} className="mono ok">{a.ip_address}</td>
                    <td style={{ padding: '12px 16px' }}>{a.hostname || <span className="muted">—</span>}</td>
                    <td style={{ padding: '12px 16px' }} className="mono small">{a.ports}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          )}
        </div>
      </div>
    </div>
  );
}
