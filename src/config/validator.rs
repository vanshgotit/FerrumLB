use std::collections::HashSet;

use crate::config::model::Config;
use crate::error::{ConfigError, Result};

/// Validates a parsed `Config` for semantic correctness.
pub fn validate_config(config: &Config) -> Result<()> {
    if config.server.listen.port() == 0 {
        return Err(ConfigError::Validation(
            "server.listen port must be non-zero".to_string(),
        )
        .into());
    }

    if config.backends.is_empty() {
        return Err(ConfigError::Validation(
            "at least one backend must be configured".to_string(),
        )
        .into());
    }

    let mut seen_ids = HashSet::new();
    for backend in &config.backends {
        if backend.id.trim().is_empty() {
            return Err(ConfigError::Validation(
                "backend id must not be empty".to_string(),
            )
            .into());
        }
        if !seen_ids.insert(&backend.id) {
            return Err(ConfigError::Validation(format!(
                "duplicate backend id: {}",
                backend.id
            ))
            .into());
        }
        if backend.weight == 0 {
            return Err(ConfigError::Validation(format!(
                "backend '{}' weight must be greater than 0",
                backend.id
            ))
            .into());
        }
    }

    Ok(())
}
