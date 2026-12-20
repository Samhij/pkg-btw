pub mod pkg;
pub mod build;
pub mod install;
pub mod list;

pub const PORTS: &str = "/usr/ports";
pub const WORK: &str = "/tmp/btw";
pub const DB: &str = "/var/lib/btw";

pub fn green(msg: &str) {
    println!("\x1b[32m{msg}\x1b[0m");
}