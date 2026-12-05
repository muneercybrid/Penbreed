import { Construction } from 'lucide-react';

export function Placeholder({ title }: { title: string }) {
  return (
    <div className="placeholder-page">
      <Construction size={48} className="accent" />
      <h2>{title}</h2>
      <p className="muted">
        This module is not yet implemented. It will be built in a future milestone.
      </p>
      <span className="tag">Status: Pending Development</span>
    </div>
  );
}
