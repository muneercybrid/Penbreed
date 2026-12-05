import { useEffect, useState } from 'react';
import { CheckCircle2, XCircle, Search, Package, RefreshCw, AlertTriangle, Download, Loader2 } from 'lucide-react';

interface Tool {
  id: string; name: string; description: string; category: string;
  license: string; apt_package: string | null; binary_name: string;
  installed: boolean; version: string | null;
}

export default function ToolCentre() {
  const [tools, setTools] = useState<Tool[]>([]);
  const [loading, setLoading] = useState(true);
  const [errorMsg, setErrorMsg] = useState<string | null>(null);
  const [search, setSearch] = useState('');
  const [category, setCategory] = useState<string>('All');
  const [installing, setInstalling] = useState<Record<string, boolean>>({});

  const loadTools = async () => {
    setLoading(true); setErrorMsg(null);
    try {
      const res = await fetch('/api/tools');
      const data = await res.json();
      if (Array.isArray(data)) setTools(data);
      else if (data.error) { setErrorMsg(data.error); setTools([]); }
    } catch (e) { setErrorMsg(String(e)); }
    finally { setLoading(false); }
  };

  const installTool = async (id: string, name: string) => {
    if (!confirm(`Install ${name}?`)) return;
    setInstalling(p => ({ ...p, [id]: true }));
    try {
      const res = await fetch(`/api/tools/${id}/install`, { method: 'POST' });
      const data = await res.json();
      if (data.error) alert(`Failed:\n${data.error}`);
      else { alert(data.message); await loadTools(); }
    } catch (e) { alert(String(e)); }
    finally { setInstalling(p => ({ ...p, [id]: false })); }
  };

  useEffect(() => { loadTools(); }, []);

  if (loading && tools.length === 0) return <div className="page-container"><p className="muted">Scanning tools…</p></div>;
  if (errorMsg) return (
    <div className="page-container">
      <div className="alert error"><AlertTriangle size={18} /> {errorMsg}</div>
      <button className="btn" onClick={loadTools} style={{ marginTop: '16px' }}><RefreshCw size={14} /> Retry</button>
    </div>
  );

  const categories = ['All', ...Array.from(new Set(tools.map(t => t.category)))].sort();
  const filtered = tools.filter(t => {
    const catOk = category === 'All' || t.category === category;
    const searchOk = t.name.toLowerCase().includes(search.toLowerCase()) ||
                     t.description.toLowerCase().includes(search.toLowerCase());
    return catOk && searchOk;
  });
  const installedCount = tools.filter(t => t.installed).length;

  return (
    <div className="page-container">
      <div className="page-header">
        <h1>Tool Centre</h1>
        <div style={{ display: 'flex', alignItems: 'center', gap: '16px' }}>
          <span className="tag">{installedCount} / {tools.length} Installed</span>
          <button className="btn" onClick={loadTools} disabled={loading}>
            <RefreshCw size={14} className={loading ? 'spin' : ''} /> Refresh
          </button>
        </div>
      </div>

      <div style={{ marginBottom: '20px', display: 'flex', gap: '12px' }}>
        <div style={{ flex: 1, display: 'flex', alignItems: 'center', background: 'var(--surface)',
                      border: '1px solid var(--border)', borderRadius: 'var(--radius)', padding: '0 12px' }}>
          <Search size={16} className="muted" />
          <input type="text" placeholder="Search…" value={search} onChange={(e) => setSearch(e.target.value)}
            style={{ border: 'none', background: 'transparent', flex: 1, padding: '10px', color: 'var(--text)' }} />
        </div>
        <select value={category} onChange={(e) => setCategory(e.target.value)}
          style={{ padding: '10px 12px', borderRadius: 'var(--radius)', background: 'var(--surface)',
                   color: 'var(--text)', border: '1px solid var(--border)' }}>
          {categories.map(c => <option key={c} value={c}>{c}</option>)}
        </select>
      </div>

      <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fill, minmax(320px, 1fr))', gap: '16px' }}>
        {filtered.map(t => (
          <div key={t.id} className="card">
            <div className="card-head" style={{ justifyContent: 'space-between' }}>
              <div style={{ display: 'flex', alignItems: 'center', gap: '8px' }}>
                <Package size={16} className="accent" /><h2>{t.name}</h2>
              </div>
              {t.installed ? (
                <span style={{ color: 'var(--accent)', display: 'flex', alignItems: 'center', gap: '4px', fontSize: '11px', fontWeight: 600 }}>
                  <CheckCircle2 size={14} /> INSTALLED
                </span>
              ) : (
                <span style={{ color: 'var(--muted)', display: 'flex', alignItems: 'center', gap: '4px', fontSize: '11px', fontWeight: 600 }}>
                  <XCircle size={14} /> MISSING
                </span>
              )}
            </div>
            <div className="card-body" style={{ display: 'flex', flexDirection: 'column' }}>
              <p style={{ margin: 0, fontSize: '12px', color: 'var(--muted)', minHeight: '36px', flexGrow: 1 }}>{t.description}</p>
              <div className="kv" style={{ marginTop: '12px' }}><span>Category</span><span>{t.category}</span></div>
              <div className="kv"><span>License</span><span style={{ fontSize: '11px' }}>{t.license}</span></div>
              <div className="kv"><span>Binary</span><span className="mono small">{t.binary_name}</span></div>
              {t.version && (
                <div className="kv"><span>Version</span>
                  <span className="mono small" style={{ fontSize: '10px', maxWidth: '180px', textAlign: 'right',
                    overflow: 'hidden', textOverflow: 'ellipsis', whiteSpace: 'nowrap' }}>{t.version}</span>
                </div>
              )}
              {!t.installed && t.apt_package && (
                <button className="btn" onClick={() => installTool(t.id, t.name)}
                  disabled={installing[t.id]}
                  style={{ marginTop: '16px', width: '100%', justifyContent: 'center' }}>
                  {installing[t.id] ? <Loader2 size={14} className="spin" /> : <Download size={14} />}
                  {installing[t.id] ? 'Installing…' : 'Install via APT'}
                </button>
              )}
            </div>
          </div>
        ))}
      </div>
    </div>
  );
}
