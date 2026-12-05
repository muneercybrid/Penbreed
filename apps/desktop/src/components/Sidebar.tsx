import { NavLink } from 'react-router-dom';
import { Activity, Briefcase, Search, Network, ShieldAlert, Globe,
         Wifi, Key, Target, Terminal, FileSearch, FileText,
         Wrench, Bot, Settings } from 'lucide-react';

const navItems = [
  { path: '/', label: 'Overview', icon: Activity },
  { path: '/projects', label: 'Projects & Engagements', icon: Briefcase },
  { path: '/recon', label: 'Reconnaissance', icon: Search },
  { path: '/network', label: 'Network Security', icon: Network },
  { path: '/vulnerability', label: 'Vulnerability Assessment', icon: ShieldAlert },
  { path: '/web', label: 'Web Security', icon: Globe },
  { path: '/wireless', label: 'Wireless Security', icon: Wifi },
  { path: '/password', label: 'Password Auditing', icon: Key },
  { path: '/exploitation', label: 'Exploitation & Validation', icon: Target },
  { path: '/linux', label: 'Linux Auditing', icon: Terminal },
  { path: '/forensics', label: 'Digital Forensics', icon: FileSearch },
  { path: '/threat', label: 'Threat Intelligence', icon: FileText },
  { path: '/reports', label: 'Reports', icon: FileText },
  { path: '/tools', label: 'Tool Centre', icon: Wrench },
  { path: '/terminal', label: 'Integrated Terminal', icon: Terminal },
  { path: '/ai', label: 'AI Assistant', icon: Bot },
  { path: '/settings', label: 'Settings', icon: Settings },
];

export function Sidebar() {
  return (
    <aside className="sidebar">
      <div className="sidebar-header">
        <Activity size={24} className="accent" />
        <span>Penbreed</span>
      </div>
      <nav className="sidebar-nav">
        {navItems.map((item) => (
          <NavLink key={item.path} to={item.path}
            className={({ isActive }) => `nav-item ${isActive ? 'active' : ''}`}>
            <item.icon size={16} />
            <span>{item.label}</span>
          </NavLink>
        ))}
      </nav>
    </aside>
  );
}
