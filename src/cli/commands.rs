use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "rfs")]
#[command(about = "Rust File System CLI")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    Ls {
        path: String,
    },
    Rm {
        path: String,
        #[arg(short)]
        recursive: bool,
    },
    Tree {
        path: String,
        #[arg(long)]
        depth: Option<usize>,
    },
    Find {
        path: Option<String>,
        #[arg(last = true)]
        conditions: Vec<String>,
    },
}
