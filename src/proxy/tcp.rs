use std::net::SocketAddr;
use std::sync::Arc;
use tokio::io;
use tokio::net::{TcpListener, TcpStream};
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
}

impl TcpProxy {
    pub fn new(
        listen_addr: SocketAddr,
        pool: BackendPool,
        strategy: Arc<dyn LoadBalancerStrategy>,
    ) -> Self {
        Self {
            listen_addr,
            pool,
            strategy,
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
                            tokio::spawn(async move {
                                if let Err(err) = handle_connection(client_stream, client_addr, pool, strategy).await {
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

        Ok(())
    }
}

async fn handle_connection(
    mut client: TcpStream,
    client_addr: SocketAddr,
    pool: BackendPool,
    strategy: Arc<dyn LoadBalancerStrategy>,
) -> io::Result<()> {
    let backend = match strategy.select(&pool) {
        Some(b) => b,
        None => {
            warn!(client = %client_addr, "no healthy backend available, dropping connection");
            return Ok(());
        }
    };

    let mut upstream = TcpStream::connect(backend.address).await?;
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
