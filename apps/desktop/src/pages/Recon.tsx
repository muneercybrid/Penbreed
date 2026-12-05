import { useCallback, useEffect, useState } from 'react';
import { Play, Terminal, CheckCircle2, XCircle, Loader2, Clock, StopCircle } from 'lucide-react';

interface Task {
  id: string; name: string; tool_id: string; target: string; status: string;
  exit_code: number | null; stdout: string; stderr: string;
  created_at: string; started_at: string | null; completed_at: string | null;
}

export default function Recon() {
  const [tasks, setTasks] = useState<Task[]>([]);
  const [target, setTarget] = useState('127.0.0.1');
  const [running, setRunning] = useState(false);
  const [selected, setSelected] = useState<Task | null>(null);

  const loadTasks = useCallback(async () => {
    try {
      const res = await fetch('/api/tasks');
      const data = await res.json();
      if (Array.isArray(data)) setTasks(data);
    } catch { /* ignore */ }
  }, []);

  useEffect(() => {
    loadTasks();
    const id = setInterval(loadTasks, 1500);
    return () => clearInterval(id);
  }, [loadTasks]);

  useEffect(() => {
    if (!selected) return;
    if (['completed', 'failed', 'cancelled'].includes(selected.status)) return;
    const id = setInterval(async () => {
      try {
        const res = await fetch(`/api/tasks/${selected.id}`);
        setSelected(await res.json());
      } catch { /* ignore */ }
    }, 1000);
    return () => clearInterval(id);
  }, [selected?.id, selected?.status]);

  const runTask = async () => {
    setRunning(true);
    try {
      const res = await fetch('/api/tasks/run', {
        method: 'POST', headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ target }),
      });
      const data = await res.json();
      if (data.error) { alert(`Error: ${data.error}`); }
      else {
        await loadTasks();
        const t = await fetch(`/api/tasks/${data.task_id}`).then(r => r.json());
        setSelected(t);
      }
    } catch (e) { alert(String(e)); }
    finally { setRunning(false); }
  };

  const cancelTask = async () => {
    if (!selected) return;
    await fetch(`/api/tasks/${selected.id}/cancel`, { method: 'POST' });
    setSelected({ ...selected, status: 'cancelled' });
    loadTasks();
  };

  return (
    <div className="page-container">
      <div className="page-header"><h1>Reconnaissance</h1></div>

      <div className="card" style={{ marginBottom: '20px' }}>
        <div className="card-head"><Terminal size={16} className="accent" /><h2>Run Task</h2></div>
        <div className="card-body">
          <div style={{ display: 'flex', gap: '12px', alignItems: 'flex-end' }}>
            <div className="form-group" style={{ flex: 1 }}>
              <label>Target</label>
              <input type="text" value={target} onChange={(e) => setTarget(e.target.value)} />
            </div>
            <button className="btn" onClick={runTask} disabled={running}>
              <Play size={14} /> {running ? 'Starting…' : 'Start Nmap'}
            </button>
          </div>
        </div>
      </div>

      <div style={{ display: 'grid', gridTemplateColumns: '350px 1fr', gap: '20px' }}>
        <div className="card">
          <div className="card-head"><h2>History</h2></div>
          <div style={{ maxHeight: '500px', overflowY: 'auto' }}>
            {tasks.length === 0 && <p className="muted" style={{ padding: '16px' }}>No tasks yet.</p>}
            {tasks.map(t => (
              <div key={t.id} onClick={async () => setSelected(await fetch(`/api/tasks/${t.id}`).then(r => r.json()))}
                style={{ padding: '12px 16px', borderBottom: '1px solid var(--border)', cursor: 'pointer',
                         background: selected?.id === t.id ? 'var(--surface-2)' : 'transparent' }}>
                <div style={{ display: 'flex', alignItems: 'center', gap: '8px', marginBottom: '4px' }}>
                  <StatusIcon status={t.status} /><span style={{ fontWeight: 500 }}>{t.target}</span>
                </div>
                <div style={{ fontSize: '11px', color: 'var(--muted)', fontFamily: 'var(--mono)' }}>
                  {new Date(t.created_at).toLocaleTimeString()} · {t.tool_id}
                </div>
              </div>
            ))}
          </div>
        </div>

        <div className="card">
          <div className="card-head"><h2>Output</h2></div>
          <div style={{ padding: '16px' }}>
            {!selected ? <p className="muted">Select a task.</p> : (
              <>
                <div style={{ marginBottom: '12px', display: 'flex', gap: '12px', alignItems: 'center' }}>
                  <StatusBadge status={selected.status} />
                  {selected.exit_code !== null && <span style={{ fontSize: '12px', color: 'var(--muted)' }}>exit: {selected.exit_code}</span>}
                  {['running', 'pending'].includes(selected.status) && (
                    <button className="btn" onClick={cancelTask}
                      style={{ marginLeft: 'auto', color: 'var(--danger)', borderColor: 'var(--danger)' }}>
                      <StopCircle size={14} /> Stop
                    </button>
                  )}
                </div>
                <pre style={{ background: 'var(--bg)', padding: '12px', borderRadius: 'var(--radius)',
                              fontFamily: 'var(--mono)', fontSize: '12px', overflow: 'auto',
                              maxHeight: '400px', whiteSpace: 'pre-wrap' }}>
                  {selected.stdout || selected.stderr || '(no output yet)'}
                </pre>
              </>
            )}
          </div>
        </div>
      </div>
    </div>
  );
}

function StatusIcon({ status }: { status: string }) {
  if (['running','pending'].includes(status)) return <Loader2 size={14} className="accent spin" />;
  if (status === 'completed') return <CheckCircle2 size={14} className="ok" />;
  if (status === 'failed') return <XCircle size={14} className="err" />;
  if (status === 'cancelled') return <XCircle size={14} className="muted" />;
  return <Clock size={14} className="muted" />;
}

function StatusBadge({ status }: { status: string }) {
  const colors: Record<string, { bg: string; fg: string }> = {
    pending: { bg: 'rgba(122,133,128,0.15)', fg: 'var(--muted)' },
    running: { bg: 'rgba(16,185,129,0.15)', fg: 'var(--accent)' },
    completed: { bg: 'rgba(16,185,129,0.2)', fg: 'var(--accent)' },
    failed: { bg: 'rgba(239,68,68,0.15)', fg: 'var(--danger)' },
    cancelled: { bg: 'rgba(122,133,128,0.15)', fg: 'var(--muted)' },
  };
  const c = colors[status] || colors.pending;
  return <span style={{ background: c.bg, color: c.fg, padding: '2px 8px', borderRadius: '99px',
                        fontSize: '11px', textTransform: 'uppercase', letterSpacing: '0.5px', fontWeight: 600 }}>{status}</span>;
}
