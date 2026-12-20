pub mod cli;
pub mod pkg;
pub mod build;
pub mod install;
pub mod list;

use std::ffi::OsStr;

pub const PORTS: &str = "/usr/ports";
pub const WORK: &str = "/tmp/btw";
pub const DB: &str = "/var/lib/btw";

const DEPS: [&str; 5] = ["bash", "curl", "tar", "rm", "mkdir"];

pub fn green(msg: &str) {
    println!("\x1b[32m{msg}\x1b[0m");
}

fn on_path(path: &OsStr, cmd: &str) -> bool {
    std::env::split_paths(path).any(|dir| dir.join(cmd).is_file())
}

pub fn missing_deps() -> Vec<&'static str> {
    let path = std::env::var_os("PATH").unwrap_or_default();
    missing_in(&path, &DEPS)
}

fn missing_in(path: &OsStr, cmds: &[&'static str]) -> Vec<&'static str> {
    cmds.iter()
        .copied()
        .filter(|cmd| !on_path(path, cmd))
        .collect()
}

pub fn check_deps() -> Result<(), String> {
    let missing = missing_deps();
    if missing.is_empty() {
        Ok(())
    } else {
        Err(format!("missing dependencies: {}", missing.join(", ")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::os::unix::fs::PermissionsExt;

    #[test]
    fn reports_commands_absent_from_path() {
        let dir = std::env::temp_dir().join("btw-deps-test");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let curl = dir.join("curl");
        fs::write(&curl, "").unwrap();
        fs::set_permissions(&curl, fs::Permissions::from_mode(0o755)).unwrap();

        let missing = missing_in(dir.as_os_str(), &["curl", "tar"]);
        assert_eq!(missing, vec!["tar"]);

        let _ = fs::remove_dir_all(&dir);
    }
}