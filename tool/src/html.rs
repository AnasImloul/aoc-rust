//! Extracts the puzzle text and example from an AoC puzzle page.

use htmd::{
    options::{CodeBlockStyle, Options},
    HtmlToMarkdown,
};
use scraper::{ElementRef, Html, Selector};

fn selector(css: &str) -> Selector {
    Selector::parse(css).expect("valid selector")
}

fn parts(doc: &Html) -> Vec<ElementRef<'_>> {
    doc.select(&selector("article.day-desc")).collect()
}

/// Returns the markdown and how many `day-desc` articles (parts) were found.
pub fn articles_to_markdown(page: &str) -> (String, usize) {
    let doc = Html::parse_document(page);
    let arts = parts(&doc);
    let converter = HtmlToMarkdown::builder()
        .options(Options {
            code_block_style: CodeBlockStyle::Fenced,
            ..Options::default()
        })
        .build();
    let md: Vec<String> = arts
        .iter()
        .map(|a| converter.convert(a.inner_html()).unwrap_or_default())
        .collect();
    (format!("{}\n", md.join("\n\n").trim()), arts.len())
}

pub fn part_count(page: &str) -> usize {
    parts(&Html::parse_document(page)).len()
}

pub struct Example {
    pub input: String,
    pub answer: Option<String>,
    /// False when the answer is missing or the block looks like an illustration
    /// (`...` or `^` marker lines), so it should be offered, not written.
    pub confident: bool,
}

/// Best-effort guess at the example of a part (1-based): the first code block
/// is the input, the last emphasized code after it is the expected answer.
pub fn example(page: &str, part: usize) -> Option<Example> {
    let doc = Html::parse_document(page);
    let arts = parts(&doc);
    let index = part.checked_sub(1)?;
    let art = *arts.get(index)?;

    let (own_input, answer) = scan(art);
    let mut input = own_input.or_else(|| arts[..index].iter().rev().find_map(|a| scan(*a).0))?;
    if !input.ends_with('\n') {
        input.push('\n');
    }
    let confident = answer.is_some() && !looks_like_illustration(&input);
    Some(Example {
        input,
        answer,
        confident,
    })
}

fn looks_like_illustration(input: &str) -> bool {
    input.contains("...") || input.lines().any(|l| l.trim_start().starts_with('^'))
}

/// Everything a human might pick as the example input of a part: its code
/// blocks, then short inline code snippets.
pub fn candidates(page: &str, part: usize) -> Vec<String> {
    let doc = Html::parse_document(page);
    let Some(art) = part
        .checked_sub(1)
        .and_then(|i| parts(&doc).get(i).copied())
    else {
        return Vec::new();
    };
    let mut out: Vec<String> = art
        .select(&selector("pre > code"))
        .map(|c| c.text().collect())
        .collect();
    for c in art.select(&selector("code")) {
        let in_pre = c
            .parent()
            .and_then(ElementRef::wrap)
            .is_some_and(|p| p.value().name() == "pre");
        let text = c.text().collect::<String>().trim().to_string();
        let fresh = !out.iter().any(|o| o.trim() == text);
        if !in_pre && text.chars().count() >= 3 && !text.contains(char::is_whitespace) && fresh {
            out.push(text);
        }
    }
    out.truncate(12);
    out
}

/// Walks one article in document order. The answer is the last emphasised code,
/// else the last inline code; the input is the code block right before it
/// (else the first block).
fn scan(art: ElementRef) -> (Option<String>, Option<String>) {
    let mut first_block = None;
    let mut last_block: Option<String> = None;
    let mut emphasised = None;
    let mut inline = None;
    for el in art.select(&selector("code, em")) {
        let text = el.text().collect::<String>();
        let in_pre = el
            .parent()
            .and_then(ElementRef::wrap)
            .is_some_and(|p| p.value().name() == "pre");
        if el.value().name() == "code" && in_pre {
            first_block.get_or_insert_with(|| text.clone());
            last_block = Some(text);
        } else if el.value().name() == "em" {
            let text = text.trim().to_string();
            if is_answer_like(&text) && is_code_emphasis(el) {
                emphasised = Some((text, last_block.clone()));
            }
        } else if !in_pre
            && el
                .parent()
                .and_then(ElementRef::wrap)
                .is_none_or(|p| p.value().name() != "em")
        {
            let text = text.trim().to_string();
            if is_answer_like(&text) {
                inline = Some((text, last_block.clone()));
            }
        }
    }
    match emphasised.or(inline) {
        Some((answer, block)) => (block.or(first_block), Some(answer)),
        None => (first_block, None),
    }
}

