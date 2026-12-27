# FerrumLB — System Architecture

**Version:** 2.0  
**Architecture:** Modular Monolith  
**Language:** Rust  
**Runtime:** Tokio  
**Design:** Data Plane + Control Plane + Observability Plane

---

## 1. Architectural Philosophy

FerrumLB is designed as a standalone networking application.

The application has three major responsibilities:

1. Process incoming traffic.
2. Manage the backend infrastructure.
3. Expose operational information.

These responsibilities must be separated.

### Data Plane

Responsible for processing traffic:

- TCP connections.
- HTTP requests.
- Backend selection.
- Request forwarding.
- Connection management.
- Timeouts.
- Traffic middleware.

### Control Plane

Responsible for managing the load balancer:

- Configuration.
- Backend registration.
- Backend removal.
- Algorithm selection.
- Runtime updates.
- Administrative API.
- Service lifecycle.

### Observability Plane

Responsible for monitoring:

- Metrics.
- Health.
- Readiness.
- Logs.
- Performance statistics.
- Backend state.

## 2. High-Level Architecture

```text
                         CLIENTS
                            |
                            v
                  +--------------------+
                  |      LISTENERS     |
                  +--------------------+
                            |
                  +---------+---------+
                  |                   |
                  v                   v
             TCP LISTENER        HTTP LISTENER
                  |                   |
                  v                   v
             TCP PROXY            HTTP PROXY
                  |                   |
                  |                   v
                  |             ROUTING ENGINE
                  |                   |
                  +---------+---------+
                            |
                            v
                   BALANCING ENGINE
                            |
              +-------------+-------------+
              |             |             |
              v             v             v
          Round Robin   Least Load     IP Hash
              |             |             |
              +-------------+-------------+
                            |
                            v
                     BACKEND POOLS
                            |
             +--------------+--------------+
             |              |              |
             v              v              v
          Backend A      Backend B      Backend C

  +----------------------+   +-------------------------+
  | CONTROL PLANE        |   | OBSERVABILITY PLANE      |
  |                      |   |                         |
  | CLI                  |   | Metrics Collector       |
  | Admin API            |   | Prometheus Exporter     |
  | Config Manager       |   | Health Endpoint         |
  | Backend Manager      |   | Readiness Endpoint      |
  | Runtime Manager      |   | Structured Logging      |
  +----------------------+   +-------------------------+
```

## 3. Repository Architecture

```text
src/
│
├── main.rs
├── lib.rs
│
├── cli/
│   ├── mod.rs
│   ├── commands.rs
│   └── output.rs
│
├── config/
│   ├── mod.rs
│   ├── model.rs
│   ├── parser.rs
│   └── validator.rs
│
├── core/
│   ├── mod.rs
│   ├── runtime.rs
│   ├── state.rs
│   └── lifecycle.rs
│
├── backend/
│   ├── mod.rs
│   ├── server.rs
│   ├── pool.rs
│   ├── registry.rs
│   └── health_tracker/
│       ├── mod.rs
│       ├── checker.rs
│       └── state.rs
│
├── balancer/
│   ├── mod.rs
│   ├── selector.rs
│   ├── strategy.rs
│   └── algorithms/
│       ├── mod.rs
│       ├── round_robin.rs
│       ├── weighted.rs
│       ├── least_connections.rs
│       ├── ip_hash.rs
│       ├── random.rs
│       ├── power_of_two.rs
│       └── fastest_response.rs
│
├── proxy/
│   ├── mod.rs
│   ├── tcp/
│   │   ├── mod.rs
│   │   ├── listener.rs
│   │   └── handler.rs
│   │
│   ├── http/
│   │   ├── mod.rs
│   │   ├── listener.rs
│   │   └── handler.rs
│   │
│   └── websocket.rs
│
├── routing/
│   ├── mod.rs
│   ├── matcher.rs
│   └── rules.rs
│
├── middleware/
│   ├── mod.rs
│   ├── access_log.rs
│   ├── ip_filter.rs
│   ├── rate_limit.rs
│   ├── compression.rs
│   └── retry.rs
│
├── circuit_breaker/
│   ├── mod.rs
│   └── breaker.rs
│
├── admin/
│   ├── mod.rs
│   ├── server.rs
│   ├── handlers.rs
│   ├── auth.rs
│   └── models.rs
│
├── metrics/
│   ├── mod.rs
│   ├── collector.rs
│   └── exporter.rs
│
├── tls/
│   ├── mod.rs
│   ├── acceptor.rs
│   └── certificates.rs
│
├── logging/
│   └── mod.rs
│
├── error/
│   └── mod.rs
│
└── shutdown/
    └── mod.rs
```

