# FerrumLB — Testing and Quality Assurance Strategy

**Version:** 2.0  
**Testing Framework:** Rust Test Framework  
**Performance Tools:** Criterion, wrk, k6  
**Quality Objective:** Correctness, concurrency safety, reliability, and measurable performance.

---

## 1. Testing Philosophy

FerrumLB is networking infrastructure.

Testing must establish that it works under normal conditions and continues behaving predictably during failures.

The testing strategy has six dimensions:

1. Functional correctness.
2. Algorithm correctness.
3. Network protocol correctness.
4. Concurrency safety.
5. Fault tolerance.
6. Performance and resource efficiency.

A high requests-per-second result is not sufficient evidence of a reliable load balancer.

## 2. Testing Architecture

```text
                    TEST SUITE
                        |
       +----------------+----------------+
       |                |                |
       v                v                v
   UNIT TESTS      INTEGRATION TESTS   E2E TESTS
       |                |                |
       v                v                v
   Algorithms       Proxy modules     Full system
   Backend state    Health checks     CLI + traffic
   Configuration    Admin API         Monitoring
       |                |                |
       +----------------+----------------+
                        |
                        v
                FAULT INJECTION
                        |
                        v
                 LOAD TESTING
                        |
                        v
                SECURITY TESTING
```

## 3. Unit Testing

### 3.1 Round Robin

Test cases:

| Test | Expected result |
|---|---|
| Three healthy backends | Sequential distribution |
| One healthy backend | Always select that backend |
| No backends | Return None |
| Unhealthy backend | Never select it |
| Disabled backend | Never select it |
| Draining backend | Never select it for new work |
| Concurrent selection | Valid selections without races |

Test example:

```rust
#[test]
fn round_robin_distributes_evenly() {
    let mut selector = RoundRobin::new();

    let results = (0..6)
        .map(|_| selector.select_index(3))
        .collect::<Vec<_>>();

    assert_eq!(
        results,
        vec![0, 1, 2, 0, 1, 2]
    );
}
```

### 3.2 Weighted Round Robin

Given:

```text
Backend A = 5
Backend B = 3
Backend C = 2
```

Run 10,000 selections.

Expected approximate distribution:

```text
A = 50%
B = 30%
C = 20%
```

Test:

- Correct weight distribution.
- Zero weights rejected.
- Single backend.
- Unhealthy backend exclusion.
- Weight updates.
- Concurrent selection.

### 3.3 Least Connections

Given:

| Backend | Active connections |
|---|---:|
| A | 50 |
| B | 10 |
| C | 30 |

Expected:

```text
Backend B
```

Test:

- Correct minimum selection.
- Equal-load tie-breaking.
- Unhealthy backend exclusion.
- Concurrent reservations.
- Reservation cleanup.
- Backend draining.
- Counter consistency.

For HTTP, separately test active-request tracking.

### 3.4 IP Hash

Test:

- Same client IP maps consistently while the backend membership is unchanged.
- Different IPs can map to different backends.
- Unhealthy backends are excluded.
- Backend membership changes behave according to the documented remapping policy.
- IPv4 and IPv6 are handled correctly.

### 3.5 Random

Test:

- Every result belongs to the eligible set.
- Empty sets return None.
- Disabled backends are excluded.
- Distribution is statistically reasonable over a sufficiently large sample.

Do not require every short random sequence to have an exact distribution.

### 3.6 Power of Two Choices

Test:

- Exactly two distinct candidates are chosen when at least two are available.
- Lower-load candidate is selected.
- One-backend behavior is correct.
- Unhealthy candidates are excluded.
- Selection remains safe under concurrent traffic.

### 3.7 Fastest Response

Test:

- Latency measurements are recorded.
- Rolling averages are updated correctly.
- Insufficient samples do not cause unstable selection.
- Outlier latency does not permanently distort the estimate.
- Unhealthy backends are excluded.
- New backends receive a reasonable exploration opportunity.

---

## 4. Backend and Health Testing

### 4.1 Backend Registry

Test:

- Register backend.
- Retrieve backend.
- Remove backend.
- Duplicate ID rejection.
- Update weight.
- Disable backend.
- Enable backend.
- Drain backend.
- Concurrent registry updates.

