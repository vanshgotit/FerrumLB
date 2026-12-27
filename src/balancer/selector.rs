use std::sync::Arc;

use crate::balancer::algorithms::{
    fastest_response::FastestResponse, ip_hash::IpHash, least_connections::LeastConnections,
    power_of_two::PowerOfTwoChoices, random::Random, round_robin::RoundRobin,
    weighted::WeightedRoundRobin,
};
use crate::balancer::strategy::LoadBalancerStrategy;
use crate::error::{ConfigError, Result};

/// Instantiates a `LoadBalancerStrategy` from its configuration name.
pub fn build_strategy(name: &str) -> Result<Arc<dyn LoadBalancerStrategy>> {
    match name {
        "round_robin" => Ok(Arc::new(RoundRobin::new())),
        "weighted" | "weighted_round_robin" => Ok(Arc::new(WeightedRoundRobin::new())),
        "least_connections" => Ok(Arc::new(LeastConnections::new())),
        "random" => Ok(Arc::new(Random::new())),
        "ip_hash" => Ok(Arc::new(IpHash::new())),
        "power_of_two" | "p2c" => Ok(Arc::new(PowerOfTwoChoices::new())),
        "fastest_response" => Ok(Arc::new(FastestResponse::new())),
        other => Err(ConfigError::Validation(format!(
            "unknown load balancing strategy: '{other}'"
        ))
        .into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backend::BackendPool;
    use crate::config::BackendConfig;
    use std::net::{IpAddr, SocketAddr};

    fn make_pool(weights: &[u32]) -> BackendPool {
        let configs: Vec<BackendConfig> = weights
            .iter()
            .enumerate()
            .map(|(i, &w)| BackendConfig {
                id: format!("b{i}"),
                address: format!("127.0.0.1:{}", 9000 + i).parse::<SocketAddr>().unwrap(),
                weight: w,
            })
            .collect();
        BackendPool::from_configs(&configs)
    }

    #[test]
    fn weighted_round_robin_respects_weights() {
        let pool = make_pool(&[2, 1]);
        let wrr = build_strategy("weighted_round_robin").unwrap();
        let picks: Vec<String> = (0..6)
            .map(|_| wrr.select(&pool).unwrap().id.clone())
            .collect();
        assert_eq!(picks, vec!["b0", "b0", "b1", "b0", "b0", "b1"]);
    }

    #[test]
    fn least_connections_picks_lowest() {
        let pool = make_pool(&[1, 1, 1]);
        pool.all()[0].inc_connections();
        pool.all()[2].inc_connections();
        let lc = build_strategy("least_connections").unwrap();
        assert_eq!(lc.select(&pool).unwrap().id, "b1");
    }

    #[test]
    fn ip_hash_is_deterministic() {
        let pool = make_pool(&[1, 1, 1]);
        let ip_hash = build_strategy("ip_hash").unwrap();
        let ip: IpAddr = "192.168.1.42".parse().unwrap();
        let first = ip_hash.select_with_ip(&pool, Some(ip)).unwrap().id.clone();
        for _ in 0..5 {
            assert_eq!(ip_hash.select_with_ip(&pool, Some(ip)).unwrap().id, first);
        }
    }

    #[test]
    fn fastest_response_picks_lowest_latency() {
        let pool = make_pool(&[1, 1, 1]);
        pool.all()[0].record_response_time_us(500);
        pool.all()[1].record_response_time_us(120);
        pool.all()[2].record_response_time_us(300);
        let fr = build_strategy("fastest_response").unwrap();
        assert_eq!(fr.select(&pool).unwrap().id, "b1");
    }

    #[test]
    fn random_and_p2c_select_healthy() {
        let pool = make_pool(&[1, 1]);
        let rnd = build_strategy("random").unwrap();
        let p2c = build_strategy("power_of_two").unwrap();
        assert!(rnd.select(&pool).is_some());
        assert!(p2c.select(&pool).is_some());
    }

    #[test]
    fn rejects_unknown_strategy() {
        assert!(build_strategy("invalid_algo").is_err());
    }
}
