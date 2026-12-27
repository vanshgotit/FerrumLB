# FerrumLB 🦀

### A High-Performance Load Balancer & Reverse Proxy Written in Rust

FerrumLB is a lightweight, asynchronous load balancer built with **Rust and Tokio**, designed to efficiently distribute network traffic across multiple backend servers.

Supporting both **Layer 4 (TCP)** and **Layer 7 (HTTP)** proxying, FerrumLB provides multiple load-balancing strategies, backend health monitoring, circuit breaking, and configurable reliability controls.

<p align="center">
  <a href="https://ferrumlb.netlify.app/">Website</a> ·
  <a href="https://github.com/vanshgotit/FerrumLB">GitHub Repository</a>
</p>

---

## ✨ Features

- **Layer 4 & Layer 7 Proxying** – TCP load balancing and HTTP reverse proxying.
- **Multiple Load Balancing Algorithms** – Choose the strategy that best fits your workload.
- **Backend Health Monitoring** – Periodically checks backend availability.
- **Circuit Breaker** – Helps prevent repeated requests to failing upstream servers.
- **Automatic Failover** – Retries alternative backends when upstream connections fail.
- **Weighted Distribution** – Assign different weights to backend servers.
- **Connection Tracking** – Tracks active connections across backend servers.
- **Configurable Timeouts** – Configure connection, request, health-check, and recovery timeouts.
- **Graceful Shutdown** – Handles shutdown signals and drains active TCP connections.
- **Prometheus Metrics** – Exposes metrics in Prometheus-compatible format through the Admin API module.
- **IP Filtering & Rate Limiting** – Includes allowlist, blocklist, and token-bucket rate-limiter modules.
- **Dynamic Backend Management** – Backend pool and Admin API modules support adding and removing backends.
- **Docker Support** – Multi-stage Docker build for a lightweight deployment image.
- **Structured Logging** – Powered by the Rust `tracing` ecosystem.

---

## ⚖️ Load Balancing Algorithms

FerrumLB supports seven load-balancing strategies:

| Algorithm | Description |
|---|---|
| `round_robin` | Distributes requests sequentially across available backends. |
| `weighted` | Distributes traffic according to backend weights. |
| `least_connections` | Selects the backend with the fewest active connections. |
| `random` | Randomly selects an available backend. |
| `ip_hash` | Uses client IP hashing for consistent backend selection. |
| `power_of_two` | Selects the better of two randomly chosen backends. |
| `fastest_response` | Selects the backend with the lowest recorded response latency. |

All strategies select from available backends rather than blindly distributing traffic to unhealthy servers.

---

## 🛠️ Tech Stack

| Technology | Purpose |
|---|---|
| Rust | Core implementation |
| Tokio | Asynchronous runtime |
| Hyper | HTTP server and reverse proxy |
| Hyper Util | HTTP client and networking utilities |
| Rustls | TLS support utilities |
| Serde | Configuration serialization |
| TOML | Configuration format |
| Clap | Command-line interface |
| Tracing | Structured logging |
| Docker | Containerization |

---

## 🚀 Getting Started

### Prerequisites

- Rust (stable toolchain)
- Cargo

### 1. Clone the repository

```bash
git clone https://github.com/vanshgotit/FerrumLB.git
cd FerrumLB
```

### 2. Build the project

For a development build:

```bash
cargo build
```

For an optimized release build:

```bash
cargo build --release
```

### 3. Configure FerrumLB

Create a `ferrumlb.toml` file in the project root:

```toml
[server]
listen = "0.0.0.0:8080"
mode = "http"
strategy = "round_robin"
worker_threads = 0

[logging]
level = "info"

[reliability]
connect_timeout_ms = 2000
request_timeout_ms = 10000
health_check_interval_ms = 5000
health_check_timeout_ms = 1000
failure_threshold = 3
recovery_timeout_ms = 15000
drain_timeout_ms = 5000

[admin]
listen = "127.0.0.1:9090"

[security]
allowlist = []
blocklist = []
rate_limit_rps = 0.0
rate_limit_burst = 0.0

[[backends]]
id = "backend-1"
address = "127.0.0.1:9001"
weight = 1

[[backends]]
id = "backend-2"
address = "127.0.0.1:9002"
weight = 1

[[backends]]
id = "backend-3"
address = "127.0.0.1:9003"
weight = 2
```

