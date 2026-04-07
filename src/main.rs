mod app;
pub mod cli;
pub mod domain;

use clap::Parser;
use crate::cli::commands::Cli;
use app::executor::execute;

fn main()-> anyhow::Result<()> {
    let cli = Cli::parse();
    execute(cli.command)
}