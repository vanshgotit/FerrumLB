use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;
use tokio::io;
use tokio::net::{TcpListener, TcpStream};
use tokio::time;
use tracing::{debug, error, info, warn};

use crate::backend::BackendPool;
use crate::balancer::LoadBalancerStrategy;
use crate::error::Result;

/// Layer 4 TCP proxy that accepts client connections and forwards them
/// bidirectionally to a backend selected by `LoadBalancerStrategy`.
pub struct TcpProxy {
    listen_addr: SocketAddr,
    pool: BackendPool,
    strategy: Arc<dyn LoadBalancerStrategy>,
    connect_timeout: Duration,
    drain_timeout: Duration,
}

impl TcpProxy {
    pub fn new(
        listen_addr: SocketAddr,
        pool: BackendPool,
        strategy: Arc<dyn LoadBalancerStrategy>,
    ) -> Self {
        Self::with_timeouts(
            listen_addr,
            pool,
            strategy,
            Duration::from_secs(2),
            Duration::from_secs(5),
        )
    }

    pub fn with_timeouts(
        listen_addr: SocketAddr,
        pool: BackendPool,
        strategy: Arc<dyn LoadBalancerStrategy>,
        connect_timeout: Duration,
        drain_timeout: Duration,
    ) -> Self {
        Self {
            listen_addr,
            pool,
            strategy,
            connect_timeout,
            drain_timeout,
        }
    }

    /// Binds the TCP listener and serves incoming connections until `shutdown` resolves.
    pub async fn serve<F>(&self, shutdown: F) -> Result<()>
    where
        F: std::future::Future<Output = ()>,
    {
        let listener = TcpListener::bind(self.listen_addr).await?;
        info!(listen = %self.listen_addr, "TCP proxy listening");

        tokio::pin!(shutdown);

        loop {
            tokio::select! {
                _ = &mut shutdown => {
                    info!("TCP proxy shutting down");
                    break;
                }
                accept_res = listener.accept() => {
                    match accept_res {
                        Ok((client_stream, client_addr)) => {
                            let pool = self.pool.clone();
                            let strategy = Arc::clone(&self.strategy);
                            let connect_timeout = self.connect_timeout;
                            tokio::spawn(async move {
                                if let Err(err) = handle_connection(
                                    client_stream,
                                    client_addr,
                                    pool,
                                    strategy,
                                    connect_timeout,
                                )
                                .await
                                {
                                    warn!(client = %client_addr, error = %err, "TCP connection error");
                                }
                            });
                        }
                        Err(err) => {
                            error!(error = %err, "failed to accept TCP connection");
                        }
                    }
                }
            }
        }

        drain_connections(&self.pool, self.drain_timeout).await;
        Ok(())
    }
}

async fn drain_connections(pool: &BackendPool, timeout: Duration) {
    let deadline = tokio::time::Instant::now() + timeout;
    while pool.total_active_connections() > 0 && tokio::time::Instant::now() < deadline {
        time::sleep(Duration::from_millis(25)).await;
    }
}

async fn handle_connection(
    mut client: TcpStream,
    client_addr: SocketAddr,
    pool: BackendPool,
    strategy: Arc<dyn LoadBalancerStrategy>,
    connect_timeout: Duration,
) -> io::Result<()> {
    let max_attempts = pool.len().max(1);
    let mut selected = None;

    for _ in 0..max_attempts {
        let Some(backend) = strategy.select_with_ip(&pool, Some(client_addr.ip())) else {
            break;
        };
        match time::timeout(connect_timeout, TcpStream::connect(backend.address)).await {
            Ok(Ok(stream)) => {
                backend.record_success();
                selected = Some((backend, stream));
                break;
            }
            Ok(Err(err)) => {
                warn!(backend_id = %backend.id, error = %err, "TCP upstream connect failed, failing over");
                backend.record_failure();
            }
            Err(_) => {
                warn!(backend_id = %backend.id, "TCP upstream connect timed out, failing over");
                backend.record_failure();
            }
        }
    }

    let Some((backend, mut upstream)) = selected else {
        warn!(client = %client_addr, "no healthy backend available, dropping connection");
        return Ok(());
    };
    backend.inc_connections();
    debug!(
        client = %client_addr,
        backend_id = %backend.id,
        backend_addr = %backend.address,
        "forwarding TCP connection"
    );

    let result = io::copy_bidirectional(&mut client, &mut upstream).await;
    backend.dec_connections();

    match result {
        Ok((from_client, from_upstream)) => {
            debug!(
                client = %client_addr,
                backend_id = %backend.id,
                bytes_tx = from_client,
                bytes_rx = from_upstream,
                "TCP connection closed"
            );
            Ok(())
        }
        Err(err) => Err(err),
    }
}
