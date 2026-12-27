use std::net::SocketAddr;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::time::Duration;

use crate::backend::circuit_breaker::CircuitBreaker;
use crate::config::BackendConfig;

/// Runtime representation of an upstream backend server.
#[derive(Debug)]
pub struct BackendServer {
    pub id: String,
    pub address: SocketAddr,
    pub weight: u32,
    healthy: AtomicBool,
    active_connections: AtomicUsize,
    response_time_us: AtomicU64,
    circuit_breaker: CircuitBreaker,
}

impl BackendServer {
    /// Creates a new `BackendServer` from its configuration.
    pub fn from_config(cfg: &BackendConfig) -> Self {
        Self::with_circuit_breaker(cfg, 3, Duration::from_secs(15))
    }

    /// Creates a new `BackendServer` with custom circuit breaker thresholds.
    pub fn with_circuit_breaker(
        cfg: &BackendConfig,
        failure_threshold: u32,
        recovery_timeout: Duration,
    ) -> Self {
        Self {
            id: cfg.id.clone(),
            address: cfg.address,
            weight: cfg.weight,
            healthy: AtomicBool::new(true),
            active_connections: AtomicUsize::new(0),
            response_time_us: AtomicU64::new(0),
            circuit_breaker: CircuitBreaker::new(failure_threshold, recovery_timeout),
        }
    }

    pub fn is_healthy(&self) -> bool {
        self.healthy.load(Ordering::Relaxed)
    }

    /// Returns `true` if the backend is healthy and its circuit breaker allows traffic.
    pub fn is_available(&self) -> bool {
        self.is_healthy() && self.circuit_breaker.allow_request()
    }

    pub fn record_success(&self) {
        self.circuit_breaker.record_success();
    }

    pub fn record_failure(&self) {
        self.circuit_breaker.record_failure();
    }

    pub fn set_healthy(&self, healthy: bool) {
        self.healthy.store(healthy, Ordering::Relaxed);
    }

    pub fn active_connections(&self) -> usize {
        self.active_connections.load(Ordering::Relaxed)
    }

    pub fn inc_connections(&self) {
        self.active_connections.fetch_add(1, Ordering::Relaxed);
    }

    pub fn dec_connections(&self) {
        self.active_connections.fetch_sub(1, Ordering::Relaxed);
    }

    pub fn response_time_us(&self) -> u64 {
        self.response_time_us.load(Ordering::Relaxed)
    }

    pub fn record_response_time_us(&self, us: u64) {
        self.response_time_us.store(us, Ordering::Relaxed);
    }
}
