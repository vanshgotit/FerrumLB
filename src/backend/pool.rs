use std::sync::{Arc, RwLock};

use crate::backend::server::BackendServer;
use crate::config::BackendConfig;

/// Thread-safe, dynamically updatable pool of backend servers.
#[derive(Debug, Clone)]
pub struct BackendPool {
    backends: Arc<RwLock<Vec<Arc<BackendServer>>>>,
}

impl BackendPool {
    /// Builds a `BackendPool` from a slice of `BackendConfig`.
    pub fn from_configs(configs: &[BackendConfig]) -> Self {
        let backends = configs
            .iter()
            .map(|cfg| Arc::new(BackendServer::from_config(cfg)))
            .collect();
        Self {
            backends: Arc::new(RwLock::new(backends)),
        }
    }

    /// Returns a snapshot of all backends in the pool.
    pub fn all(&self) -> Vec<Arc<BackendServer>> {
        self.backends.read().unwrap().clone()
    }

    /// Returns only currently available (healthy + circuit-breaker closed/half-open) backends.
    pub fn healthy(&self) -> Vec<Arc<BackendServer>> {
        self.backends
            .read()
            .unwrap()
            .iter()
            .filter(|b| b.is_available())
            .cloned()
            .collect()
    }

    /// Dynamically adds a backend to the pool. Returns `false` if a backend with the same ID already exists.
    pub fn add_backend(&self, cfg: &BackendConfig) -> bool {
        let mut guard = self.backends.write().unwrap();
        if guard.iter().any(|b| b.id == cfg.id) {
            return false;
        }
        guard.push(Arc::new(BackendServer::from_config(cfg)));
        true
    }

    /// Dynamically removes a backend by ID. Returns `true` if it was found and removed.
    pub fn remove_backend(&self, id: &str) -> bool {
        let mut guard = self.backends.write().unwrap();
        let before = guard.len();
        guard.retain(|b| b.id != id);
        guard.len() < before
    }

    /// Returns the total active connections across all backends.
    pub fn total_active_connections(&self) -> usize {
        self.backends
            .read()
            .unwrap()
            .iter()
            .map(|b| b.active_connections())
            .sum()
    }

    /// Returns the total number of backends in the pool.
    pub fn len(&self) -> usize {
        self.backends.read().unwrap().len()
    }

    pub fn is_empty(&self) -> bool {
        self.backends.read().unwrap().is_empty()
    }
}
