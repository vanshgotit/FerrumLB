# FerrumLB — Product Requirements Document

**Version:** 2.0  
**Status:** Engineering Specification  
**Category:** Networking Infrastructure  
**Language:** Rust  
**Inspiration:** UltraBalancer  
**License:** MIT (proposed)

## 1. Product Vision

FerrumLB is a standalone, high-performance load balancer written in Rust.

It is designed to distribute network traffic across multiple backend servers using configurable algorithms, monitor backend health, manage failures, and provide operational visibility through a CLI, Admin API, and metrics interface.

FerrumLB will support two primary traffic-handling modes:

- Layer 4: TCP load balancing.
- Layer 7: HTTP reverse proxy and load balancing.

The product should be lightweight enough to run as a single binary while being modular enough to support advanced infrastructure features.

## 2. Product Objectives

1. Build a standalone load-balancing executable.
2. Support multiple load-balancing algorithms.
3. Support TCP and HTTP traffic distribution.
4. Provide automatic backend health monitoring.
5. Implement failure detection and recovery.
6. Support runtime backend registration and removal.
7. Expose operational metrics.
8. Provide a CLI for administration.
9. Support TLS and WebSocket traffic.
10. Optimize for high concurrency and low latency.
11. Provide reproducible benchmarks.
12. Support Linux, macOS, and Windows where platform capabilities permit.

## 3. Product Scope

### 3.1 Layer 4 TCP Load Balancer

The TCP proxy must:

- Accept incoming TCP connections.
- Select an eligible backend.
- Establish a connection to the selected backend.
- Forward data bidirectionally.
- Handle client and backend disconnections.
- Enforce connection and idle timeouts.
- Track active connections.
- Support graceful connection draining.
- Handle backend failures.

TCP mode must not parse HTTP traffic.

### 3.2 Layer 7 HTTP Load Balancer

The HTTP proxy must:

- Accept HTTP requests.
- Support HTTP/1.1 initially.
- Support HTTP/2 with an appropriate TLS and protocol configuration.
- Select a backend for each eligible request.
- Forward methods, paths, query parameters, headers, and bodies.
- Stream request and response bodies.
- Correctly process hop-by-hop headers.
- Handle upstream errors.
- Support configurable routing rules.
- Support WebSocket upgrades.
- Support TLS termination.

HTTP/3 is a future extension.

## 4. Functional Requirements

### FR-01: Standalone CLI

Provide a binary named `ferrumlb`.

Required commands:

```bash
ferrumlb start
ferrumlb stop
ferrumlb status
ferrumlb validate
ferrumlb info
ferrumlb version
ferrumlb backend list
ferrumlb backend add
ferrumlb backend remove
ferrumlb metrics
ferrumlb config example
```

The CLI must also support:

- Command-line arguments.
- Configuration-file selection.
- Environment-variable overrides.
- Clear validation errors.
- Structured output where appropriate.

The `start` command should support both configuration-file operation and direct command-line configuration.

### FR-02: Load-Balancing Algorithms

Implement the following algorithms.

**1. Round Robin**

Sequential distribution across eligible backends.

**2. Weighted Round Robin**

Distribution based on configured backend weights.

**3. Least Connections**

Select the backend with the fewest active connections in TCP mode.

For HTTP mode, implement Least Active Requests, or another explicitly documented load metric, rather than confusing persistent connection counts with active requests.

**4. IP Hash**

Use a stable hash of the client IP to select a backend.

**5. Random**

Select an eligible backend randomly.

**6. Power of Two Choices**

Select two random eligible backends and choose the one with the lower load.

**7. Fastest Response**

Track recent backend latency and select an eligible backend using a documented latency-based policy.

All strategies must implement a shared selection interface.

### FR-03: Backend Management

Each backend must maintain:

- Backend ID.
- Host.
- Port.
- Protocol.
- Weight.
- Enabled state.
- Health state.
- Active TCP connections.
- Active HTTP requests.
- Total requests or connections.
- Error count.
- Recent latency measurements.
- Last health-check timestamp.

Backend operations:

- Register.
- Remove.
- Enable.
- Disable.
- Drain.
- Inspect.
- Update weight.

Removing a backend must not interrupt existing traffic unless explicitly requested.

### FR-04: Backend Health Checking

Support:

- TCP connect checks.
- HTTP health checks.
- Custom health-check paths.
- Expected status codes.
- Connection timeout.
- Request timeout.
- Check interval.
- Failure threshold.
- Recovery threshold.

Health states:

```text
UNKNOWN
  |
  v
HEALTHY
  |
  v
UNHEALTHY
  |
  v
RECOVERING
  |
  v
HEALTHY
```

Only eligible backends can receive new traffic.

### FR-05: Automatic Failover

When a backend becomes unavailable:

1. Record the failure.
2. Update its health state.
3. Exclude it from new selections.
4. Continue serving traffic through other healthy backends.
5. Monitor the failed backend.
6. Restore eligibility when recovery criteria are satisfied.

TCP connections already established to a failed backend cannot be transparently migrated to another backend. They must be treated as failed connections.

### FR-06: Circuit Breaker

Implement per-backend circuit breakers.

States:

- Closed.
- Open.
- Half-open.

Requirements:

- Failure threshold.
- Open-state timeout.
- Half-open probe limits.
- Recovery behavior.
- Metrics for state transitions.

Health checks and circuit breakers must be separate mechanisms: a successful health check does not necessarily prove that an application request is succeeding.

### FR-07: Dynamic Backend Management

Provide a REST-based Admin API.

Required endpoints:

```http
GET    /api/v1/backends
POST   /api/v1/backends
GET    /api/v1/backends/{id}
PATCH  /api/v1/backends/{id}
DELETE /api/v1/backends/{id}

POST   /api/v1/backends/{id}/enable
POST   /api/v1/backends/{id}/disable
POST   /api/v1/backends/{id}/drain

GET    /api/v1/algorithms
GET    /api/v1/status
GET    /api/v1/config
```

