use std::net::IpAddr;
use std::sync::Arc;

use crate::backend::{BackendPool, BackendServer};

/// Trait implemented by all load-balancing algorithms.
pub trait LoadBalancerStrategy: Send + Sync {
    /// Selects a backend from the pool, optionally using `client_ip` (e.g. for IP Hash).
    fn select_with_ip(&self, pool: &BackendPool, client_ip: Option<IpAddr>) -> Option<Arc<BackendServer>>;

    /// Convenience method when no client IP is provided.
    fn select(&self, pool: &BackendPool) -> Option<Arc<BackendServer>> {
        self.select_with_ip(pool, None)
    }
}
