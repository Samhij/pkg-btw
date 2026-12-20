use clap::{Parser, Subcommand};
use elevate::escalate_if_needed;
use std::error::Error;
use std::path::Path;

use pkg_btw::build::build;
use pkg_btw::install::{install_files, remove_package};
use pkg_btw::list::list_packages;
use pkg_btw::pkg::Pkg;
use pkg_btw::{PORTS, check_deps, green};

#[derive(Parser)]
#[command(name = "btw", version, about = "pkg-btw: Manage packages")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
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

fn main() -> Result<(), Box<dyn Error>> {
    let cli = Cli::parse();
    check_deps()?;

    match cli.command {
        Commands::Install { package_names } => {
            escalate_if_needed()?;
            for package_name in package_names {
                let path = format!("{}/{}/Pkgfile", PORTS, package_name);
                let pkg = Pkg::load(Path::new(&path))?;

                green(&format!("==> Building {} {}...", pkg.name, pkg.version));
                build(&pkg)?;

                green(&format!("==> Installing {} {}...", pkg.name, pkg.version));
                install_files(&pkg)?;

                green(&format!(
                    "{} {} successfully installed!",
                    pkg.name, pkg.version
                ));
            }
            Ok(())
        }
        Commands::Remove { package_names } => {
            escalate_if_needed()?;
            for package_name in package_names {
                green(&format!("==> Removing {}...", package_name));
                remove_package(&package_name)?;
                green(&format!("{} successfully removed!", package_name));
            }
            Ok(())
        }
        Commands::List { available } => {
            list_packages(available)?;
            Ok(())
        }
    }
}