### 4.2 Health Checks

Test:

| Scenario | Expected behavior |
|---|---|
| Successful TCP connection | Healthy |
| Failed TCP connection | Failure recorded |
| HTTP 200 | Healthy, if configured as expected |
| HTTP 500 | Failed health probe |
| Connection timeout | Failure recorded |
| Health endpoint unavailable | Failure recorded |
| Failure threshold reached | Unhealthy |
| Recovery threshold reached | Healthy |
| Checker shutdown | Background task terminates |

Verify that the health checker does not block the request path.

### 4.3 Circuit Breaker

Test:

- Closed to Open transition.
- Open-state rejection.
- Cooldown expiration.
- Half-open transition.
- Successful recovery.
- Failed half-open probe.
- Concurrent state transitions.

Verify that only permitted probe requests are allowed during half-open operation.

---

## 5. TCP Proxy Testing

TCP proxy tests must use real local TCP sockets.

### 5.1 Basic Forwarding

Topology:

```text
Client
  |
  v
FerrumLB :8000
  |
  v
Backend :9001
```

Send arbitrary bytes through the proxy.

Verify:

- Client data reaches backend.
- Backend data reaches client.
- Byte ordering is preserved.
- Large streams are forwarded.
- Connection closure is handled.

### 5.2 Bidirectional Communication

Both client and backend should transmit data.

Verify that:

- Data flows in both directions.
- Neither direction blocks unnecessarily.
- Half-close behavior is preserved where supported.
- Connections terminate correctly.

### 5.3 TCP Distribution

Start three backends.

Establish multiple independent connections.

Verify that connections are distributed according to the configured algorithm.

Remember: TCP Round Robin distributes connections, not individual application messages inside an established connection.

### 5.4 TCP Failure Scenarios

Test:

- Backend refuses connection.
- Backend disappears after connection establishment.
- Client disconnects.
- Backend disconnects.
- Connection timeout.
- Idle timeout.
- Large number of concurrent connections.
- Shutdown with open connections.

---

## 6. HTTP Proxy Testing

### 6.1 Request Forwarding

Test:

- GET.
- POST.
- PUT.
- PATCH.
- DELETE.
- Query strings.
- Custom headers.
- JSON payloads.
- Empty bodies.
- Large bodies.

### 6.2 Response Forwarding

Test:

- HTTP 200.
- HTTP 201.
- HTTP 204.
- HTTP 301.
- HTTP 400.
- HTTP 404.
- HTTP 500.
- Streaming responses.
- Large responses.

Verify status codes, headers, and response-body integrity.

### 6.3 HTTP Header Correctness

Verify:

- Host forwarding policy.
- Connection header handling.
- Hop-by-hop header filtering.
- Content-Length correctness.
- Transfer-Encoding handling.
- Forwarded headers.
- Duplicate header behavior.

The `Connection` header can nominate additional hop-by-hop headers, so those must also be removed when forwarding.

### 6.4 HTTP Connection Management

Test:

- HTTP keep-alive.
- Multiple requests on one connection.
- Concurrent requests.
- Upstream connection reuse.
- Client cancellation.
- Upstream cancellation.
- Connection pool limits.

### 6.5 WebSocket Testing

Test:

- Upgrade handshake.
- Bidirectional frames.
- Text messages.
- Binary messages.
- Ping and pong.
- Connection closure.
- Idle timeout.
- Backend failure.
- Graceful shutdown.

### 6.6 TLS Testing

Test:

- Valid certificate.
- Invalid certificate.
- Expired certificate.
- Missing certificate.
- HTTPS upstream validation.
- Client handshake failure.
- Certificate reload, when implemented.

---

## 7. Admin API Testing

### Backend Operations

Test:

```text
GET /api/v1/backends
POST /api/v1/backends
GET /api/v1/backends/{id}
PATCH /api/v1/backends/{id}
DELETE /api/v1/backends/{id}
```

Verify:

- Correct status codes.
- Correct JSON schemas.
- Invalid request rejection.
- Duplicate backend rejection.
- Concurrent updates.
- State consistency.

