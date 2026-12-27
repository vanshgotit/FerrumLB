use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use crate::backend::{BackendPool, BackendServer};
use crate::balancer::strategy::LoadBalancerStrategy;

/// Stateless lock-free Round Robin load balancer.
#[derive(Debug, Default)]
pub struct RoundRobin {
    counter: AtomicUsize,
}

impl RoundRobin {
    pub fn new() -> Self {
        Self {
            counter: AtomicUsize::new(0),
        }
    }
}

impl LoadBalancerStrategy for RoundRobin {
    fn select_with_ip(
        &self,
        pool: &BackendPool,
        _client_ip: Option<std::net::IpAddr>,
    ) -> Option<Arc<BackendServer>> {
        let healthy = pool.healthy();
        if healthy.is_empty() {
            return None;
        }
        let idx = self.counter.fetch_add(1, Ordering::Relaxed) % healthy.len();
        Some(Arc::clone(&healthy[idx]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::BackendConfig;
    use std::net::SocketAddr;

    fn make_pool(n: usize) -> BackendPool {
        let configs: Vec<BackendConfig> = (0..n)
            .map(|i| BackendConfig {
                id: format!("b{i}"),
                address: format!("127.0.0.1:{}", 9000 + i).parse::<SocketAddr>().unwrap(),
                weight: 1,
            })
            .collect();
        BackendPool::from_configs(&configs)
    }

    #[test]
    fn cycles_through_backends() {
        let pool = make_pool(3);
        let rr = RoundRobin::new();

        let ids: Vec<String> = (0..6)
            .map(|_| rr.select(&pool).unwrap().id.clone())
            .collect();
        assert_eq!(ids, vec!["b0", "b1", "b2", "b0", "b1", "b2"]);
    }

    #[test]
    fn skips_unhealthy_backends() {
        let pool = make_pool(3);
        pool.all()[1].set_healthy(false);
        let rr = RoundRobin::new();

        let ids: Vec<String> = (0..4)
            .map(|_| rr.select(&pool).unwrap().id.clone())
            .collect();
        assert_eq!(ids, vec!["b0", "b2", "b0", "b2"]);
    }

    #[test]
    fn returns_none_when_all_unhealthy() {
        let pool = make_pool(2);
        pool.all()[0].set_healthy(false);
        pool.all()[1].set_healthy(false);
        let rr = RoundRobin::new();

        assert!(rr.select(&pool).is_none());
    }
}
