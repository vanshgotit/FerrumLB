use std::fs;
use std::path::Path;

use crate::config::model::Config;
use crate::config::validator::validate_config;
use crate::error::{ConfigError, Result};

/// Loads, parses, and validates a TOML configuration file from disk.
pub fn load_config(path: &Path) -> Result<Config> {
    let contents = fs::read_to_string(path).map_err(|source| ConfigError::ReadFile {
        path: path.to_path_buf(),
        source,
    })?;
    parse_config(&contents)
}

/// Parses and validates a TOML configuration string.
pub fn parse_config(raw: &str) -> Result<Config> {
    let config: Config = toml::from_str(raw).map_err(ConfigError::Parse)?;
    validate_config(&config)?;
    Ok(config)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_valid_config() {
        let raw = r#"
            [server]
            listen = "127.0.0.1:8080"
            strategy = "round_robin"

            [logging]
            level = "debug"

            [[backends]]
            id = "b1"
            address = "127.0.0.1:9001"
            weight = 2
        "#;

        let cfg = parse_config(raw).expect("valid config should parse");
        assert_eq!(cfg.server.listen.port(), 8080);
        assert_eq!(cfg.logging.level, "debug");
        assert_eq!(cfg.backends.len(), 1);
        assert_eq!(cfg.backends[0].weight, 2);
    }

    #[test]
    fn rejects_empty_backends() {
        let raw = r#"
            [server]
            listen = "127.0.0.1:8080"
        "#;

        let err = parse_config(raw).unwrap_err();
        assert!(err.to_string().contains("at least one backend"));
    }

    #[test]
    fn rejects_duplicate_backend_ids() {
        let raw = r#"
            [server]
            listen = "127.0.0.1:8080"

            [[backends]]
            id = "dup"
            address = "127.0.0.1:9001"

            [[backends]]
            id = "dup"
            address = "127.0.0.1:9002"
        "#;

        let err = parse_config(raw).unwrap_err();
        assert!(err.to_string().contains("duplicate backend id"));
    }
}