**Configuration options:**

- `mode`: Set to `tcp` or `http`.
- `strategy`: Select a supported load-balancing algorithm.
- `listen`: Address where FerrumLB accepts incoming connections.
- `worker_threads`: Tokio runtime worker thread configuration.
- `backends`: List of upstream servers and their respective weights.

### 4. Validate the configuration

```bash
cargo run -- validate --config ferrumlb.toml
```

### 5. Start FerrumLB

```bash
cargo run --release -- start --config ferrumlb.toml
```

FerrumLB will start listening on the configured address and distribute incoming traffic across the configured backends.

---

## 🐳 Docker Deployment

Build the Docker image:

```bash
docker build -t ferrumlb .
```

Run the container:

```bash
docker run -d \
  --name ferrumlb \
  -p 8080:8080 \
  -p 9090:9090 \
  -v $(pwd)/ferrumlb.toml:/etc/ferrumlb/ferrumlb.toml:ro \
  ferrumlb
```

View container logs:

```bash
docker logs -f ferrumlb
```

---

## 📊 Admin API

FerrumLB includes an HTTP Admin API module for backend inspection, management, and metrics.

The implemented endpoints are:

| Method | Endpoint | Description |
|---|---|---|
| `GET` | `/health` | Health status |
| `GET` | `/backends` | List backend statuses |
| `POST` | `/backends` | Add a backend |
| `DELETE` | `/backends/{id}` | Remove a backend |
| `GET` | `/metrics` | Prometheus metrics |
| `GET` | `/prometheus` | Prometheus metrics |
| `GET` | `/config` | Retrieve active configuration |

The Admin API module is implemented separately from the main proxy runtime.

---

## 🏗️ Project Structure

```text
FerrumLB/
├── src/
│   ├── admin/          # Admin API
│   ├── backend/        # Backend pool and health checking
│   ├── balancer/       # Load-balancing algorithms
│   │   └── algorithms/
│   ├── cli/            # Command-line interface
│   ├── config/         # TOML configuration and validation
│   ├── core/           # Runtime orchestration
│   ├── metrics/        # Prometheus metrics
│   ├── proxy/          # TCP and HTTP proxies
│   ├── security/       # IP filtering, rate limiting and TLS
│   ├── error.rs        # Error handling
│   ├── logging.rs      # Structured logging
│   ├── lib.rs
│   └── main.rs
├── Cargo.toml
├── Cargo.lock
├── Dockerfile
└── README.md
```

---

## 🧪 Testing

Run the test suite:

```bash
cargo test --locked
```

Run tests with output:

```bash
cargo test -- --nocapture
```

Run Clippy:

```bash
cargo clippy --all-targets -- -D warnings
```

---

## 🗺️ Roadmap

Potential areas for future development:

- [ ] Expanded observability and monitoring.
- [ ] More advanced backend health-check mechanisms.
- [ ] Enhanced TLS integration.
- [ ] Configuration hot reloading.
- [ ] More advanced traffic-routing policies.
- [ ] Performance benchmarking under high concurrency.
- [ ] Expanded integration and end-to-end testing.

---

## 🤝 Contributing

Contributions, bug reports, feature requests, and suggestions are welcome!

1. Fork the repository.
2. Create a feature branch:

   ```bash
   git checkout -b feature/your-feature
   ```

3. Commit your changes:

   ```bash
   git commit -m "feat: add your feature"
   ```

4. Push your branch:

   ```bash
   git push origin feature/your-feature
   ```

5. Open a Pull Request.

---



<p align="center">
  Built with ❤️ and Rust.
  <br/>
  <b>FerrumLB — Fast. Reliable. Lightweight.</b>
</p>
