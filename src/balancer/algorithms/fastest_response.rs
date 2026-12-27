use std::net::IpAddr;
use std::sync::Arc;

use crate::backend::{BackendPool, BackendServer};
use crate::balancer::strategy::LoadBalancerStrategy;

/// Fastest Response load balancer.
///
/// Selects the healthy backend with the lowest recorded response time.
#[derive(Debug, Default)]
pub struct FastestResponse;

impl FastestResponse {
    pub fn new() -> Self {
        Self
    }
}

impl LoadBalancerStrategy for FastestResponse {
    fn select_with_ip(&self, pool: &BackendPool, _client_ip: Option<IpAddr>) -> Option<Arc<BackendServer>> {
        let healthy = pool.healthy();
        healthy
            .into_iter()
            .min_by_key(|b| b.response_time_us())
    }
}
