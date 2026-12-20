use crate::{DB, PORTS};
use std::error::Error;
use std::{fs, io};

pub fn list_packages(show_available: bool) -> Result<(), Box<dyn Error>> {
    let mut names = Vec::new();

    match fs::read_dir(if show_available { PORTS } else { DB }) {
        Ok(entries) => {
            for entry in entries {
                let entry = entry?;

                if show_available {
                    if entry.file_type()?.is_dir() {
                        names.push(entry.file_name().to_string_lossy().into_owned());
                    }
                } else {
                    if entry.file_type()?.is_file() {
                        names.push(entry.file_name().to_string_lossy().into_owned());
                    }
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