This is the target module layout, not a requirement to create every file on day one.

## 4. Core Data Models

### 4.1 Backend Configuration

```rust
pub struct BackendConfig {
    pub id: String,
    pub address: String,
    pub weight: u32,
    pub protocol: BackendProtocol,
}

pub enum BackendProtocol {
    Tcp,
    Http,
    Https,
}
```

### 4.2 Backend Runtime State

Configuration and runtime state should be separated.

```rust
pub struct BackendRuntimeState {
    pub enabled: bool,
    pub healthy: bool,
    pub draining: bool,

    pub active_connections: usize,
    pub active_requests: usize,

    pub total_connections: u64,
    pub total_requests: u64,

    pub total_errors: u64,
}
```

In the real implementation, shared mutable counters should use atomics or carefully scoped synchronization.

### 4.3 Backend Handle

```rust
use std::sync::Arc;

pub struct BackendHandle {
    pub config: Arc<BackendConfig>,
    pub state: Arc<BackendRuntimeState>,
}
```

The production version should expose controlled methods rather than allowing arbitrary mutation of runtime fields.

### 4.4 Backend Pool

```rust
pub struct BackendPool {
    pub name: String,
    pub backends: Vec<Arc<BackendHandle>>,
    pub algorithm: Algorithm,
}
```

A pool groups backends that serve the same traffic destination.

Multiple listeners can reference different pools.

## 5. Load-Balancing Engine

The balancing engine is one of the most important components.

It must not know how TCP or HTTP forwarding works.

Its job is only to select an eligible backend and safely account for the selected workload.

### Strategy Interface

Conceptually:

```rust
pub trait BalancingStrategy: Send + Sync {
    fn select(
        &self,
        backends: &[Arc<BackendHandle>],
        context: &SelectionContext,
    ) -> Option<Arc<BackendHandle>>;
}
```

The selection context can contain:

- Client IP.
- Request metadata.
- Current workload information.
- Protocol.
- Routing affinity information.

The interface may use specialized selection methods for algorithms requiring different context.

### Algorithm implementations

#### Round Robin

Maintain a shared atomic selection index.

```text
A -> B -> C -> A -> B -> C
```

#### Weighted Round Robin

Assign each backend a weight.

Example:

```text
Backend A: 5
Backend B: 3
Backend C: 2
```

The long-run distribution should approximate 50%, 30%, and 20%.

Use smooth weighted Round Robin or another explicitly tested weighted strategy.

#### Least Connections

Select the backend with the fewest active TCP connections.

For HTTP, use active request counts or a more suitable documented load measure.

#### IP Hash

Hash the client IP and select a backend deterministically.

If backend membership changes frequently, consider consistent hashing to reduce remapping.

#### Random

Choose a random eligible backend.

#### Power of Two Choices

1. Select two random eligible backends.
2. Compare their active workload.
3. Choose the less-loaded backend.

This reduces the need to inspect every backend for each selection.

#### Fastest Response

Maintain a rolling latency estimate.

Potential implementation:

- Exponentially weighted moving average.
- Rolling latency window.
- Minimum sample count.
- Exploration of less-observed backends.

Avoid selecting based on a single response measurement.

## 6. TCP Proxy Architecture

The TCP proxy is a Layer 4 stream-forwarding component.

### Connection lifecycle

```text
CLIENT CONNECTS
       |
       v
ACCEPT TCP SOCKET
       |
       v
SELECT BACKEND
       |
       v
CONNECT TO BACKEND
       |
       v
START BIDIRECTIONAL COPY
       |
       +----------------------+
       |                      |
       v                      v
CLIENT -> BACKEND       BACKEND -> CLIENT
       |                      |
       +----------+-----------+
                  |
                  v
          CONNECTION CLOSED
                  |
                  v
        RELEASE CONNECTION STATE
```

### Implementation

Use Tokio networking primitives:

- `TcpListener`.
- `TcpStream`.
- `tokio::io::copy_bidirectional`.
- `tokio::time::timeout`.

Conceptual handler:

```rust
async fn handle_connection(
    mut client: TcpStream,
    backend: SocketAddr,
) -> Result<()> {
    let mut upstream = TcpStream::connect(backend).await?;

    tokio::io::copy_bidirectional(
        &mut client,
        &mut upstream,
    ).await?;

    Ok(())
}
```

The real implementation must additionally account for:

- Connection reservations.
- Cancellation.
- Timeouts.
- Metrics.
- Half-close behavior.
- Backend errors.
- Graceful shutdown.

