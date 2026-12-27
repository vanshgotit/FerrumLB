use tracing_subscriber::{fmt, EnvFilter};

/// Initializes structured logging via `tracing_subscriber`.
///
/// Respects `RUST_LOG` if set; otherwise falls back to `level`.
pub fn init(level: &str) {
    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new(level));

    let _ = fmt()
        .with_env_filter(filter)
        .with_target(true)
        .with_thread_ids(false)
        .try_init();
}
