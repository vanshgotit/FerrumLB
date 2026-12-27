use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Instant;

use ferrumlb::backend::BackendPool;
use ferrumlb::balancer::build_strategy;
use ferrumlb::config::BackendConfig;

#[test]
fn stress_test_balancer_throughput() {
    let configs: Vec<BackendConfig> = (0..16)
        .map(|i| BackendConfig {
            id: format!("b{i}"),
            address: format!("127.0.0.1:{}", 9000 + i).parse::<SocketAddr>().unwrap(),
            weight: (i % 4 + 1) as u32,
        })
        .collect();
    let pool = BackendPool::from_configs(&configs);

    for name in ["round_robin", "weighted_round_robin", "least_connections", "ip_hash", "power_of_two", "fastest_response"] {
        let strategy = build_strategy(name).unwrap();
        let start = Instant::now();
        for _ in 0..50_000 {
            assert!(strategy.select(&pool).is_some());
        }
        let elapsed = start.elapsed();
        assert!(elapsed.as_secs_f64() < 5.0, "{name} took too long: {elapsed:?}");
    }
}
