use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::net::IpAddr;
use std::sync::Arc;

use crate::backend::{BackendPool, BackendServer};
use crate::balancer::strategy::LoadBalancerStrategy;

/// Deterministic IP Hash load balancer.
///
/// Hashes the client's IP address to consistently route the same client
/// to the same healthy backend.
#[derive(Debug, Default)]
pub struct IpHash;

impl IpHash {
    pub fn new() -> Self {
        Self
    }
}

impl LoadBalancerStrategy for IpHash {
    fn select_with_ip(&self, pool: &BackendPool, client_ip: Option<IpAddr>) -> Option<Arc<BackendServer>> {
        let healthy = pool.healthy();
        if healthy.is_empty() {
            return None;
        }

        let mut hasher = DefaultHasher::new();
        if let Some(ip) = client_ip {
            ip.hash(&mut hasher);
        }
        let idx = (hasher.finish() as usize) % healthy.len();
        Some(Arc::clone(&healthy[idx]))
    }
}
