use anyhow::Result;
use clap::{Parser, Subcommand};
use std::path::PathBuf;

use crate::tui;

#[derive(Parser)]
#[command(version, about = "lazygit for AOSP repo manifests")]
pub struct Cli {
    #[arg(short, long, value_name = "PATH")]
    root: Option<PathBuf>,

    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    Tui,
}

pub fn run() -> Result<()> {
    let cli = Cli::parse();
    match cli.command.unwrap_or(Commands::Tui) {
        Commands::Tui => tui::run(cli.root),
    }
}
