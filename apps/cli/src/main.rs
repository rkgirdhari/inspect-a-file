mod commands;

use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "fi")]
#[command(version = "0.5.0")]
#[command(about = "File Inspector — codebase analysis tool")]
struct Cli {
    /// Database path
    #[arg(long, global = true)]
    db: Option<PathBuf>,

    /// Output format: table, json, csv
    #[arg(long, global = true, default_value = "table")]
    format: String,

    /// Quiet mode
    #[arg(short, long, global = true)]
    quiet: bool,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Security scanning commands
    Security {
        #[command(subcommand)]
        command: commands::security::SecurityCommands,
    },
    /// Rules engine commands
    Rules {
        #[command(subcommand)]
        command: commands::rules::RulesCommands,
    },
    /// Trend analytics commands
    Trends {
        #[command(subcommand)]
        command: commands::trends::TrendsCommands,
    },
    /// Version info
    Version,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();
    let cli = Cli::parse();

    match cli.command {
        Commands::Security { command } => {
            commands::security::run(command).await?;
        }
        Commands::Rules { command } => {
            commands::rules::run(command).await?;
        }
        Commands::Trends { command } => {
            commands::trends::run(command).await?;
        }
        Commands::Version => {
            println!("fi version 0.5.0 (Phase 5 — Delta)");
        }
    }

    Ok(())
}
