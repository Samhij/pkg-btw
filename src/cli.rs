use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "btw", version, about = "pkg-btw: Manage packages")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Install a package
    Install {
        /// Name of the package to install
        #[arg(required = true)]
        package_names: Vec<String>,
    },
    /// Remove a package
    Remove {
        /// Name of the package to remove
        #[arg(required = true)]
        package_names: Vec<String>,
    },
    /// List installed packages
    List {
        /// Show available packages instead of installed ones
        #[arg(short, long)]
        available: bool,
    },
}