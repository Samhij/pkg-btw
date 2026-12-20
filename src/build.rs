use crate::pkg::Pkg;
use crate::{PORTS, WORK};
use std::error::Error;
use std::fs;
use std::io::{IsTerminal, Write};
use std::path::Path;
use std::process;
use std::thread;
use std::time::Duration;

pub fn run(dir: Option<&Path>, program: &str, args: &[&str]) -> Result<(), Box<dyn Error>> {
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

fn parse_content_length(headers: &str) -> Option<u64> {
    let mut len = None;
    for line in headers.lines() {
        let Some((key, value)) = line.split_once(':') else {
            continue;
        };
        if key.eq_ignore_ascii_case("content-length") {
            len = value.trim().parse().ok();
        }
    }
    len.filter(|&n| n > 0)
}

fn content_length(url: &str) -> Option<u64> {
    let output = process::Command::new("curl")
        .args(["-fsIL", url])
        .output()
        .ok()?;
    if output.status.success() {
        parse_content_length(&String::from_utf8_lossy(&output.stdout))
    } else {
        None
    }
}

fn format_size(n: u64) -> String {
    const UNITS: [&str; 4] = ["B", "K", "M", "G"];
    let mut value = n as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{n}B")
    } else {
        format!("{value:.1}{}", UNITS[unit])
    }
}

fn render_bar(done: u64, total: Option<u64>, width: usize) -> String {
    match total {
        Some(total) => {
            let frac = (done.min(total) as f64) / (total as f64);
            let filled = ((frac * width as f64).round() as usize).min(width);
            format!(
                "{}{} {:>3.0}%",
                "█".repeat(filled),
                "░".repeat(width - filled),
                frac * 100.0
            )
        }
        None => {
            let pos = ((done / 8192) as usize) % width.max(1);
            (0..width)
                .map(|i| if i == pos { '█' } else { '░' })
                .collect()
        }
    }
}

fn draw_progress(name: &str, done: u64, total: Option<u64>) {
    let bar = render_bar(done, total, 28);
    let sizes = match total {
        Some(total) => format!("{}/{}", format_size(done), format_size(total)),
        None => format_size(done),
    };
    let mut err = std::io::stderr();
    let _ = write!(err, "\r  \x1b[32m{bar}\x1b[0m  {sizes}  {name}\x1b[K");
    let _ = err.flush();
}

fn download(dir: &Path, url: &str, filename: &str) -> Result<(), Box<dyn Error>> {
    let dest = dir.join(filename);
    let show_bar = std::io::stderr().is_terminal();
    let total = if show_bar { content_length(url) } else { None };

    // shortcut: polls the output file size; switch to curl callbacks if the bar needs transfer rate
    let mut child = process::Command::new("curl")
        .args(["-fL", "-sS", "-O", url])
        .current_dir(dir)
        .spawn()?;

    loop {
        if show_bar {
            let done = fs::metadata(&dest).map(|m| m.len()).unwrap_or(0);
            draw_progress(filename, done, total);
        }

        if let Some(status) = child.try_wait()? {
            if show_bar {
                let done = fs::metadata(&dest).map(|m| m.len()).unwrap_or(0);
                draw_progress(filename, done, total.or(Some(done)));
                eprintln!();
            }
            return if status.success() {
                Ok(())
            } else {
                Err("curl failed".into())
            };
        }

        thread::sleep(Duration::from_millis(80));
    }
}

pub fn build(pkg: &Pkg) -> Result<(), Box<dyn Error>> {
    let work_dir = format!("{}/{}", WORK, pkg.name);
    let src_dir = format!("{}/src", work_dir);
    let pkg_dir = format!("{}/pkg", work_dir);

    let tarball = Path::new(&pkg.source)
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or("source URL has no filename")?;

    run(None, "rm", &["-rf", &work_dir])?;
    run(None, "mkdir", &["-p", &src_dir, &pkg_dir])?;
    download(Path::new(&src_dir), &pkg.source, tarball)?;

    run(Some(Path::new(&src_dir)), "tar", &["-xf", tarball])?;

    let script = format!("set -e; . {}/{}/Pkgfile; build", PORTS, pkg.name);
    let status = process::Command::new("bash")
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn content_length_uses_last_redirect() {
        let headers = "\
HTTP/1.1 302 Moved Temporarily
Content-Length: 166

HTTP/1.1 200 OK
Content-Length: 1033297
";
        assert_eq!(parse_content_length(headers), Some(1033297));
    }

    #[test]
    fn bar_fills_with_block_chars() {
        let half = render_bar(50, Some(100), 10);
        assert_eq!(half, "█████░░░░░  50%");
        let done = render_bar(100, Some(100), 10);
        assert_eq!(done, "██████████ 100%");
    }
}
