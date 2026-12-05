import { BrowserRouter, Routes, Route, Navigate } from 'react-router-dom';
import { Sidebar } from './components/Sidebar';
import { ErrorBoundary } from './components/ErrorBoundary';
import Overview from './pages/Overview';
import { Placeholder } from './pages/Placeholder';
import Settings from './pages/Settings';
import Recon from './pages/Recon';
import ToolCentre from './pages/ToolCentre';
import NetworkScan from './pages/Network';
import WebSecurity from './pages/WebSecurity';

export default function App() {
  return (
    <BrowserRouter>
      <div className="app-layout">
        <Sidebar />
        <main className="app-content">
          <ErrorBoundary>
            <Routes>
              <Route path="/" element={<Overview />} />
              <Route path="/settings" element={<Settings />} />
              <Route path="/recon" element={<Recon />} />
              <Route path="/tools" element={<ToolCentre />} />
              <Route path="/network" element={<NetworkScan />} />

              <Route path="/projects" element={<Placeholder title="Projects & Engagements" />} />
              <Route path="/vulnerability" element={<Placeholder title="Vulnerability Assessment" />} />
              <Route path="/web" element={<WebSecurity />} />
              <Route path="/wireless" element={<Placeholder title="Wireless Security" />} />
              <Route path="/password" element={<Placeholder title="Password Auditing" />} />
              <Route path="/exploitation" element={<Placeholder title="Exploitation & Validation" />} />
              <Route path="/linux" element={<Placeholder title="Linux Auditing" />} />
              <Route path="/forensics" element={<Placeholder title="Digital Forensics" />} />
              <Route path="/threat" element={<Placeholder title="Threat Intelligence" />} />
              <Route path="/reports" element={<Placeholder title="Reports" />} />
              <Route path="/terminal" element={<Placeholder title="Integrated Terminal" />} />
              <Route path="/ai" element={<Placeholder title="AI Assistant" />} />

              <Route path="*" element={<Navigate to="/" replace />} />
            </Routes>
          </ErrorBoundary>
        </main>
      </div>
    </BrowserRouter>
  );
}
