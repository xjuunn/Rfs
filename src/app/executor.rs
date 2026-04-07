use crate::cli::commands::Commands;
use crate::domain::fs_ops;

pub fn execute(cmd: Commands) -> anyhow::Result<()> {
    match cmd {
        Commands::Ls { path } => {
            fs_ops::list_dir(&path)?;
        }
        Commands::Rm { path, recursive } => {
            fs_ops::remove(&path, recursive)?;
        }
        Commands::Tree { path, depth } => {
            fs_ops::tree_dir(&path, depth)?;
        }
        Commands::Find { path, conditions } => {
            let path = path.unwrap_or_else(|| ".".to_string());
            fs_ops::find(&path, conditions)?;
        }
    }
    Ok(())
}
