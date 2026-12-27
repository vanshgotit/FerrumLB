use clap::Parser;
use tracing::error;

use ferrumlb::cli::{Cli, Command};
use ferrumlb::config::load_config;
use ferrumlb::core::Runtime;
use ferrumlb::error::Result;
use ferrumlb::logging;

#[tokio::main]
async fn main() {
    if let Err(err) = run().await {
        error!(error = %err, "FerrumLB exited with error");
        eprintln!("Error: {err}");
        std::process::exit(1);
    }
}

async fn run() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Command::Start { config: path } => {
            let config = load_config(&path)?;
            logging::init(&config.logging.level);
            let runtime = Runtime::new(config);
            runtime.run().await?;
        }
        Command::Validate { config: path } => {
            let config = load_config(&path)?;
            println!(
                "Configuration '{}' is valid ({} backend(s), listen={}).",
                path.display(),
                config.backends.len(),
                config.server.listen
            );
        }
    }

    Ok(())
}
