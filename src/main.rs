use clap::{Parser, Subcommand};
use elevate::escalate_if_needed;
use pkg_btw::green;
use std::error::Error;
use std::fmt::format;
use std::fs::File;
use std::io::{Read, Write};
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::Path;
use std::{fs, io, process};

const PORTS: &str = "/usr/ports";
const WORK: &str = "/tmp/btw";
const DB: &str = "/var/lib/btw";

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
    List,
}

struct Pkg {
    name: String,
    version: String,
    source: String,
    depends: String,
}

impl Pkg {
    fn load(path: &Path) -> Result<Pkg, Box<dyn Error>> {
        let script = format!(
            ". {} 2>/dev/null; echo \"$name\"; echo \"$version\"; echo \"${{source[@]}}\"; echo \"${{depends[@]}}\";",
            path.display()
        );

        let output = process::Command::new("sh")
            .arg("-c")
            .arg(&script)
            .output()?;

        let text = String::from_utf8_lossy(&output.stdout);
        let mut lines = text.lines();

        let name = lines.next().unwrap_or("").to_string();
        let version = lines.next().unwrap_or("").to_string();
        let source = lines.next().unwrap_or("").to_string();
        let depends = lines.next().unwrap_or("").to_string();

        if name.is_empty() {
            return Err("no such package".into());
        }

        Ok(Pkg {
            name,
            version,
            source,
            depends,
        })
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let cli = Cli::parse();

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
        Commands::List => {
            list_packages()?;
            Ok(())
        },
    }
}

fn run(dir: Option<&Path>, program: &str, args: &[&str]) -> Result<(), Box<dyn Error>> {
    let mut cmd = process::Command::new(program);
    cmd.args(args);
    if let Some(dir) = dir {
        cmd.current_dir(dir);
    }

    let status = cmd.status()?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("{program} failed").into())
    }
}

fn build(pkg: &Pkg) -> Result<(), Box<dyn Error>> {
    let work_dir = format!("{}/{}", WORK, pkg.name);
    let src_dir = format!("{}/src", work_dir);
    let pkg_dir = format!("{}/pkg", work_dir);

    let tarball = Path::new(&pkg.source)
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or("source URL has no filename")?;

    run(None, "rm", &["-rf", &work_dir])?;
    run(None, "mkdir", &["-p", &src_dir, &pkg_dir])?;
    run(
        Some(Path::new(&src_dir)),
        "curl",
        &["-fL", "-#", "-O", &pkg.source],
    )?;

    run(Some(Path::new(&src_dir)), "tar", &["-xf", tarball])?;

    let script = format!("set -e; . {}/{}/Pkgfile; build", PORTS, pkg.name);
    let status = process::Command::new("sh")
        .arg("-c")
        .arg(&script)
        .current_dir(&src_dir)
        .env("SRC", &src_dir)
        .env("PKG", &pkg_dir)
        .status()?;

    if status.success() {
        Ok(())
    } else {
        Err("build failed".into())
    }
}

fn copy_file(from: &Path, to: &Path, mode: u32) -> io::Result<()> {
    let _ = fs::remove_file(to);
    fs::copy(from, to)?;
    fs::set_permissions(to, fs::Permissions::from_mode(mode))?;
    Ok(())
}

fn copy_link(from: &Path, to: &Path) -> io::Result<()> {
    let target = fs::read_link(from)?;
    let _ = fs::remove_file(to);
    symlink(target, to)?;
    Ok(())
}

fn install_tree(staging: &Path, path: &Path, manifest: &mut File) -> Result<(), Box<dyn Error>> {
    let dir_path = staging.join(path.strip_prefix("/")?);

    for entry in fs::read_dir(&dir_path)? {
        let entry = entry?;
        let dest = path.join(entry.file_name());
        let from = staging.join(dest.strip_prefix("/")?);
        let info = fs::symlink_metadata(&from)?;

        writeln!(manifest, "{}", dest.display())?;
        println!("   {}", dest.display());

        if info.is_dir() {
            match fs::create_dir(&dest) {
                Ok(()) => {}
                Err(err) if err.kind() == io::ErrorKind::AlreadyExists => {}
                Err(err) => return Err(err.into()),
            }
            install_tree(staging, &dest, manifest)?;
        } else if info.file_type().is_symlink() {
            copy_link(&from, &dest)?;
        } else {
            copy_file(&from, &dest, info.permissions().mode())?;
        }
    }

    Ok(())
}

fn install_files(pkg: &Pkg) -> Result<(), Box<dyn Error>> {
    let staging = format!("{}/{}/pkg", WORK, pkg.name);
    let manifest_path = format!("{}/{}", DB, pkg.name);

    fs::create_dir_all(DB)?;
    let mut manifest = File::create(&manifest_path)?;
    install_tree(Path::new(&staging), Path::new("/"), &mut manifest)?;

    Ok(())
}

fn remove_package(name: &str) -> Result<(), Box<dyn Error>> {
    let manifest_path = format!("{}/{}", DB, name);

    let text = match fs::read_to_string(&manifest_path) {
        Ok(text) => text,
        Err(err) if err.kind() == io::ErrorKind::NotFound => {
            return Err(format!("{name}: package not installed").into());
        }
        Err(err) => return Err(err.into()),
    };

    for path in text.lines().rev() {
        println!("   {path}");
        let _ = fs::remove_file(path);
        let _ = fs::remove_dir(path);
    }

    fs::remove_file(&manifest_path)?;
    Ok(())
}

fn list_packages() -> Result<(), Box<dyn Error>> {
    let mut names = Vec::new();

    match fs::read_dir(DB) {
        Ok(entries) => {
            for entry in entries {
                let entry = entry?;
                if entry.file_type()?.is_file() {
                    names.push(entry.file_name().to_string_lossy().into_owned());
                }
            }
        }
        Err(err) if err.kind() == io::ErrorKind::NotFound => {}
        Err(err) => return Err(err.into()),
    }

    names.sort();
    for name in names {
        println!("{name}");
    }

    Ok(())
}
