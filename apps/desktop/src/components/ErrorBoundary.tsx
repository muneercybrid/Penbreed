import { Component, ErrorInfo, ReactNode } from 'react';

interface Props { children: ReactNode; }
interface State { hasError: boolean; error: Error | null; }

export class ErrorBoundary extends Component<Props, State> {
  public state: State = { hasError: false, error: null };

  public static getDerivedStateFromError(error: Error): State {
    return { hasError: true, error };
  }

  public componentDidCatch(error: Error, errorInfo: ErrorInfo) {
    console.error("Uncaught React error:", error, errorInfo);
  }

  public render() {
    if (this.state.hasError) {
      return (
        <div style={{ padding: '40px', color: 'var(--danger)' }}>
          <h2>Something went wrong rendering this page.</h2>
          <pre style={{ background: 'var(--bg)', padding: '16px', marginTop: '16px', borderRadius: '8px' }}>
            {this.state.error?.message}
          </pre>
          <button className="btn" onClick={() => window.location.reload()} style={{ marginTop: '16px' }}>
            Reload Page
          </button>
        </div>
      );
    }
    return this.props.children;
  }
}
