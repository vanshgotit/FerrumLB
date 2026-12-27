use std::sync::Arc;
use std::time::Duration;
use tokio::signal;
use tokio::sync::oneshot;
use tracing::info;

use crate::admin::AdminServer;
use crate::backend::BackendPool;
use crate::balancer::build_strategy;
use crate::config::Config;
use crate::error::Result;
use crate::proxy::{HttpProxy, TcpProxy};

/// Core async runtime for FerrumLB.
pub struct Runtime {
    config: Arc<Config>,
}

impl Runtime {
    /// Creates a new `Runtime` from a validated `Config`.
    pub fn new(config: Config) -> Self {
        Self {
            config: Arc::new(config),
        }
    }

    /// Returns a shared reference to the active configuration.
    pub fn config(&self) -> &Arc<Config> {
        &self.config
    }

    /// Runs the FerrumLB runtime until a shutdown signal is received.
    pub async fn run(&self) -> Result<()> {
        info!(
            listen = %self.config.server.listen,
            strategy = %self.config.server.strategy,
            backends = self.config.backends.len(),
            "FerrumLB runtime started"
        );

        let pool = BackendPool::from_configs(&self.config.backends);
        let strategy = build_strategy(&self.config.server.strategy)?;

        if self.config.server.mode.eq_ignore_ascii_case("http") {
            let proxy = HttpProxy::new(self.config.server.listen, pool, strategy);
            proxy.serve(shutdown_signal()).await?;
        } else {
            let proxy = TcpProxy::new(self.config.server.listen, pool, strategy);
            proxy.serve(shutdown_signal()).await?;
        }
        info!("FerrumLB runtime stopped");

        Ok(())
    }
}

async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = signal::ctrl_c().await;
    };

    #[cfg(unix)]
    let terminate = async {
        if let Ok(mut sigterm) = signal::unix::signal(signal::unix::SignalKind::terminate()) {
            sigterm.recv().await;
        }
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {}
        _ = terminate => {}
    }
}
