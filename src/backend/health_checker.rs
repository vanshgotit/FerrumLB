use std::time::Duration;
use tokio::net::TcpStream;
use tokio::time;
use tracing::{debug, warn};

use crate::backend::BackendPool;

/// Active TCP health checker that periodically probes all backends in a `BackendPool`.
pub struct HealthChecker {
    pool: BackendPool,
    interval: Duration,
    timeout: Duration,
}

impl HealthChecker {
    pub fn new(pool: BackendPool, interval: Duration, timeout: Duration) -> Self {
        Self {
            pool,
            interval,
            timeout,
        }
    }

    /// Runs the health check loop until `shutdown` resolves.
    pub async fn run<F>(self, shutdown: F)
    where
        F: std::future::Future<Output = ()>,
    {
        let mut ticker = time::interval(self.interval);
        tokio::pin!(shutdown);

        loop {
            tokio::select! {
                _ = &mut shutdown => {
                    debug!("health checker stopping");
                    break;
                }
                _ = ticker.tick() => {
                    for backend in self.pool.all() {
                        let addr = backend.address;
                        let was_healthy = backend.is_healthy();
                        let ok = time::timeout(self.timeout, TcpStream::connect(addr))
                            .await
                            .map(|r| r.is_ok())
                            .unwrap_or(false);

                        if ok != was_healthy {
                            if ok {
                                debug!(backend_id = %backend.id, address = %addr, "backend became healthy");
                            } else {
                                warn!(backend_id = %backend.id, address = %addr, "backend became unhealthy");
                            }
                            backend.set_healthy(ok);
                        }
                    }
                }
            }
        }
    }
}
