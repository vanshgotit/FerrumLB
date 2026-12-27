use serde::{Deserialize, Serialize};
use std::net::SocketAddr;

/// Root configuration for FerrumLB.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Config {
    pub server: ServerConfig,
    #[serde(default)]
    pub logging: LoggingConfig,
    #[serde(default)]
    pub backends: Vec<BackendConfig>,
}

/// Listener and server settings.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ServerConfig {
    pub listen: SocketAddr,
    #[serde(default = "default_mode")]
    pub mode: String,
    #[serde(default = "default_strategy")]
    pub strategy: String,
    #[serde(default = "default_worker_threads")]
    pub worker_threads: usize,
}

fn default_mode() -> String {
    "tcp".to_string()
}

fn default_strategy() -> String {
    "round_robin".to_string()
}

fn default_worker_threads() -> usize {
    0
}

/// Logging configuration.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LoggingConfig {
    #[serde(default = "default_log_level")]
    pub level: String,
}

impl Default for LoggingConfig {
    fn default() -> Self {
        Self {
            level: default_log_level(),
        }
    }
}

fn default_log_level() -> String {
    "info".to_string()
}

/// Upstream backend server configuration.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct BackendConfig {
    pub id: String,
    pub address: SocketAddr,
    #[serde(default = "default_weight")]
    pub weight: u32,
}

fn default_weight() -> u32 {
    1
}
