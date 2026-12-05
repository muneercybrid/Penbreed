import { useCallback, useEffect, useState } from 'react';
import { Globe, Play, RefreshCw, Loader2, ShieldAlert, ExternalLink } from 'lucide-react';

interface Finding {
  id: string;
  tool_id: string;
  template_id: string | null;
  title: string;
  description: string | null;
  severity: string;
  cvss_score: number | null;
  cve_id: string | null;
  host: string;
  matched_at: string | null;
  evidence: string | null;
  remediation: string | null;
  references_json: any;
  created_at: string;
}

interface FindingsResponse {
  findings: Finding[];
  counts: [string, number][];
}

const SEVERITY_COLORS: Record<string, { bg: string; fg: string }> = {
  critical: { bg: 'rgba(220, 38, 38, 0.15)', fg: '#fca5a5' },
  high:     { bg: 'rgba(239, 68, 68, 0.15)', fg: '#fca5a5' },
  medium:   { bg: 'rgba(245, 158, 11, 0.15)', fg: '#fcd34d' },
  low:      { bg: 'rgba(59, 130, 246, 0.15)', fg: '#93c5fd' },
  info:     { bg: 'rgba(122, 133, 128, 0.15)', fg: 'var(--muted)' },
};

export default function WebSecurity() {
  const [target, setTarget] = useState('https://example.com');
  const [scanning, setScanning] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [data, setData] = useState<FindingsResponse | null>(null);
  const [selected, setSelected] = useState<Finding | null>(null);

  const loadFindings = useCallback(async () => {
    try {
      const res = await fetch('/api/findings');
      const d = await res.json();
      if (d.error) { setError(d.error); return; }
      setData(d);
    } catch (e) { setError(String(e)); }
  }, []);

  useEffect(() => { loadFindings(); }, [loadFindings]);

  const runScan = async () => {
    if (!confirm(`Run Nuclei vulnerability scan against ${target}? This may take 2-5 minutes.`)) return;
    setScanning(true);
    setError(null);
    try {
      const res = await fetch('/api/web/scan', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ target, scan_type: 'nuclei' }),
      });
      const d = await res.json();
      if (d.error) setError(d.error);
      else await loadFindings();
    } catch (e) { setError(String(e)); }
    finally { setScanning(false); }
  };

  const counts = data?.counts || [];
  const findings = data?.findings || [];

  return (
    <div className="page-container">
      <div className="page-header">
        <h1>Web Security</h1>
        <button className="btn" onClick={loadFindings}>
          <RefreshCw size={14} /> Refresh Findings
        </button>
      </div>

      <div className="card" style={{ marginBottom: '24px' }}>
        <div className="card-head">
          <Globe size={16} className="accent" />
          <h2>Nuclei Vulnerability Scanner</h2>
        </div>
        <div className="card-body">
          <div style={{ display: 'flex', gap: '12px', alignItems: 'flex-end' }}>
            <div className="form-group" style={{ flex: 1 }}>
              <label>Target URL or Domain</label>
              <input type="text" value={target} onChange={(e) => setTarget(e.target.value)}
                placeholder="https://example.com" />
            </div>
            <button className="btn" onClick={runScan} disabled={scanning}>
              {scanning ? <Loader2 size={14} className="spin" /> : <Play size={14} />}
              {scanning ? 'Scanning… (2-5 min)' : 'Run Nuclei Scan'}
            </button>
          </div>
          {error && <p className="err small" style={{ marginTop: '12px' }}>{error}</p>}
          <p className="muted small" style={{ marginTop: '8px' }}>
            Nuclei runs template-based vulnerability detection. Results are parsed into structured findings below.
          </p>
        </div>
      </div>

      {counts.length > 0 && (
        <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fit, minmax(140px, 1fr))', gap: '12px', marginBottom: '24px' }}>
          {counts.map(([sev, count]) => {
            const c = SEVERITY_COLORS[sev] || SEVERITY_COLORS.info;
            return (
              <div key={sev} className="card" style={{ padding: '16px', background: c.bg }}>
                <div style={{ fontSize: '11px', textTransform: 'uppercase', letterSpacing: '0.6px', color: c.fg, fontWeight: 600 }}>{sev}</div>
                <div style={{ fontSize: '28px', fontWeight: 700, color: c.fg, marginTop: '4px' }}>{count}</div>
              </div>
            );
          })}
        </div>
      )}

      <div style={{ display: 'grid', gridTemplateColumns: '400px 1fr', gap: '20px' }}>
        <div className="card">
          <div className="card-head">
            <ShieldAlert size={16} className="accent" />
            <h2>Findings ({findings.length})</h2>
          </div>
          <div style={{ maxHeight: '600px', overflowY: 'auto' }}>
            {findings.length === 0 ? (
              <p className="muted" style={{ padding: '16px' }}>No findings yet. Run a scan above.</p>
            ) : findings.map(f => {
              const c = SEVERITY_COLORS[f.severity] || SEVERITY_COLORS.info;
              return (
                <div key={f.id} onClick={() => setSelected(f)}
                  style={{
                    padding: '12px 16px',
                    borderBottom: '1px solid var(--border)',
                    cursor: 'pointer',
                    background: selected?.id === f.id ? 'var(--surface-2)' : 'transparent',
                  }}>
                  <div style={{ display: 'flex', alignItems: 'center', gap: '8px', marginBottom: '4px' }}>
                    <span style={{
                      background: c.bg, color: c.fg, padding: '2px 8px', borderRadius: '99px',
                      fontSize: '10px', textTransform: 'uppercase', fontWeight: 700, letterSpacing: '0.5px',
                    }}>{f.severity}</span>
                    <span style={{ fontWeight: 500, fontSize: '13px' }}>{f.title}</span>
                  </div>
                  <div style={{ fontSize: '11px', color: 'var(--muted)', fontFamily: 'var(--mono)' }}>
                    {f.host}
                  </div>
                </div>
              );
            })}
          </div>
        </div>

        <div className="card">
          <div className="card-head"><h2>Finding Detail</h2></div>
          <div style={{ padding: '20px' }}>
            {!selected ? (
              <p className="muted">Select a finding to see details.</p>
            ) : (
              <div style={{ display: 'flex', flexDirection: 'column', gap: '16px' }}>
                <div>
                  <div style={{ display: 'flex', alignItems: 'center', gap: '12px', marginBottom: '8px' }}>
                    <span style={{
                      background: SEVERITY_COLORS[selected.severity]?.bg,
                      color: SEVERITY_COLORS[selected.severity]?.fg,
                      padding: '3px 10px', borderRadius: '99px',
                      fontSize: '11px', textTransform: 'uppercase', fontWeight: 700,
                    }}>{selected.severity}</span>
                    {selected.cvss_score !== null && (
                      <span className="muted small">CVSS: {selected.cvss_score}</span>
                    )}
                    {selected.cve_id && (
                      <span className="muted small mono">CVE: {selected.cve_id}</span>
                    )}
                  </div>
                  <h3 style={{ margin: 0, fontSize: '18px' }}>{selected.title}</h3>
                </div>

                <div className="kv"><span>Tool</span><span className="mono">{selected.tool_id}</span></div>
                <div className="kv"><span>Template</span><span className="mono small">{selected.template_id}</span></div>
                <div className="kv"><span>Host</span><span className="mono">{selected.host}</span></div>
                {selected.matched_at && (
                  <div className="kv"><span>Matched URL</span><span className="mono small">{selected.matched_at}</span></div>
                )}

                {selected.description && (
                  <div>
                    <div style={{ fontSize: '11px', color: 'var(--muted)', textTransform: 'uppercase', letterSpacing: '0.6px', marginBottom: '6px' }}>Description</div>
                    <p style={{ margin: 0, fontSize: '13px', lineHeight: 1.6 }}>{selected.description}</p>
                  </div>
                )}

                {selected.evidence && (
                  <div>
                    <div style={{ fontSize: '11px', color: 'var(--muted)', textTransform: 'uppercase', letterSpacing: '0.6px', marginBottom: '6px' }}>Evidence</div>
                    <pre style={{
                      background: 'var(--bg)', padding: '12px', borderRadius: 'var(--radius)',
                      fontFamily: 'var(--mono)', fontSize: '12px', overflow: 'auto', maxHeight: '200px',
                    }}>{selected.evidence}</pre>
                  </div>
                )}

                {selected.remediation && (
                  <div>
                    <div style={{ fontSize: '11px', color: 'var(--muted)', textTransform: 'uppercase', letterSpacing: '0.6px', marginBottom: '6px' }}>Remediation</div>
                    <p style={{ margin: 0, fontSize: '13px', lineHeight: 1.6 }}>{selected.remediation}</p>
                  </div>
                )}

                {selected.references_json && Array.isArray(selected.references_json) && selected.references_json.length > 0 && (
                  <div>
                    <div style={{ fontSize: '11px', color: 'var(--muted)', textTransform: 'uppercase', letterSpacing: '0.6px', marginBottom: '6px' }}>References</div>
                    <ul style={{ margin: 0, paddingLeft: '20px', fontSize: '12px' }}>
                      {selected.references_json.map((ref: string, i: number) => (
                        <li key={i} style={{ marginBottom: '4px' }}>
                          <a href={ref} target="_blank" rel="noopener noreferrer" style={{ color: 'var(--accent)' }}>
                            {ref} <ExternalLink size={10} style={{ display: 'inline' }} />
                          </a>
                        </li>
                      ))}
                    </ul>
                  </div>
                )}
              </div>
            )}
          </div>
        </div>
      </div>
    </div>
  );
}
