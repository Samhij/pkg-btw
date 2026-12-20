use std::fs;
use std::path::PathBuf;
use clap::CommandFactory;

#[path = "src/cli.rs"]
mod cli;

fn main() -> std::io::Result<()> {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let man_dir = manifest_dir.join("man");
    fs::create_dir_all(&man_dir)?;

    let cmd = cli::Cli::command();
    clap_mangen::generate_to(cmd, &man_dir)?;
    Ok(())
}