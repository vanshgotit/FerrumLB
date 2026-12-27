use std::net::IpAddr;
use std::sync::Arc;

use crate::backend::{BackendPool, BackendServer};
use crate::balancer::strategy::LoadBalancerStrategy;

/// Least Connections load balancer.
///
/// Selects the healthy backend with the fewest active connections.
#[derive(Debug, Default)]
pub struct LeastConnections;

impl LeastConnections {
    pub fn new() -> Self {
        Self
    }
}

impl LoadBalancerStrategy for LeastConnections {
    fn select_with_ip(&self, pool: &BackendPool, _client_ip: Option<IpAddr>) -> Option<Arc<BackendServer>> {
        let healthy = pool.healthy();
        healthy
            .into_iter()
            .min_by_key(|b| b.active_connections())
    }
}
