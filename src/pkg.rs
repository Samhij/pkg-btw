use std::error::Error;
use std::path::Path;
use std::process;

pub struct Pkg {
    pub name: String,
    pub version: String,
    pub source: String,
    pub depends: String,
}

impl Pkg {
    pub fn load(path: &Path) -> Result<Pkg, Box<dyn Error>> {
        let script = format!(
            ". {} 2>/dev/null; echo \"$name\"; echo \"$version\"; echo \"${{source[@]}}\"; echo \"${{depends[@]}}\";",
            path.display()
        );

        let output = process::Command::new("bash")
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
