import React, { useState } from 'react';
import {
  House, Zap, Download, Shuffle, HeartPulse, BarChart2,
  Sliders, Terminal, FileCode, Server, Gauge, Flame,
  Activity, GitBranch, Bot, Webhook, CheckCircle, LineChart,
  Database, Cpu, Shield, Wrench
} from 'lucide-react';

const DOC_GROUPS = [
  {
    group: 'Getting Started',
    items: [
      { id: 'introduction', label: 'Introduction', icon: House },
      { id: 'quickstart', label: 'Quickstart', icon: Zap },
      { id: 'installation', label: 'Installation', icon: Download },
    ],
  },
  {
    group: 'Concepts',
    items: [
      { id: 'algorithms', label: 'Algorithms', icon: Shuffle },
      { id: 'health-checks', label: 'Health Checks', icon: HeartPulse },
      { id: 'metrics', label: 'Metrics', icon: BarChart2 },
    ],
  },
  {
    group: 'Configuration',
    items: [
      { id: 'configuration', label: 'Configuration', icon: Sliders },
      { id: 'cli', label: 'CLI Reference', icon: Terminal },
      { id: 'examples', label: 'Examples', icon: FileCode },
    ],
  },
  {
    group: 'Deployment',
    items: [{ id: 'deployment', label: 'Linux & Docker', icon: Server }],
  },
  {
    group: 'Testing',
    items: [
      { id: 'benchmarks', label: 'Benchmarks', icon: Gauge },
      { id: 'load-testing', label: 'Load Testing', icon: Flame },
    ],
  },
  {
    group: 'Integration',
    items: [
      { id: 'monitoring', label: 'Monitoring', icon: Activity },
      { id: 'cicd', label: 'CI/CD Integration', icon: GitBranch },
      { id: 'ai-agents', label: 'AI Agents', icon: Bot },
    ],
  },
  {
    group: 'API',
    items: [
      { id: 'admin-api', label: 'Admin API', icon: Webhook },
      { id: 'api-health', label: 'GET /health', icon: CheckCircle },
      { id: 'api-metrics', label: 'GET /metrics', icon: LineChart },
      { id: 'api-prometheus', label: 'GET /prometheus', icon: Database },
    ],
  },
  {
    group: 'Advanced',
    items: [
      { id: 'performance-tuning', label: 'Performance Tuning', icon: Cpu },
      { id: 'security', label: 'Security', icon: Shield },
      { id: 'troubleshooting', label: 'Troubleshooting', icon: Wrench },
    ],
  },
];

