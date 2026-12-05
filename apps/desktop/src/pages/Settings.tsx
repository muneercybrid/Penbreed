import { useEffect, useState } from 'react';
import { Save, User, Clock, AlertCircle, CheckCircle2 } from 'lucide-react';
import { settingsApi, type AppSettings } from '../api';

export default function Settings() {
  const [data, setData] = useState<AppSettings | null>(null);
  const [loading, setLoading] = useState(true);
  const [saving, setSaving] = useState(false);
  const [msg, setMsg] = useState<{ type: 'ok' | 'err'; text: string } | null>(null);

  useEffect(() => {
    settingsApi.get()
      .then(setData)
      .catch((e) => setMsg({ type: 'err', text: String(e) }))
      .finally(() => setLoading(false));
  }, []);

  const handleSave = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!data) return;
    setSaving(true); setMsg(null);
    try {
      await settingsApi.save(data);
      setMsg({ type: 'ok', text: 'Settings saved successfully.' });
    } catch (err) {
      setMsg({ type: 'err', text: String(err) });
    } finally { setSaving(false); }
  };

  if (loading) return <div className="page-container"><p className="muted">Loading settings…</p></div>;

  return (
    <div className="page-container" style={{ maxWidth: '600px' }}>
      <div className="page-header"><h1>Settings</h1></div>

      {msg && (
        <div className={`alert ${msg.type === 'err' ? 'error' : 'success'}`}
          style={{ marginBottom: '20px', display: 'flex', alignItems: 'center', gap: '8px' }}>
          {msg.type === 'ok' ? <CheckCircle2 size={16} /> : <AlertCircle size={16} />}
          {msg.text}
        </div>
      )}

      <form onSubmit={handleSave} className="card">
        <div className="card-head"><h2>Application Configuration</h2></div>
        <div className="card-body" style={{ gap: '20px' }}>
          <div className="form-group">
            <label><User size={14} /> Operator Name</label>
            <input type="text" value={data?.operator_name || ''}
              onChange={(e) => setData({ ...data!, operator_name: e.target.value })}
              placeholder="e.g. mun33r" />
          </div>
          <div className="form-group">
            <label><Clock size={14} /> Default Task Timeout (seconds)</label>
            <input type="number" value={data?.default_timeout || 300}
              onChange={(e) => setData({ ...data!, default_timeout: parseInt(e.target.value) || 0 })}
              min={10} />
          </div>
          <button type="submit" className="btn" disabled={saving}
            style={{ alignSelf: 'flex-start', marginTop: '10px' }}>
            <Save size={14} />
            {saving ? 'Saving…' : 'Save Configuration'}
          </button>
        </div>
      </form>
    </div>
  );
}