Admin operations must be authenticated and protected from unauthorized network access.

### FR-08: Metrics and Monitoring

Provide:

```http
GET /metrics
GET /health
GET /ready
GET /api/v1/stats
```

Metrics must include:

- Total accepted TCP connections.
- Active TCP connections.
- Total HTTP requests.
- Active HTTP requests.
- Requests per backend.
- Connections per backend.
- Backend health.
- Backend failures.
- Circuit breaker state.
- Request latency.
- Upstream latency.
- Bytes received.
- Bytes transmitted.
- Proxy errors.

Support Prometheus scraping.

### FR-09: TLS

Support:

- TLS termination for incoming HTTP traffic.
- HTTPS upstream connections.
- Certificate and private-key configuration.
- Certificate validation.
- TLS protocol configuration.
- Graceful certificate reload in a later milestone.

TCP pass-through must remain available independently of TLS termination.

### FR-10: WebSockets

Support HTTP WebSocket upgrades and bidirectional communication.

Requirements:

- Correct upgrade handling.
- Bidirectional frame forwarding.
- Connection timeout policy.
- Idle timeout policy.
- Connection metrics.
- Graceful shutdown behavior.

### FR-11: Middleware

Support configurable middleware:

- Access logging.
- IP allowlisting.
- IP denylisting.
- Rate limiting.
- Compression.
- Request-header modification.
- Response-header modification.
- Retry policy.

Middleware must be composable and must not unnecessarily buffer streaming bodies.

### FR-12: Configuration

Support YAML as the primary configuration format and TOML as an optional format.

Configuration includes:

- Listener definitions.
- TCP and HTTP services.
- Backend pools.
- Algorithms.
- Health checks.
- Circuit breakers.
- Timeouts.
- TLS certificates.
- Admin API.
- Metrics.
- Middleware.
- Logging.

Provide:

```bash
ferrumlb validate -c config.yaml
ferrumlb config example
```

Invalid configurations must fail before listeners become active.

### FR-13: Graceful Shutdown

On shutdown:

1. Stop accepting new connections.
2. Mark the instance as not ready.
3. Stop scheduling new backend work.
4. Drain existing connections and requests.
5. Enforce a configurable grace period.
6. Close remaining connections.
7. Flush logs and metrics where applicable.

## 5. Non-Functional Requirements

### Performance

- Asynchronous networking.
- Low synchronization overhead.
- Efficient connection management.
- Streaming data forwarding.
- Bounded memory usage.
- Minimal per-request allocations.
- Configurable concurrency limits.
- Benchmark-driven optimization.

### Reliability

- No panic on expected network failures.
- Cancellation-safe resource accounting.
- Health-based backend exclusion.
- Bounded retry policies.
- Graceful failure behavior.
- Safe runtime configuration updates.

### Security

- TLS certificate validation.
- Admin API authentication.
- Restricted metrics access.
- IP filtering.
- Safe forwarding-header handling.
- No sensitive information in access logs.
- Request and connection limits.
- Protection against unbounded buffering.
- Safe backend configuration and SSRF prevention.

### Maintainability

- Modular Rust implementation.
- Strongly typed configuration.
- Explicit error handling.
- Unit and integration tests.
- Architecture documentation.
- Reproducible benchmarks.
- Dependency auditing.

## 6. Product Milestones

### M0 — Foundation

- Project structure.
- CLI.
- Configuration loader.
- Configuration validator.
- Logging.
- Error types.

### M1 — Core Load Balancer

- TCP listener.
- TCP proxy.
- Backend registry.
- Round Robin.
- Random.
- Least Connections.
- Bidirectional forwarding.

### M2 — HTTP Proxy

- HTTP listener.
- HTTP reverse proxy.
- Round Robin.
- Least Active Requests.
- HTTP error handling.
- Request and response streaming.

### M3 — Reliability

- Health checks.
- Automatic failover.
- Backend recovery.
- Timeouts.
- Connection draining.
- Circuit breaker.

### M4 — Advanced Algorithms

- Weighted Round Robin.
- IP Hash.
- Power of Two Choices.
- Fastest Response.

### M5 — Control Plane

- Admin API.
- Dynamic backend management.
- Runtime algorithm selection.
- Runtime configuration updates.

### M6 — Security and Protocols

- TLS termination.
- HTTPS upstreams.
- WebSockets.
- IP filtering.
- Rate limiting.

### M7 — Observability

- Prometheus metrics.
- Statistics API.
- Grafana dashboards.
- Access logging.

### M8 — Performance Engineering

- Connection reuse.
- Synchronization optimization.
- Memory optimization.
- Load testing.
- Flamegraph profiling.
- Cross-platform release builds.

### M9 — Release

- Linux packages.
- macOS binaries.
- Windows binaries.
- Docker image.
- Installation documentation.
- Security review.
- Release automation.

## 7. Success Criteria

The project is successful when:

- TCP and HTTP proxy modes work independently.
- All seven algorithms pass their correctness tests.
- Unhealthy backends are excluded.
- Backend recovery works.
- Dynamic backend operations work.
- Admin endpoints are protected.
- Metrics correctly represent system activity.
- High-concurrency tests pass.
- Performance benchmarks are reproducible.
- Release builds work on supported platforms.

## 8. Product Philosophy

FerrumLB should be:

- Small enough to understand.
- Modular enough to extend.
- Fast enough to benchmark seriously.
- Safe enough to handle failures predictably.
- Observable enough to operate.
- Configurable enough to deploy in different environments.

The objective is to build an original load-balancing system, not a wrapper around an existing load balancer.