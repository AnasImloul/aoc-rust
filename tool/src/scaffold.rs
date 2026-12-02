use crate::{html::Example, paths::Day};
use anyhow::{Context, Result};
use std::{
    fs,
    io::{ErrorKind, Write},
    path::{Path, PathBuf},
};

const CARGO_TOML: &str = include_str!("../templates/Cargo.toml.tmpl");
const PART_RS: &str = include_str!("../templates/part.rs.tmpl");

fn render(template: &str, d: &Day, part: Option<u8>) -> String {
    template
        .replace("{{pkg}}", &d.pkg())
        .replace("{{year}}", &d.year.to_string())
        .replace("{{day}}", &d.day.to_string())
        .replace("{{part}}", &part.map(|p| p.to_string()).unwrap_or_default())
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
    let bin = dir.join("src").join("bin");
    fs::create_dir_all(&bin).with_context(|| format!("creating {}", bin.display()))?;

    let files: Vec<(PathBuf, String)> = vec![
        (dir.join("Cargo.toml"), render(CARGO_TOML, d, None)),
        (bin.join("part1.rs"), render(PART_RS, d, Some(1))),
        (dir.join("src").join("lib.rs"), String::new()),
        (dir.join("example.txt"), String::new()),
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

/// Adds part2.rs and its `[[bin]]` entry to the day's manifest (never overwrites).
pub fn create_part2(root: &Path, d: &Day) -> Result<()> {
    let dir = d.dir(root);
    let path = dir.join("src").join("bin").join("part2.rs");
    let rel = path.strip_prefix(root).unwrap_or(&path);
    if write_new(&path, &render(PART_RS, d, Some(2)))? {
        println!("  created {}", rel.display());
    } else {
        println!("  exists  {} (kept)", rel.display());
    }

    let manifest = dir.join("Cargo.toml");
    let text =
        fs::read_to_string(&manifest).with_context(|| format!("reading {}", manifest.display()))?;
    let name = format!("{}-part2", d.pkg());
    if !text.contains(&format!("\"{name}\"")) {
        let entry = format!("[[bin]]\nname = \"{name}\"\npath = \"src/bin/part2.rs\"\n\n");
        let text = match text.find("[dependencies]") {
            Some(i) => format!("{}{}{}", &text[..i], entry, &text[i..]),
            None => format!("{text}\n{entry}"),
        };
        fs::write(&manifest, text)?;
        println!("  updated Cargo.toml (added part 2 binary)");
    }
    Ok(())
}

/// Writes the example input and fills the expected answer into the part's test.
/// Non-empty example files and already-filled assertions are never touched.
/// Part 2 reuses example.txt when its example is identical, else uses example2.txt.
pub fn apply_example(root: &Path, d: &Day, part: u8, ex: &Example) -> Result<()> {
    let dir = d.dir(root);
    let mut file = "example.txt";
    if part == 2 {
        let first = fs::read_to_string(dir.join("example.txt")).unwrap_or_default();
        if !first.trim().is_empty() && first != ex.input {
            file = "example2.txt";
        }
    }
    let example_path = dir.join(file);
    if is_blank(&example_path) {
        fs::write(&example_path, &ex.input)?;
        println!("  saved {file} (from the puzzle text)");
    } else {
        println!("  {file} already has content, kept");
    }

    let part_path = dir.join("src").join("bin").join(format!("part{part}.rs"));
    let Ok(src) = fs::read_to_string(&part_path) else {
        return Ok(());
    };
    let mut out = src.replace(
        "include_str!(\"../../example.txt\")",
        &format!("include_str!(\"../../{file}\")"),
    );
    match &ex.answer {
        Some(a) if out.contains("\"TODO\"") => {
            out = out.replace("\"TODO\"", &format!("{a:?}"));
            println!("  part{part}.rs test expects {a} (guessed from the text, please verify)");
        }
        Some(_) => println!("  part{part}.rs test already filled in, kept"),
        None => eprintln!("  warning: no expected answer found; fill in the TODO in part{part}.rs"),
    }
    if out != src {
        fs::write(&part_path, out)?;
    }
    Ok(())
}

/// Adds the remaining example cases to the part's tests as one extra test.
/// Does nothing if the part file has no tests module or already has the test.
pub fn add_extra_cases(root: &Path, d: &Day, part: u8, cases: &[Example]) -> Result<()> {
    let part_path = d
        .dir(root)
        .join("src")
        .join("bin")
        .join(format!("part{part}.rs"));
    let Ok(src) = fs::read_to_string(&part_path) else {
        return Ok(());
    };
    match insert_extra_cases(&src, cases) {
        Some(out) => {
            fs::write(&part_path, out)?;
            println!(
                "  part{part}.rs: added {} more example case(s) (guessed from the text, please verify)",
                cases.len()
            );
        }
        None => println!(
            "  part{part}.rs: extra example cases not added (already present or no tests module)"
        ),
    }
    Ok(())
}

fn insert_extra_cases(src: &str, cases: &[Example]) -> Option<String> {
    if cases.is_empty() || src.contains("fn extra_examples") || !src.contains("mod tests") {
        return None;
    }
    let end = src.rfind('}')?;
    let rows: String = cases
        .iter()
        .map(|c| {
            format!(
                "            ({:?}, {:?}),\n",
                c.input.trim_end_matches('\n'),
                c.answer.as_deref().unwrap_or("TODO")
            )
        })
        .collect();
    Some(format!(
        "{}\n    #[test]\n    fn extra_examples() {{\n        for (input, expected) in [\n{rows}        ] {{\n            assert_eq!(solve(input).to_string(), expected, \"{{input}}\");\n        }}\n    }}\n}}\n",
        src[..end].trim_end_matches(' ')
    ))
}

fn is_blank(path: &Path) -> bool {
    fs::read_to_string(path)
        .map(|s| s.trim().is_empty())
        .unwrap_or(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inserts_extra_test_once() {
        let src =
            "fn solve() {}\n\n#[cfg(test)]\nmod tests {\n    #[test]\n    fn example() {}\n}\n";
        let case = Example {
            input: "abc\n".into(),
            answer: Some("3".into()),
            confident: true,
        };
        let out = insert_extra_cases(src, &[case]).unwrap();
        assert!(out.contains("(\"abc\", \"3\"),"));
        assert!(out.trim_end().ends_with("}\n}"));
        assert!(insert_extra_cases(&out, &[]).is_none());
        assert!(out.matches("fn extra_examples").count() == 1);
    }
}