### Security Tests

Verify:

- Unauthorized requests are rejected.
- Invalid authentication is rejected.
- Admin API is not publicly accessible by default.
- Invalid backend addresses are rejected.
- Runtime updates cannot introduce unvalidated destinations.

### Runtime Configuration Tests

While traffic is running:

1. Add a backend.
2. Update its weight.
3. Disable another backend.
4. Drain a backend.
5. Remove a backend.

Verify that the traffic processor sees consistent configuration snapshots.

Existing connections must follow the documented drain and removal semantics.

---

## 8. Metrics Testing

Test:

- Total connection count.
- Active connection count.
- Total HTTP request count.
- Active HTTP request count.
- Requests per backend.
- Backend errors.
- Health state.
- Latency observations.
- Bytes received.
- Bytes transmitted.

Metrics must be consistent with the actual operations performed.

Test counter behavior after:

- Successful requests.
- Failed requests.
- Cancelled requests.
- Client disconnections.
- Backend shutdown.

Also verify that metric labels have bounded cardinality.

---

## 9. Concurrency Testing

Concurrency is one of the highest-risk areas of FerrumLB.

### Test 1: Concurrent Requests

Send 10,000 concurrent HTTP requests.

Verify:

- No panic.
- No corrupted responses.
- No request-counter leaks.
- No invalid backend selections.
- No deadlocks.

### Test 2: Concurrent TCP Connections

Establish 10,000 concurrent connections, subject to available system resources.

Verify:

- Correct connection distribution.
- Bounded resource usage.
- No unexpected connection loss.
- Correct connection accounting.

### Test 3: Backend State Changes

While requests are being processed:

- Disable a backend.
- Re-enable a backend.
- Change backend weight.
- Mark a backend unhealthy.
- Drain a backend.

Verify that no partial state becomes visible.

### Test 4: Cancellation

Start slow requests and cancel them.

Verify that:

- Active request counters are released.
- Connection reservations are released.
- Background tasks do not leak.
- Memory usage stabilizes.

### Test 5: Runtime Configuration Updates

Perform concurrent configuration changes and traffic selection.

Verify that every selection uses a valid configuration snapshot.

---

## 10. Fault Injection Testing

The load balancer must be tested when its dependencies fail.

| Fault | Expected behavior |
|---|---|
| One backend crashes | Backend eventually excluded |
| All backends crash | HTTP returns 503 |
| TCP upstream unavailable | Connection fails safely |
| Backend becomes slow | Timeout policy applies |
| Backend returns HTTP 500 | Response relayed and policy applied |
| Health endpoint fails | Health state updates |
| Backend recovers | Backend becomes eligible |
| Client disconnects | Resources released |
| Admin API unavailable | Data plane continues operating |
| Metrics exporter fails | Traffic processing continues |
| Configuration invalid | Startup or update rejected |
| Shutdown during traffic | Graceful drain followed by deadline |

The Admin API and metrics exporter should be isolated enough that their failure does not unnecessarily stop the data plane.

---

## 11. Performance Benchmarking

Performance benchmarking is a first-class part of FerrumLB.

### Tools

- Criterion: Algorithm and component benchmarks.
- wrk: HTTP throughput and latency.
- k6: Scenario-based load testing.
- Custom Rust TCP clients: TCP throughput.
- Flamegraph: CPU profiling.
- Linux `perf`: System-level profiling.
- Docker or controlled VMs: Reproducible environments.

### Benchmark 1: Algorithm Performance

Compare:

- Round Robin.
- Weighted Round Robin.
- Least Connections.
- IP Hash.
- Random.
- Power of Two Choices.
- Fastest Response.

Measure:

- Selection time.
- Allocations.
- CPU consumption.
- Synchronization overhead.

### Benchmark 2: TCP Throughput

Test:

- One backend.
- Three backends.
- Ten backends.
- Increasing concurrent connections.
- Small messages.
- Large streams.

Measure:

- Bytes per second.
- Active connections.
- Connection establishment latency.
- CPU.
- Memory.
- Connection failures.

### Benchmark 3: HTTP Throughput

Example:

```bash
wrk -t4 -c100 -d30s http://127.0.0.1:8080/
```