### Important

A TCP connection is assigned to one backend for its lifetime.

You cannot switch the destination halfway through an established TCP stream without implementing a fundamentally different protocol-aware mechanism.

## 7. HTTP Proxy Architecture

The HTTP proxy operates at Layer 7.

### Request lifecycle

```text
HTTP REQUEST
     |
     v
HYPER HTTP SERVER
     |
     v
REQUEST VALIDATION
     |
     v
ROUTING ENGINE
     |
     v
MIDDLEWARE
     |
     v
BACKEND SELECTION
     |
     v
UPSTREAM HTTP CLIENT
     |
     v
BACKEND RESPONSE
     |
     v
RESPONSE MIDDLEWARE
     |
     v
CLIENT RESPONSE
```

### HTTP responsibilities

- HTTP parsing.
- Request forwarding.
- Response forwarding.
- Body streaming.
- Header filtering.
- Host forwarding.
- Request timeout.
- Upstream timeout.
- Connection reuse.
- WebSocket upgrade handling.

Use Hyper for HTTP protocol handling rather than writing a custom HTTP parser.

Connection pooling should be managed explicitly and tested under concurrency.

## 8. Health Checking Architecture

The health checker operates independently of the traffic-processing tasks.

```text
                HEALTH MANAGER
                      |
            +---------+---------+
            |         |         |
            v         v         v
         Backend A Backend B Backend C
            |         |         |
            v         v         v
          Probe     Probe     Probe
            |         |         |
            +---------+---------+
                      |
                      v
               UPDATE HEALTH STATE
                      |
                      v
                BACKEND REGISTRY
                      |
                      v
                LOAD SELECTOR
```

Each backend maintains a health state machine.

The checker must use timeouts and failure/recovery thresholds.

Avoid holding backend-registry locks while performing network operations.

## 9. Circuit Breaker Architecture

Each backend can have its own circuit breaker.

```text
CLOSED
  |
  | Failure threshold reached
  v
OPEN
  |
  | Cooldown elapsed
  v
HALF OPEN
  |
  +---- Success ----> CLOSED
  |
  +---- Failure ----> OPEN
```

Circuit breakers prevent repeated traffic from overwhelming a failing backend.

Health checking determines backend availability; circuit breakers protect the request path from repeated upstream failures.

They must coordinate without creating conflicting backend states.

## 10. Control Plane Architecture

The control plane manages the running system.

### CLI

Responsible for:

- Starting the process.
- Validating configuration.
- Showing status.
- Listing backends.
- Inspecting algorithms.
- Displaying version information.

### Admin API

Responsible for:

- Adding backends.
- Removing backends.
- Enabling backends.
- Disabling backends.
- Draining backends.
- Updating weights.
- Reading runtime statistics.

### Runtime Configuration

Runtime configuration changes must be atomic from the traffic processor's perspective.

Recommended approach:

- Store immutable configuration snapshots.
- Publish updated snapshots atomically.
- Use ArcSwap for read-heavy shared configuration.
- Maintain mutable runtime health and load state separately.

Do not rebuild the entire proxy for every backend change.

## 11. Observability Architecture

### Metrics Collector

Collect measurements from:

- TCP proxy.
- HTTP proxy.
- Backend registry.
- Balancing engine.
- Health checker.
- Circuit breaker.
- Middleware.

### Prometheus Exporter

Expose:

```text
ferrumlb_connections_total
ferrumlb_connections_active
ferrumlb_requests_total
ferrumlb_requests_active
ferrumlb_backend_requests_total
ferrumlb_backend_errors_total
ferrumlb_backend_healthy
ferrumlb_backend_connections_active
ferrumlb_request_duration_seconds
ferrumlb_upstream_duration_seconds
ferrumlb_bytes_received_total
ferrumlb_bytes_sent_total
```

Keep labels bounded. Do not use arbitrary URLs, request IDs or client IPs as metric labels.

### Monitoring Architecture

```text
FERRUMLB
   |
   v
/metrics
   |
   v
PROMETHEUS
   |
   v
GRAFANA
   |
   v
OPERATIONAL DASHBOARD
```

## 12. Middleware Architecture

Middleware should be independently composable.

HTTP middleware pipeline:

```text
INCOMING REQUEST
       |
       v
ACCESS LOGGER
       |
       v
IP FILTER
       |
       v
RATE LIMITER
       |
       v
REQUEST TRANSFORM
       |
       v
ROUTING
       |
       v
BACKEND SELECTION
       |
       v
UPSTREAM REQUEST
       |
       v
RESPONSE TRANSFORM
       |
       v
CLIENT RESPONSE
```

