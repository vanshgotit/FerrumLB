use clap::{Parser, Subcommand};
use std::path::PathBuf;

/// FerrumLB — High-performance Layer 4/7 load balancer and reverse proxy.
#[derive(Debug, Parser)]
#[command(name = "ferrumlb", version, about)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Start the FerrumLB load balancer.
    Start {
        /// Path to the TOML configuration file.
        #[arg(short, long, default_value = "ferrumlb.toml")]
        config: PathBuf,
    },
    /// Validate a configuration file and exit.
    Validate {
        /// Path to the TOML configuration file.
        #[arg(short, long, default_value = "ferrumlb.toml")]
        config: PathBuf,
    },
}