export default function App() {
  const [view, setView] = useState('home');
  const [algo, setAlgo] = useState('round_robin');
  const [rrIndex, setRrIndex] = useState(0);
  const [lastHit, setLastHit] = useState(null);
  const [log, setLog] = useState('Click "Send Request" to route traffic, or toggle a backend circuit.');
  const [backends, setBackends] = useState([
    { id: 'api-1', addr: '10.0.1.10:9001', conns: 2, healthy: true },
    { id: 'api-2', addr: '10.0.1.11:9001', conns: 1, healthy: true },
    { id: 'api-3', addr: '10.0.1.12:9001', conns: 4, healthy: true },
  ]);

  function sendRequest() {
    const healthy = backends.filter((b) => b.healthy);
    if (healthy.length === 0) {
      setLog('503 Service Unavailable: all backends open');
      setLastHit(null);
      return;
    }
    let chosen;
    if (algo === 'round_robin') {
      chosen = healthy[rrIndex % healthy.length];
      setRrIndex((i) => i + 1);
    } else if (algo === 'least_connections') {
      chosen = healthy.reduce((a, b) => (a.conns <= b.conns ? a : b));
    } else {
      const a = healthy[Math.floor(Math.random() * healthy.length)];
      const b = healthy[Math.floor(Math.random() * healthy.length)];
      chosen = a.conns <= b.conns ? a : b;
    }
    setBackends((prev) =>
      prev.map((b) => (b.id === chosen.id ? { ...b, conns: b.conns + 1 } : b))
    );
    setLastHit(chosen.id);
    setLog(`200 OK → routed to ${chosen.id} (${chosen.addr}) via ${algo}`);
  }

  function toggleHealth(id) {
    setBackends((prev) =>
      prev.map((b) => (b.id === id ? { ...b, healthy: !b.healthy } : b))
    );
  }

  return (
    <>
      <header className="nav">
        <div className="container nav-inner">
          <a href="#top" className="brand" onClick={() => setView('home')}>
            <span className="brand-mark">Fe</span>
            <span>FerrumLB</span>
          </a>
          <nav className="nav-links">
            <a href="#features" onClick={() => setView('home')}>Capabilities</a>
            <a href="#algorithms" onClick={() => setView('home')}>Algorithms</a>
            <a
              href="#docs"
              style={view === 'docs' ? { color: 'var(--gold)' } : undefined}
              onClick={(e) => {
                e.preventDefault();
                setView('docs');
                window.scrollTo(0, 0);
              }}
            >
              Documentation
            </a>
            <a href="https://github.com/vanshgotit/FerrumLB" target="_blank" rel="noreferrer">GitHub</a>
          </nav>
          <button className="btn btn-primary" onClick={() => setView(view === 'docs' ? 'home' : 'docs')}>
            {view === 'docs' ? 'Back to Site' : 'Read Docs'}
          </button>
        </div>
      </header>

      {view === 'home' ? (
        <main>
          <section className="hero">
            <div className="container hero-grid">
              <div>
                <div className="eyebrow">Rust • Tokio • Hyper</div>
                <h1>Route L4 &amp; L7 traffic with <span>zero lock contention</span>.</h1>
                <p className="hero-copy">
                  FerrumLB is a standalone TCP and HTTP reverse proxy with 7 load-balancing algorithms,
                  per-backend circuit breakers, active health probes, and a live JSON Admin API.
                </p>
                <div className="hero-actions">
                  <a href="#install" className="btn btn-primary">Install FerrumLB</a>
                  <button className="btn btn-outline" onClick={() => setView('docs')}>Documentation</button>
                </div>
              </div>

              <div className="sim">
                <div className="sim-head">
                  <span>LIVE ROUTING SIMULATOR</span>
                  <button className="btn btn-primary" style={{ padding: '5px 12px', fontSize: '0.78rem' }} onClick={sendRequest}>
                    Send Request
                  </button>
                </div>
                <div className="sim-controls">
                  {['round_robin', 'least_connections', 'power_of_two'].map((name) => (
                    <button
                      key={name}
                      className={`chip ${algo === name ? 'active' : ''}`}
                      onClick={() => {
                        setAlgo(name);
                        setLog(`Strategy switched to ${name}`);
                      }}
                    >
                      {name}
                    </button>
                  ))}
                </div>
                <div className="backends">
                  {backends.map((b) => (
                    <div key={b.id} className={`backend-row ${b.id === lastHit ? 'hit' : ''} ${!b.healthy ? 'down' : ''}`}>
                      <span>{b.id} ({b.addr})</span>
                      <span>conns: {b.conns}</span>
                      <button className="status-pill" onClick={() => toggleHealth(b.id)}>
                        {b.healthy ? 'CLOSED' : 'OPEN'}
                      </button>
                    </div>
                  ))}
                </div>
                <div className="sim-log">{log}</div>
              </div>
            </div>
          </section>

          <section id="features" className="section">
            <div className="container">
              <div className="section-head">
                <h2>Capabilities</h2>
                <p>Core proxy, reliability, and control-plane primitives.</p>
              </div>
              <div className="grid-3">
                <div className="card"><h3>TCP &amp; HTTP/1.1 Streaming</h3><p>Bidirectional <code>copy_bidirectional</code> for Layer 4 and Hyper connection pooling with WebSocket upgrades for Layer 7.</p></div>
                <div className="card"><h3>Circuit Breakers &amp; Failover</h3><p>Automatic Closed → Open → Half-Open transitions with configurable failure thresholds and recovery windows.</p></div>
                <div className="card"><h3>Dynamic Admin API</h3><p>Add or remove backends at runtime via <code>POST /backends</code> and <code>DELETE /backends/{'{id}'}</code>.</p></div>
                <div className="card"><h3>Prometheus &amp; Grafana</h3><p>Lock-free atomic counters exposed at <code>/metrics</code> and <code>/prometheus</code> with pre-built dashboards.</p></div>
                <div className="card"><h3>IP Filtering &amp; Rate Limiting</h3><p>Per-IP token-bucket rate limiting, allowlist/blocklist filtering, and TLS termination via <code>tokio-rustls</code>.</p></div>
                <div className="card"><h3>Graceful Draining</h3><p>Handles <code>Ctrl+C</code> and <code>SIGTERM</code> cleanly, draining in-flight connections before shutdown.</p></div>
              </div>
            </div>
          </section>

          <section id="install" className="section" style={{ borderBottom: 'none' }}>
            <div className="container">
              <div className="section-head">
                <h2>Install</h2>
                <p>Build from source with Cargo or run the Docker image.</p>
              </div>
              <pre className="code-block"><code>{`cargo install --git https://github.com/vanshgotit/FerrumLB.git --locked\nferrumlb validate --config ferrumlb.toml\nferrumlb start --config ferrumlb.toml`}</code></pre>
            </div>
          </section>
        </main>
      ) : (
        <main className="container" style={{ display: 'grid', gridTemplateColumns: '260px 1fr', gap: 40, padding: '40px 0 80px', alignItems: 'start' }}>
          <aside style={{ position: 'sticky', top: 84, maxHeight: 'calc(100vh - 104px)', overflowY: 'auto', background: 'var(--surface)', border: '1px solid var(--border)', borderRadius: 8, padding: 18, fontSize: '0.86rem' }}>
            {DOC_GROUPS.map((g) => (
              <div key={g.group} style={{ marginBottom: 18 }}>
                <div style={{ fontFamily: 'var(--mono)', fontSize: '0.72rem', textTransform: 'uppercase', letterSpacing: '0.08em', color: 'var(--gold)', marginBottom: 8 }}>
                  {g.group}
                </div>
                {g.items.map((item) => {
                  const Icon = item.icon;
                  return (
                    <a
                      key={item.id}
                      href={`#${item.id}`}
                      style={{ display: 'flex', alignItems: 'center', gap: 8, padding: '5px 6px', borderRadius: 5, color: 'var(--muted)' }}
                    >
                      <Icon size={15} color="var(--primary-bright)" />
                      <span>{item.label}</span>
                    </a>
                  );
                })}
              </div>
            ))}
          </aside>

          <article>
            <h1 id="introduction" style={{ fontFamily: 'var(--display)', fontSize: '2.2rem', marginBottom: 12 }}>FerrumLB Documentation</h1>
            <p style={{ color: 'var(--muted)', marginBottom: 24 }}>Standalone Layer 4/7 load balancer and reverse proxy written in Rust with Tokio and Hyper.</p>

            <h2 id="quickstart" style={{ fontFamily: 'var(--display)', margin: '32px 0 12px', paddingTop: 20, borderTop: '1px solid var(--border)' }}>Quickstart</h2>
            <pre className="code-block"><code>{`[server]\nlisten = "127.0.0.1:8080"\nmode = "http"\nstrategy = "round_robin"\n\n[admin]\nlisten = "127.0.0.1:9090"\n\n[[backends]]\nid = "api-1"\naddress = "127.0.0.1:9001"\nweight = 1`}</code></pre>

            <h2 id="installation" style={{ fontFamily: 'var(--display)', margin: '32px 0 12px', paddingTop: 20, borderTop: '1px solid var(--border)' }}>Installation</h2>
            <pre className="code-block"><code>{`cargo install --git https://github.com/vanshgotit/FerrumLB.git --locked\nsh scripts/install.sh`}</code></pre>

            <h2 id="algorithms" style={{ fontFamily: 'var(--display)', margin: '32px 0 12px', paddingTop: 20, borderTop: '1px solid var(--border)' }}>Algorithms</h2>
            <p style={{ color: 'var(--muted)' }}>Supported: <code>round_robin</code>, <code>weighted_round_robin</code>, <code>least_connections</code>, <code>random</code>, <code>ip_hash</code>, <code>power_of_two</code>, <code>fastest_response</code>.</p>

            <h2 id="health-checks" style={{ fontFamily: 'var(--display)', margin: '32px 0 12px', paddingTop: 20, borderTop: '1px solid var(--border)' }}>Health Checks</h2>
            <p style={{ color: 'var(--muted)' }}>Active TCP health checks probe backends on <code>health_check_interval_ms</code>. Circuit breakers transition <code>Closed → Open → HalfOpen</code> after <code>failure_threshold</code> failures.</p>

            <h2 id="metrics" style={{ fontFamily: 'var(--display)', margin: '32px 0 12px', paddingTop: 20, borderTop: '1px solid var(--border)' }}>Metrics</h2>
            <p style={{ color: 'var(--muted)' }}>Lock-free atomic counters: <code>ferrumlb_requests_total</code>, <code>ferrumlb_requests_failed_total</code>, <code>ferrumlb_bytes_forwarded_total</code>, <code>ferrumlb_active_connections</code>.</p>

            <h2 id="configuration" style={{ fontFamily: 'var(--display)', margin: '32px 0 12px', paddingTop: 20, borderTop: '1px solid var(--border)' }}>Configuration</h2>
            <p style={{ color: 'var(--muted)' }}>Sections: <code>[server]</code>, <code>[logging]</code>, <code>[reliability]</code>, <code>[admin]</code>, <code>[security]</code>, and <code>[[backends]]</code>.</p>

            <h2 id="cli" style={{ fontFamily: 'var(--display)', margin: '32px 0 12px', paddingTop: 20, borderTop: '1px solid var(--border)' }}>CLI Reference</h2>
            <pre className="code-block"><code>{`ferrumlb validate --config ferrumlb.toml\nferrumlb start --config ferrumlb.toml`}</code></pre>

            <h2 id="examples" style={{ fontFamily: 'var(--display)', margin: '32px 0 12px', paddingTop: 20, borderTop: '1px solid var(--border)' }}>Examples</h2>
            <p style={{ color: 'var(--muted)' }}>Use <code>mode = "http"</code> for Layer 7 Hyper proxying or <code>mode = "tcp"</code> for Layer 4 bidirectional forwarding.</p>

            <h2 id="deployment" style={{ fontFamily: 'var(--display)', margin: '32px 0 12px', paddingTop: 20, borderTop: '1px solid var(--border)' }}>Linux &amp; Docker</h2>
            <pre className="code-block"><code>{`docker build -t ferrumlb:latest .\ndocker run -p 8080:8080 -p 9090:9090 ferrumlb:latest`}</code></pre>

            <h2 id="benchmarks" style={{ fontFamily: 'var(--display)', margin: '32px 0 12px', paddingTop: 20, borderTop: '1px solid var(--border)' }}>Benchmarks</h2>
            <pre className="code-block"><code>{`cargo test --test stress_test --release`}</code></pre>

            <h2 id="load-testing" style={{ fontFamily: 'var(--display)', margin: '32px 0 12px', paddingTop: 20, borderTop: '1px solid var(--border)' }}>Load Testing</h2>
            <pre className="code-block"><code>{`oha -z 30s -c 100 http://127.0.0.1:8080/`}</code></pre>

            <h2 id="monitoring" style={{ fontFamily: 'var(--display)', margin: '32px 0 12px', paddingTop: 20, borderTop: '1px solid var(--border)' }}>Monitoring</h2>
            <p style={{ color: 'var(--muted)' }}>Prometheus scrape config: <code>deploy/prometheus.yml</code>. Grafana dashboard: <code>deploy/grafana-dashboard.json</code>.</p>

            <h2 id="cicd" style={{ fontFamily: 'var(--display)', margin: '32px 0 12px', paddingTop: 20, borderTop: '1px solid var(--border)' }}>CI/CD Integration</h2>
            <p style={{ color: 'var(--muted)' }}>GitHub Actions workflow in <code>.github/workflows/ci.yml</code> runs <code>cargo test --locked</code> and <code>cargo clippy</code> on Ubuntu and macOS.</p>

            <h2 id="ai-agents" style={{ fontFamily: 'var(--display)', margin: '32px 0 12px', paddingTop: 20, borderTop: '1px solid var(--border)' }}>AI Agents</h2>
            <p style={{ color: 'var(--muted)' }}>Manage backends dynamically via <code>GET /backends</code>, <code>POST /backends</code>, and <code>DELETE /backends/{'{id}'}</code>.</p>

            <h2 id="admin-api" style={{ fontFamily: 'var(--display)', margin: '32px 0 12px', paddingTop: 20, borderTop: '1px solid var(--border)' }}>Admin API</h2>
            <p style={{ color: 'var(--muted)' }}>Endpoints on <code>admin.listen</code>: <code>GET /health</code>, <code>GET /backends</code>, <code>POST /backends</code>, <code>DELETE /backends/{'{id}'}</code>, <code>GET /config</code>, <code>GET /metrics</code>, <code>GET /prometheus</code>.</p>

            <h2 id="api-health" style={{ fontFamily: 'var(--display)', margin: '32px 0 12px', paddingTop: 20, borderTop: '1px solid var(--border)' }}>GET /health</h2>
            <pre className="code-block"><code>{`{"status":"ok"}`}</code></pre>

            <h2 id="api-metrics" style={{ fontFamily: 'var(--display)', margin: '32px 0 12px', paddingTop: 20, borderTop: '1px solid var(--border)' }}>GET /metrics</h2>
            <p style={{ color: 'var(--muted)' }}>Returns Prometheus <code>0.0.4</code> text exposition format.</p>

            <h2 id="api-prometheus" style={{ fontFamily: 'var(--display)', margin: '32px 0 12px', paddingTop: 20, borderTop: '1px solid var(--border)' }}>GET /prometheus</h2>
            <p style={{ color: 'var(--muted)' }}>Alias for <code>GET /metrics</code>.</p>

            <h2 id="performance-tuning" style={{ fontFamily: 'var(--display)', margin: '32px 0 12px', paddingTop: 20, borderTop: '1px solid var(--border)' }}>Performance Tuning</h2>
            <p style={{ color: 'var(--muted)' }}>Release profile uses <code>lto = "thin"</code>, <code>codegen-units = 1</code>, <code>opt-level = 3</code>.</p>

            <h2 id="security" style={{ fontFamily: 'var(--display)', margin: '32px 0 12px', paddingTop: 20, borderTop: '1px solid var(--border)' }}>Security</h2>
            <p style={{ color: 'var(--muted)' }}>Configure <code>[security]</code> with <code>allowlist</code>, <code>blocklist</code>, <code>rate_limit_rps</code>, and <code>rate_limit_burst</code>, plus TLS termination via <code>tokio-rustls</code>.</p>

            <h2 id="troubleshooting" style={{ fontFamily: 'var(--display)', margin: '32px 0 12px', paddingTop: 20, borderTop: '1px solid var(--border)' }}>Troubleshooting</h2>
            <p style={{ color: 'var(--muted)' }}>Run with <code>RUST_LOG=debug ferrumlb start --config ferrumlb.toml</code> for verbose diagnostics.</p>
          </article>
        </main>
      )}

      <footer className="footer">
        <div className="container footer-inner">
          <span>FerrumLB — Rust, Tokio, Hyper.</span>
          <a href="https://github.com/vanshgotit/FerrumLB" target="_blank" rel="noreferrer">GitHub</a>
        </div>
      </footer>
    </>
  );
}
