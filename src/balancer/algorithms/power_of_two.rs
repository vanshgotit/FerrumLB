use rand::Rng;
use std::net::IpAddr;
use std::sync::Arc;

use crate::backend::{BackendPool, BackendServer};
use crate::balancer::strategy::LoadBalancerStrategy;

/// Power of Two Choices (P2C) load balancer.
///
/// Picks two healthy backends at random and selects the one with fewer
/// active connections.
#[derive(Debug, Default)]
pub struct PowerOfTwoChoices;

impl PowerOfTwoChoices {
    pub fn new() -> Self {
        Self
    }
}

impl LoadBalancerStrategy for PowerOfTwoChoices {
    fn select_with_ip(&self, pool: &BackendPool, _client_ip: Option<IpAddr>) -> Option<Arc<BackendServer>> {
        let healthy = pool.healthy();
        match healthy.len() {
            0 => None,
            1 => Some(Arc::clone(&healthy[0])),
            len => {
                let mut rng = rand::thread_rng();
                let a = rng.gen_range(0..len);
                let mut b = rng.gen_range(0..len);
                if b == a {
                    b = (a + 1) % len;
                }
                if healthy[a].active_connections() <= healthy[b].active_connections() {
                    Some(Arc::clone(&healthy[a]))
                } else {
                    Some(Arc::clone(&healthy[b]))
                }
            }
        }
    }
}