Test multiple concurrency levels:

```text
10
100
500
1000
5000
10000
```

Only use concurrency levels that the machine and test environment can support.

### Benchmark 4: Backend Distribution

Test:

- Equal weights.
- Unequal weights.
- Slow backend.
- Fast backend.
- Unhealthy backend.

Verify that the algorithm behaves according to its documented selection policy.

### Benchmark 5: Resource Consumption

Measure:

- RSS memory.
- CPU utilization.
- File descriptors.
- Open sockets.
- Context switching.
- Allocation rate.
- Network throughput.

### Benchmark Reporting Format

Every benchmark report must include:

```text
FerrumLB Version:
Git Commit:
Rust Version:
OS:
Kernel:
CPU:
RAM:
Build Profile:
Backend Configuration:
Algorithm:
Concurrent Connections:
Test Duration:

Requests Per Second:
Average Latency:
P50 Latency:
P95 Latency:
P99 Latency:
Error Rate:
CPU Usage:
Memory Usage:
```

Never claim a specific requests-per-second number without a reproducible benchmark.

---

## 12. Security Testing

Test:

- Malformed HTTP requests.
- Invalid TLS handshakes.
- Invalid backend URLs.
- Spoofed forwarding headers.
- Unauthorized Admin API requests.
- Excessive connection attempts.
- Oversized requests.
- Slow clients.
- Resource exhaustion.
- Sensitive-header leakage.
- Configuration injection.
- SSRF through backend configuration.

Tools:

- cargo-audit.
- cargo-fuzz.
- Clippy.
- Dependency scanning.
- Protocol fuzzing.

---

## 13. CI Pipeline

Every pull request must pass:

```bash
cargo fmt --check

cargo clippy \
  --all-targets \
  --all-features \
  -- -D warnings

cargo test --all-targets

cargo build --release
```

Additional pipeline jobs:

1. Unit tests.
2. TCP integration tests.
3. HTTP integration tests.
4. Admin API tests.
5. Security dependency audit.
6. Cross-platform compilation.
7. Selected benchmark regression checks.

Performance regression checks should use controlled runners rather than noisy shared CI machines.

---

## 14. Acceptance Criteria

### Core

- [ ] CLI works.
- [ ] Configuration validation works.
- [ ] Backend registry works.
- [ ] Round Robin works.
- [ ] Least Connections works.
- [ ] Random works.

### Algorithms

- [ ] Weighted Round Robin works.
- [ ] IP Hash works.
- [ ] Power of Two Choices works.
- [ ] Fastest Response works.

### Networking

- [ ] TCP proxy works.
- [ ] HTTP proxy works.
- [ ] Bidirectional TCP forwarding works.
- [ ] HTTP streaming works.
- [ ] Connection management works.
- [ ] WebSockets work.

### Reliability

- [ ] Health checking works.
- [ ] Automatic failover works.
- [ ] Backend recovery works.
- [ ] Circuit breakers work.
- [ ] Timeouts work.
- [ ] Graceful shutdown works.

### Control Plane

- [ ] Admin API works.
- [ ] Dynamic backend management works.
- [ ] Runtime configuration updates work.
- [ ] Admin authentication works.

### Observability

- [ ] Metrics work.
- [ ] Health endpoint works.
- [ ] Readiness endpoint works.
- [ ] Logging works.
- [ ] Grafana dashboard works.

### Quality

- [ ] Unit tests pass.
- [ ] Integration tests pass.
- [ ] Concurrency tests pass.
- [ ] Fault injection tests pass.
- [ ] Security tests pass.
- [ ] Benchmarks are documented.

---

## 15. Definition of Done

A feature is complete when:

1. Implementation is complete.
2. Unit tests are written.
3. Integration tests are written where necessary.
4. Error cases are handled.
5. Concurrency behavior is tested.
6. Metrics are updated where relevant.
7. Documentation is updated.
8. Formatting passes.
9. Clippy passes.
10. CI passes.

**Final testing principle: FerrumLB must prove that it can distribute traffic correctly, recover from failures, remain stable under concurrency, and deliver measurable performance without compromising correctness.**