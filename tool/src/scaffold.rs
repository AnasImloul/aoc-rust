use crate::{html::Example, paths::Day};
use anyhow::{Context, Result};
use std::{
    fs,
    io::{ErrorKind, Write},
    path::{Path, PathBuf},
};

const CARGO_TOML: &str = include_str!("../templates/Cargo.toml.tmpl");
const DAY_RS: &str = include_str!("../templates/day.rs.tmpl");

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
        (data.join("example.txt"), String::new()),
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

/// Writes the example as an `example*.txt` case with its expected answer in the
/// matching `.answers` file. Existing files and recorded answers are never touched;
/// an identical existing case is reused, a different one gets the next free number.
pub fn apply_example(root: &Path, d: &Day, part: u8, ex: &Example) -> Result<()> {
    let dir = d.dir(root).join("data");
    let stem = case_stem(&dir, &ex.input)?;
    match &ex.answer {
        Some(a) => {
            if record_answer(&dir, &stem, part, a)? {
                println!(
                    "  {stem}.answers: part{part} = {a} (guessed from the text, please verify)"
                );
            } else {
                println!("  {stem}.answers already has part{part}, kept");
            }
        }
        None => eprintln!(
            "  warning: no expected answer found; add `part{part}: ...` to {stem}.answers"
        ),
    }
    Ok(())
}

/// Stores the remaining example cases of a part, each as its own case.
pub fn add_extra_cases(root: &Path, d: &Day, part: u8, cases: &[Example]) -> Result<()> {
    for case in cases {
        apply_example(root, d, part, case)?;
    }
    Ok(())
}

/// Many tiny examples go to one `cases.tsv` instead of two files each.
const TSV_MIN_CASES: usize = 3;

pub fn fits_tsv(cases: &[Example]) -> bool {
    cases.len() >= TSV_MIN_CASES
        && cases.iter().all(|c| {
            let input = c.input.trim_end();
            c.answer.is_some()
                && !input.is_empty()
                && !input.contains(['\n', '\t'])
                && c.answer
                    .as_deref()
                    .is_some_and(|a| !a.contains(['\n', '\t']))
        })
}

/// Appends `input<TAB>part<TAB>answer` rows, skipping rows already present.
pub fn add_tsv_cases(root: &Path, d: &Day, part: u8, cases: &[Example]) -> Result<()> {
    let path = d.dir(root).join("data").join("cases.tsv");
    let mut text = fs::read_to_string(&path).unwrap_or_default();
    let mut added = 0;
    for case in cases {
        let row = format!(
            "{}\t{part}\t{}",
            case.input.trim_end(),
            case.answer.as_deref().unwrap_or_default()
        );
        if text.lines().any(|l| l == row) {
            continue;
        }
        if !text.is_empty() && !text.ends_with('\n') {
            text.push('\n');
        }
        text.push_str(&row);
        text.push('\n');
        added += 1;
    }
    if added > 0 {
        fs::write(&path, text)?;
        println!(
            "  cases.tsv: added {added} row(s) for part {part} (guessed from the text, please verify)"
        );
    }
    Ok(())
}

/// The case whose input equals `input`, else the empty `example.txt`, else a new `exampleN.txt`.
fn case_stem(dir: &Path, input: &str) -> Result<String> {
    let same = |a: &str, b: &str| a.trim_end() == b.trim_end();
    let mut n = 1;
    loop {
        let stem = if n == 1 {
            "example".to_string()
        } else {
            format!("example{n}")
        };
        let path = dir.join(format!("{stem}.txt"));
        match fs::read_to_string(&path) {
            Ok(text) if same(&text, input) => return Ok(stem),
            Ok(text) if !text.trim().is_empty() => n += 1,
            _ => {
                fs::write(&path, input)?;
                println!("  saved {stem}.txt (from the puzzle text)");
                return Ok(stem);
            }
        }
    }
}

/// Appends `part{N}: answer` unless that part already has one. Returns whether it wrote.
fn record_answer(dir: &Path, stem: &str, part: u8, answer: &str) -> Result<bool> {
    let path = dir.join(format!("{stem}.answers"));
    let mut text = fs::read_to_string(&path).unwrap_or_default();
    let key = format!("part{part}:");
    if text.lines().any(|l| l.trim_start().starts_with(&key)) {
        return Ok(false);
    }
    if !text.is_empty() && !text.ends_with('\n') {
        text.push('\n');
    }
    if answer.contains('\n') {
        text.push_str(&format!("{key}\n{}\n", answer.trim_end()));
    } else {
        text.push_str(&format!("{key} {answer}\n"));
    }
    fs::write(&path, text)?;
    Ok(true)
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

    #[test]
    fn stores_cases_with_answers() {
        let tmp = std::env::temp_dir().join(format!("aoc-scaffold-{}", std::process::id()));
        let d = Day { year: 2099, day: 1 };
        let data = d.dir(&tmp).join("data");
        fs::create_dir_all(&data).unwrap();
        let ex = |input: &str, answer: &str| Example {
            input: input.into(),
            answer: Some(answer.into()),
            confident: true,
        };
        apply_example(&tmp, &d, 1, &ex("abc\n", "3")).unwrap();
        apply_example(&tmp, &d, 2, &ex("abc\n", "6")).unwrap();
        apply_example(&tmp, &d, 2, &ex("xyz\n", "9")).unwrap();
        apply_example(&tmp, &d, 1, &ex("abc\n", "99")).unwrap();
        let read = |f: &str| fs::read_to_string(data.join(f)).unwrap();
        let got = (
            read("example.answers"),
            read("example2.txt"),
            read("example2.answers"),
        );
        fs::remove_dir_all(&tmp).unwrap();
        assert_eq!(got.0, "part1: 3\npart2: 6\n");
        assert_eq!(got.1, "xyz\n");
        assert_eq!(got.2, "part2: 9\n");
    }

    #[test]
    fn tiny_cases_go_to_one_tsv() {
        let tmp = std::env::temp_dir().join(format!("aoc-tsv-{}", std::process::id()));
        let d = Day { year: 2099, day: 2 };
        let data = d.dir(&tmp).join("data");
        fs::create_dir_all(&data).unwrap();
        let ex = |input: &str, answer: &str| Example {
            input: input.into(),
            answer: Some(answer.into()),
            confident: true,
        };
        let cases = [ex("a", "1"), ex("b", "2"), ex("c", "3")];
        assert!(fits_tsv(&cases));
        assert!(!fits_tsv(&cases[..2]));
        assert!(!fits_tsv(&[ex("a", "1"), ex("b", "2"), ex("x\ny", "3")]));
        add_tsv_cases(&tmp, &d, 1, &cases).unwrap();
        add_tsv_cases(&tmp, &d, 1, &cases).unwrap();
        let got = fs::read_to_string(data.join("cases.tsv")).unwrap();
        fs::remove_dir_all(&tmp).unwrap();
        assert_eq!(got, "a\t1\t1\nb\t1\t2\nc\t1\t3\n");
    }
}
