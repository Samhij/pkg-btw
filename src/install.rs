use crate::pkg::Pkg;
use crate::{DB, WORK};
use std::error::Error;
use std::fs::File;
use std::io::Write;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::Path;
use std::{fs, io};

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

pub fn install_files(pkg: &Pkg) -> Result<(), Box<dyn Error>> {
    let staging = format!("{}/{}/pkg", WORK, pkg.name);
    let manifest_path = format!("{}/{}", DB, pkg.name);

    fs::create_dir_all(DB)?;
    let mut manifest = File::create(&manifest_path)?;
    install_tree(Path::new(&staging), Path::new("/"), &mut manifest)?;

    Ok(())
}

pub fn remove_package(name: &str) -> Result<(), Box<dyn Error>> {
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
