use std::fmt::Write;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::backend::BackendPool;

/// Lock-free Prometheus metrics collector for FerrumLB.
#[derive(Debug, Default)]
pub struct MetricsCollector {
    requests_total: AtomicU64,
    requests_failed: AtomicU64,
    bytes_forwarded: AtomicU64,
}

impl MetricsCollector {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn inc_requests(&self) {
        self.requests_total.fetch_add(1, Ordering::Relaxed);
    }

    pub fn inc_failures(&self) {
        self.requests_failed.fetch_add(1, Ordering::Relaxed);
    }

    pub fn add_bytes(&self, bytes: u64) {
        self.bytes_forwarded.fetch_add(bytes, Ordering::Relaxed);
    }

    /// Renders metrics in Prometheus text exposition format (`0.0.4`).
    pub fn render(&self, pool: &BackendPool) -> String {
        let mut out = String::with_capacity(512);

        let total = self.requests_total.load(Ordering::Relaxed);
        let failed = self.requests_failed.load(Ordering::Relaxed);
        let bytes = self.bytes_forwarded.load(Ordering::Relaxed);

        let _ = writeln!(out, "# HELP ferrumlb_requests_total Total requests handled.");
        let _ = writeln!(out, "# TYPE ferrumlb_requests_total counter");
        let _ = writeln!(out, "ferrumlb_requests_total {total}");

        let _ = writeln!(out, "# HELP ferrumlb_requests_failed_total Total failed requests.");
        let _ = writeln!(out, "# TYPE ferrumlb_requests_failed_total counter");
        let _ = writeln!(out, "ferrumlb_requests_failed_total {failed}");

        let _ = writeln!(out, "# HELP ferrumlb_bytes_forwarded_total Total bytes forwarded.");
        let _ = writeln!(out, "# TYPE ferrumlb_bytes_forwarded_total counter");
        let _ = writeln!(out, "ferrumlb_bytes_forwarded_total {bytes}");

        let backends = pool.all();
        let healthy_count = backends.iter().filter(|b| b.is_healthy()).count();
        let active_total = pool.total_active_connections();

        let _ = writeln!(out, "# HELP ferrumlb_backends_total Configured backends.");
        let _ = writeln!(out, "# TYPE ferrumlb_backends_total gauge");
        let _ = writeln!(out, "ferrumlb_backends_total {}", backends.len());

        let _ = writeln!(out, "# HELP ferrumlb_backends_healthy Healthy backends.");
        let _ = writeln!(out, "# TYPE ferrumlb_backends_healthy gauge");
        let _ = writeln!(out, "ferrumlb_backends_healthy {healthy_count}");

        let _ = writeln!(out, "# HELP ferrumlb_active_connections Active upstream connections.");
        let _ = writeln!(out, "# TYPE ferrumlb_active_connections gauge");
        let _ = writeln!(out, "ferrumlb_active_connections {active_total}");

        for b in &backends {
            let _ = writeln!(
                out,
                "ferrumlb_backend_active_connections{{id=\"{}\"}} {}",
                b.id,
                b.active_connections()
            );
            let _ = writeln!(
                out,
                "ferrumlb_backend_response_time_us{{id=\"{}\"}} {}",
                b.id,
                b.response_time_us()
            );
        }

        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::BackendConfig;

    #[test]
    fn renders_prometheus_format() {
        let pool = BackendPool::from_configs(&[BackendConfig {
            id: "b1".into(),
            address: "127.0.0.1:9001".parse().unwrap(),
            weight: 1,
        }]);
        let metrics = MetricsCollector::new();
        metrics.inc_requests();
        metrics.add_bytes(1024);

        let text = metrics.render(&pool);
        assert!(text.contains("ferrumlb_requests_total 1"));
        assert!(text.contains("ferrumlb_bytes_forwarded_total 1024"));
        assert!(text.contains("ferrumlb_backends_total 1"));
        assert!(text.contains("ferrumlb_backend_active_connections{id=\"b1\"} 0"));
    }
}
