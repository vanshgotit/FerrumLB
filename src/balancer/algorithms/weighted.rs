use std::net::IpAddr;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use crate::backend::{BackendPool, BackendServer};
use crate::balancer::strategy::LoadBalancerStrategy;

/// Weighted Round Robin load balancer.
///
/// Expands each healthy backend according to its configured `weight`
/// and cycles through the weighted slots atomically.
#[derive(Debug, Default)]
pub struct WeightedRoundRobin {
    counter: AtomicUsize,
}

impl WeightedRoundRobin {
    pub fn new() -> Self {
        Self {
            counter: AtomicUsize::new(0),
        }
    }
}

impl LoadBalancerStrategy for WeightedRoundRobin {
    fn select_with_ip(&self, pool: &BackendPool, _client_ip: Option<IpAddr>) -> Option<Arc<BackendServer>> {
        let healthy = pool.healthy();
        if healthy.is_empty() {
            return None;
        }

        let total_weight: usize = healthy.iter().map(|b| b.weight.max(1) as usize).sum();
        let mut target = self.counter.fetch_add(1, Ordering::Relaxed) % total_weight;

        for backend in &healthy {
            let w = backend.weight.max(1) as usize;
            if target < w {
                return Some(Arc::clone(backend));
            }
            target -= w;
        }

        healthy.into_iter().next()
    }
}
