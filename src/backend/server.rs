use std::net::SocketAddr;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};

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
}

impl BackendServer {
    /// Creates a new `BackendServer` from its configuration.
    pub fn from_config(cfg: &BackendConfig) -> Self {
        Self {
            id: cfg.id.clone(),
            address: cfg.address,
            weight: cfg.weight,
            healthy: AtomicBool::new(true),
            active_connections: AtomicUsize::new(0),
            response_time_us: AtomicU64::new(0),
        }
    }

    pub fn is_healthy(&self) -> bool {
        self.healthy.load(Ordering::Relaxed)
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
