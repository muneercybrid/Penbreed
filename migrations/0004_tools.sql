CREATE TABLE tool_catalogue (
    id            TEXT PRIMARY KEY,
    name          TEXT NOT NULL,
    description   TEXT NOT NULL,
    category      TEXT NOT NULL,
    license       TEXT NOT NULL,
    apt_package   TEXT,
    binary_name   TEXT NOT NULL,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT now()
);

INSERT INTO tool_catalogue (id, name, description, category, license, apt_package, binary_name) VALUES
('nmap',      'Nmap',      'Network exploration and security auditing',        'Network',       'NPSL',       'nmap',      'nmap'),
('rustscan',  'RustScan',  'Fast port scanner',                                'Network',       'Apache-2.0', 'rustscan',  'rustscan'),
('masscan',   'Masscan',   'TCP port scanner, spews SYN packets',              'Network',       'AGPL-3.0',   'masscan',   'masscan'),
('subfinder', 'Subfinder', 'Subdomain discovery tool',                         'Recon',         'MIT',        'subfinder', 'subfinder'),
('amass',     'Amass',     'In-depth attack surface mapping',                  'Recon',         'Apache-2.0', 'amass',     'amass'),
('nuclei',    'Nuclei',    'Fast vulnerability scanner',                       'Vulnerability', 'MIT',        'nuclei',    'nuclei'),
('trivy',     'Trivy',     'Vulnerability scanner',                            'Vulnerability', 'Apache-2.0', 'trivy',     'trivy'),
('gobuster',  'Gobuster',  'Directory/file & DNS busting tool',                'Web',           'Apache-2.0', 'gobuster',  'gobuster'),
('nikto',     'Nikto',     'Web server scanner',                               'Web',           'GPL-2.0',    'nikto',     'nikto'),
('hydra',     'Hydra',     'Network logon cracker',                            'Password',      'AGPL-3.0',   'hydra',     'hydra'),
('hashcat',   'Hashcat',   'Advanced password recovery',                       'Password',      'MIT',        'hashcat',   'hashcat'),
('john',      'John the Ripper', 'Password cracker',                           'Password',      'GPL-2.0',    'john',      'john'),
('aircrack-ng','Aircrack-ng','Wireless network security assessment',           'Wireless',      'GPL-2.0',    'aircrack-ng','aircrack-ng'),
('tshark',    'TShark',    'Network protocol analyzer',                        'Network',       'GPL-2.0',    'tshark',    'tshark'),
('lynis',     'Lynis',     'Security auditing tool for Linux',                 'System',        'GPL-3.0',    'lynis',     'lynis'),
('ffuf',      'FFUF',      'Fast web fuzzer (directory/file/DNS/vhost)',       'Web',           'MIT',        'ffuf',      'ffuf'),
('feroxbuster','Feroxbuster','Fast, recursive content discovery',              'Web',           'MIT',        'feroxbuster','feroxbuster'),
('sqlmap',    'SQLmap',    'Automatic SQL injection tool',                     'Exploitation',  'GPL-2.0',    'sqlmap',    'sqlmap'),
('metasploit','Metasploit','Penetration testing framework',                    'Exploitation',  'BSD-3',      'metasploit-framework','msfconsole'),
('httpx',     'HTTPX',     'Fast multi-purpose HTTP toolkit',                  'Recon',         'MIT',        'httpx-toolkit','httpx'),
('medusa',    'Medusa',    'Parallel login brute-forcer',                      'Password',      'GPL-2.0',    'medusa',    'medusa'),
('hping3',    'hping3',    'TCP/IP packet assembler/analyzer',                 'Network',       'GPL-2.0',    'hping3',    'hping3'),
('dirb',      'DIRB',      'Web content scanner (dictionary-based)',           'Web',           'GPL-2.0',    'dirb',      'dirb'),
('wpscan',    'WPScan',    'WordPress vulnerability scanner',                  'Web',           'GPL-3.0',    'wpscan',    'wpscan'),
('enum4linux','Enum4linux','Windows/Samba enumeration tool',                   'Network',       'GPL-2.0',    'enum4linux','enum4linux')
ON CONFLICT (id) DO NOTHING;
