use std::sync::Arc;

use crate::backend::server::BackendServer;
use crate::config::BackendConfig;

/// Thread-safe pool of configured backend servers.
#[derive(Debug, Clone)]
pub struct BackendPool {
    backends: Arc<Vec<Arc<BackendServer>>>,
}

impl BackendPool {
    /// Builds a `BackendPool` from a slice of `BackendConfig`.
    pub fn from_configs(configs: &[BackendConfig]) -> Self {
        let backends = configs
            .iter()
            .map(|cfg| Arc::new(BackendServer::from_config(cfg)))
            .collect();
        Self {
            backends: Arc::new(backends),
        }
    }

    /// Returns all backends in the pool.
    pub fn all(&self) -> &[Arc<BackendServer>] {
        &self.backends
    }

    /// Returns only currently available (healthy + circuit-breaker closed/half-open) backends.
    pub fn healthy(&self) -> Vec<Arc<BackendServer>> {
        self.backends
            .iter()
            .filter(|b| b.is_available())
            .cloned()
            .collect()
    }

    /// Returns the total active connections across all backends.
    pub fn total_active_connections(&self) -> usize {
        self.backends.iter().map(|b| b.active_connections()).sum()
    }

    /// Returns the total number of backends in the pool.
    pub fn len(&self) -> usize {
        self.backends.len()
    }

    pub fn is_empty(&self) -> bool {
        self.backends.is_empty()
    }
}
