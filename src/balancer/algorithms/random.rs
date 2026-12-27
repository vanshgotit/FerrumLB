use rand::Rng;
use std::net::IpAddr;
use std::sync::Arc;

use crate::backend::{BackendPool, BackendServer};
use crate::balancer::strategy::LoadBalancerStrategy;

/// Random load balancer.
#[derive(Debug, Default)]
pub struct Random;

impl Random {
    pub fn new() -> Self {
        Self
    }
}

impl LoadBalancerStrategy for Random {
    fn select_with_ip(&self, pool: &BackendPool, _client_ip: Option<IpAddr>) -> Option<Arc<BackendServer>> {
        let healthy = pool.healthy();
        if healthy.is_empty() {
            return None;
        }
        let idx = rand::thread_rng().gen_range(0..healthy.len());
        Some(Arc::clone(&healthy[idx]))
    }
}