fn is_answer_like(text: &str) -> bool {
    !text.is_empty() && !text.contains(char::is_whitespace)
}

fn is_code_emphasis(em: ElementRef) -> bool {
    let text = em.text().collect::<String>();
    let wraps_code = em
        .select(&selector("code"))
        .any(|c| c.text().collect::<String>().trim() == text.trim());
    wraps_code
        || em
            .ancestors()
            .any(|a| ElementRef::wrap(a).is_some_and(|e| e.value().name() == "code"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_basic_markup() {
        let html = "<article class=\"day-desc\"><h2>--- Day 1: X ---</h2>\
            <p>Use <code>a&lt;b</code> and <em>this</em>.</p>\
            <pre><code>1\n2\n</code></pre></article>";
        let (md, n) = articles_to_markdown(html);
        assert_eq!(n, 1);
        assert!(md.contains("## --- Day 1: X ---"));
        assert!(md.contains("`a<b`"));
        assert!(md.contains("*this*"));
        assert!(md.contains("```\n1\n2\n```"));
    }

    #[test]
    fn extracts_example_and_answer() {
        let html = "<article class=\"day-desc\"><p>For example:</p>\
            <pre><code>1\n2\n</code></pre><p>Sum is <code><em>3</em></code>, \
            and <em>not this</em>. Total <em><code>42</code></em>.</p></article>";
        let ex = example(html, 1).unwrap();
        assert_eq!(ex.input, "1\n2\n");
        assert_eq!(ex.answer.as_deref(), Some("42"));
        assert!(example(html, 2).is_none());
    }

    #[test]
    fn part_two_reuses_earlier_input() {
        let html = "<article class=\"day-desc\"><pre><code>1\n2\n</code></pre>\
            <p>Gives <code>3</code>.</p></article>\
            <article class=\"day-desc\"><p>Again, <em><code>6</code></em>.</p></article>";
        let one = example(html, 1).unwrap();
        assert_eq!(one.answer.as_deref(), Some("3"));
        let two = example(html, 2).unwrap();
        assert_eq!(two.input, "1\n2\n");
        assert_eq!(two.answer.as_deref(), Some("6"));
    }

    #[test]
    fn uses_block_before_answer_and_ignores_prose_emphasis() {
        let html = "<article class=\"day-desc\"><pre><code>small\n</code></pre>\
            <p>Then a bigger one:</p><pre><code>big\n</code></pre>\
            <p>That gives <code>7</code>.</p>\
            <p><em>How many <code>x</code> are there?</em></p></article>";
        let ex = example(html, 1).unwrap();
        assert_eq!(ex.input, "big\n");
        assert_eq!(ex.answer.as_deref(), Some("7"));
    }

    #[test]
    fn flags_illustrations_as_unconfident() {
        let html = "<article class=\"day-desc\"><pre><code>abc...\n</code></pre>\
            <p>gives <code>7</code></p></article>";
        let ex = example(html, 1).unwrap();
        assert!(!ex.confident);
        assert_eq!(candidates(html, 1), vec!["abc...\n".to_string()]);
    }

    #[test]
    fn corpus_regressions() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../corpus");
        let Ok(table) = std::fs::read_to_string(dir.join("expected.tsv")) else {
            return;
        };
        let (mut ok, mut gap_pass, mut gaps, mut failures) = (0, 0, 0, Vec::new());
        for line in table
            .lines()
            .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        {
            let f: Vec<&str> = line.split('\t').collect();
            let (year, day, part, status, first_line, answer) =
                (f[0], f[1], f[2], f[3], f[4], f[5]);
            let Ok(page) = std::fs::read_to_string(dir.join(format!("{year}-{day}.html"))) else {
                continue;
            };
            let got = example(&page, part.parse().unwrap());
            let pass = got.as_ref().is_some_and(|e| {
                e.confident
                    && e.input.lines().next() == Some(first_line)
                    && e.answer.as_deref() == Some(answer)
            });
            match (status, pass) {
                ("ok", true) => ok += 1,
                ("ok", false) => failures.push(format!("{year} day {day} part {part}")),
                (_, true) => gap_pass += 1,
                (_, false) => gaps += 1,
            }
        }
        println!("corpus: {ok} ok, {gap_pass} known gaps now pass, {gaps} known gaps still fail");
        assert!(failures.is_empty(), "corpus regressions: {failures:?}");
    }
}