Retries must have explicit safety rules.

Do not automatically retry arbitrary non-idempotent requests.

For TCP mode, HTTP-specific middleware does not apply. TCP connection filtering and connection-level controls should be implemented separately.

## 13. Security Architecture

Security boundaries:

1. Public traffic listener.
2. Trusted upstream connections.
3. Admin API.
4. Metrics endpoint.
5. Configuration management.

Requirements:

- Authenticate administrative requests.
- Restrict administrative network access.
- Validate backend destinations.
- Validate upstream TLS certificates.
- Protect private keys.
- Sanitize logs.
- Apply connection limits.
- Apply request-size limits.
- Enforce timeouts.
- Prevent spoofed forwarding headers.
- Avoid exposing internal diagnostics.

The Admin API should bind to localhost by default.

## 14. Concurrency and Runtime Model

Use Tokio's multithreaded runtime.

```text
                 TOKIO RUNTIME
                       |
           +-----------+-----------+
           |           |           |
           v           v           v
        TCP TASK    HTTP TASK   HEALTH TASK
           |           |           |
           +-----------+-----------+
                       |
                       v
                SHARED STATE
                       |
             +---------+---------+
             |                   |
             v                   v
        BACKEND STATE        METRICS STATE
```

Engineering rules:

- Avoid blocking I/O.
- Avoid holding mutex guards across `.await`.
- Use atomics for simple counters.
- Use RAII guards for active workload reservations.
- Use bounded channels for asynchronous internal communication.
- Apply explicit resource limits.
- Ensure cancellation-safe cleanup.
- Avoid unnecessary global locks.
- Prefer immutable configuration snapshots.

## 15. Error Architecture

Define explicit error categories:

```rust
pub enum FerrumError {
    ConfigError,
    ListenerError,
    BackendUnavailable,
    BackendConnectionError,
    UpstreamTimeout,
    InvalidRequest,
    AdminAuthenticationError,
    TlsError,
    ShutdownError,
}
```

Map errors appropriately.

TCP mode should close or terminate failed connections safely.

HTTP mode should return appropriate gateway responses:

| Condition | HTTP response |
|---|---|
| No healthy backend | 503 |
| Upstream connection failure | 502 |
| Upstream timeout | 504 |
| Invalid request | 400 |
| Admin authentication failure | 401 or 403 |

## 16. Graceful Shutdown Architecture

```text
SHUTDOWN SIGNAL
      |
      v
MARK NOT READY
      |
      v
STOP ACCEPTING NEW CONNECTIONS
      |
      v
STOP NEW REQUEST SCHEDULING
      |
      v
DRAIN ACTIVE WORK
      |
      v
SHUTDOWN DEADLINE
      |
      v
CANCEL REMAINING WORK
      |
      v
FLUSH LOGS
      |
      v
EXIT
```

The shutdown manager coordinates all listeners, health checks, background tasks, and active traffic.

## 17. Performance Engineering

Performance optimizations must follow measurement.

Investigate:

- Tokio worker count.
- Socket configuration.
- TCP_NODELAY.
- Connection pooling.
- Atomic versus lock-based state.
- Backend selection complexity.
- Memory allocations.
- Buffer sizes.
- Request-body streaming.
- Cache locality.
- Metrics overhead.
- Logging overhead.

Potential future optimizations:

- `mimalloc`.
- `ahash` or `xxhash`.
- `socket2`.
- Lock-free or read-optimized data structures.
- Per-worker state where justified.

Do not introduce these optimizations without benchmarks demonstrating their benefit.

## 18. Architectural Constraints

The following rules are mandatory:

1. TCP proxying and HTTP proxying must remain independent.
2. Balancing strategies must be independent of proxy implementations.
3. Backend health must be independent of backend configuration.
4. Admin operations must not block the traffic-processing path.
5. Metrics must not create high-cardinality resource problems.
6. Configuration updates must not expose partially applied state.
7. Every active workload reservation must have a reliable cleanup mechanism.
8. All network operations must have explicit timeout policies.

## 19. Future Extensions

- UDP load balancing.
- HTTP/3.
- QUIC.
- Consistent hashing.
- Dynamic service discovery.
- Multi-process coordination.
- Cluster-level high availability.
- Runtime certificate reload.
- Adaptive load balancing.
- Advanced traffic shaping.
- Kubernetes Gateway API integration.

---

**Architecture objective:** FerrumLB should operate as a standalone networking product, with a fast data plane, an independently managed control plane, and an observable operational layer.