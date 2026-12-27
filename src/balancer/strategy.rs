use std::sync::Arc;

use crate::backend::{BackendPool, BackendServer};

/// Trait implemented by all load-balancing algorithms.
pub trait LoadBalancerStrategy: Send + Sync {
    /// Selects a backend from the pool, or `None` if no healthy backend is available.
    fn select(&self, pool: &BackendPool) -> Option<Arc<BackendServer>>;
}
