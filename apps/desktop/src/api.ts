export interface DbHealth {
  connected: boolean;
  server_version: string | null;
  error: string | null;
}

export interface SystemInfo {
  cpu_count: number;
  total_mem_kb: number;
  available_mem_kb: number;
  process_rss_kb: number;
}

export interface AppSettings {
  operator_name: string;
  default_timeout: number;
}

export const api = {
  dbHealth: async (): Promise<DbHealth> => {
    const res = await fetch('/api/health');
    if (!res.ok) throw new Error(`HTTP ${res.status}`);
    return res.json();
  },
  systemInfo: async (): Promise<SystemInfo> => {
    const res = await fetch('/api/system');
    if (!res.ok) throw new Error(`HTTP ${res.status}`);
    return res.json();
  },
};

export const settingsApi = {
  get: async (): Promise<AppSettings> => {
    const res = await fetch('/api/settings');
    if (!res.ok) throw new Error(`HTTP ${res.status}`);
    return res.json();
  },
  save: async (data: AppSettings): Promise<void> => {
    const res = await fetch('/api/settings', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(data),
    });
    if (!res.ok) throw new Error(`HTTP ${res.status}`);
  },
};
