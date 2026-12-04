use crate::paths::Day;
use anyhow::{Context, Result};
use std::{
    fs,
    io::{ErrorKind, Write},
    path::{Path, PathBuf},
};

const CARGO_TOML: &str = include_str!("../templates/Cargo.toml.tmpl");
const DAY_RS: &str = include_str!("../templates/day.rs.tmpl");
const EXAMPLES_TOML: &str = include_str!("../templates/examples.toml.tmpl");

fn render(template: &str, d: &Day) -> String {
    template.replace("{{pkg}}", &d.pkg())
}

/// Writes the file only if it does not exist yet. Returns whether it was created.
/// Existing solutions are never overwritten.
fn write_new(path: &Path, content: &str) -> Result<bool> {
    match fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
    {
        Ok(mut f) => {
            f.write_all(content.as_bytes())
                .with_context(|| format!("writing {}", path.display()))?;
            Ok(true)
        }
        Err(e) if e.kind() == ErrorKind::AlreadyExists => Ok(false),
        Err(e) => Err(e).with_context(|| format!("creating {}", path.display())),
    }
}

pub fn create_day(root: &Path, d: &Day) -> Result<()> {
    let dir = d.dir(root);
    let src = dir.join("src");
    let data = dir.join("data");
    for sub in [&src, &data] {
        fs::create_dir_all(sub).with_context(|| format!("creating {}", sub.display()))?;
    }

    let files: Vec<(PathBuf, String)> = vec![
        (dir.join("Cargo.toml"), render(CARGO_TOML, d)),
        (src.join("main.rs"), render(DAY_RS, d)),
        (data.join("examples.toml"), EXAMPLES_TOML.to_string()),
    ];
    for (path, content) in files {
        let rel = path.strip_prefix(root).unwrap_or(&path);
        if write_new(&path, &content)? {
            println!("  created {}", rel.display());
        } else {
            println!("  exists  {} (kept)", rel.display());
        }
    }
    Ok(())
}

/// Resolves the workspace so the new day crate is registered in Cargo.lock.
pub fn sync_lockfile(root: &Path) {
    let status = std::process::Command::new("cargo")
        .args(["metadata", "--format-version", "1", "--offline"])
        .current_dir(root)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status();
    match status {
        Ok(s) if s.success() => println!("  updated Cargo.lock"),
        _ => eprintln!("warning: could not update Cargo.lock; run `cargo metadata` manually"),
    }
}

/// Adds `part2` to the day's `day!` call and appends a stub with part 1's signature.
/// Does nothing if part 2 is already there.
pub fn create_part2(root: &Path, d: &Day) -> Result<()> {
    let path = d.dir(root).join("src").join("main.rs");
    let src = fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
    match add_part2(&src) {
        Some(out) => {
            fs::write(&path, out)?;
            println!("  updated src/main.rs (added part2)");
        }
        None => println!("  src/main.rs already has part2 (kept)"),
    }
    Ok(())
}

fn add_part2(src: &str) -> Option<String> {
    if src.contains("fn part2") {
        return None;
    }
    let start = src.find("day!(")? + "day!(".len();
    let end = start + src[start..].find(')')?;
    let args: Vec<&str> = src[start..end].split(',').map(str::trim).collect();
    if args.len() != 2 {
        return None;
    }
    let signature = src
        .lines()
        .find(|l| l.trim_start().starts_with("fn part1("))
        .and_then(|l| l.split('{').next())
        .map(|l| l.trim_end().replace("fn part1(", "fn part2("))
        .unwrap_or_else(|| "fn part2(_data: &[&str]) -> usize".to_string());
    Some(format!(
        "{}{}, part2{}\n{} {{\n    todo!()\n}}\n",
        &src[..start],
        args.join(", "),
        &src[end..].trim_end(),
        signature
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_part2_once() {
        let src = "use utils::*;\n\nday!(parse, part1);\n\nfn parse(i: &str) -> Vec<i64> { vec![] }\n\nfn part1(data: &[i64]) -> i64 {\n    0\n}\n";
        let out = add_part2(src).unwrap();
        assert!(out.contains("day!(parse, part1, part2);"));
        assert!(out.contains("fn part2(data: &[i64]) -> i64 {\n    todo!()\n}"));
        assert!(add_part2(&out).is_none());
    }
}
