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
    /// False when the answer is missing or not a number, the block looks like an
    /// illustration, a trace or a table, or the page has several candidate blocks,
    /// so it should be offered, not written.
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
    let (mut input, source) = match own_input {
        Some(input) => (input, art),
        None => arts[..index]
            .iter()
            .rev()
            .find_map(|a| scan(*a).0.map(|input| (input, *a)))?,
    };
    if !input.ends_with('\n') {
        input.push('\n');
    }
    let confident = answer.as_deref().is_some_and(is_numeric)
        && !looks_like_illustration(&input)
        && !looks_labelled(&input)
        && usable_blocks(source) == 1;
    Some(Example {
        input,
        answer,
        confident,
    })
}

/// Code blocks that could be an example input. With several, which one pairs
/// with which answer is a guess, so only a single one is trusted.
fn usable_blocks(art: ElementRef) -> usize {
    art.select(&selector("pre > code"))
        .map(|c| c.text().collect::<String>())
        .filter(|b| !looks_like_illustration(b) && !looks_labelled(b))
        .count()
}

/// A block that starts with a label or a table header is a trace or a figure
/// (`Initial state:`, `== Minute 1 ==`, `Date   ID   Minute`), not puzzle input.
fn looks_labelled(input: &str) -> bool {
    let Some(first) = input.lines().find(|l| !l.trim().is_empty()) else {
        return false;
    };
    let lower = first.trim().to_lowercase();
    const LABELS: [&str; 11] = [
        "==", "--", "initial", "after", "before", "layer ", "step", "minute", "round", "date ",
        "value:",
    ];
    let header = first
        .chars()
        .collect::<Vec<_>>()
        .windows(4)
        .any(|w| w[0].is_alphabetic() && w[1] == ' ' && w[2] == ' ' && w[3].is_alphabetic());
    LABELS.iter().any(|l| lower.starts_with(l)) || header
}

/// Teaching diagrams, not puzzle input: a line that is a pattern cut off with a
/// trailing `...` (and has no other dots, unlike a grid row), or a `^` pointer
/// followed by a text label.
fn looks_like_illustration(input: &str) -> bool {
    input.lines().any(|line| {
        let ellipsis = line
            .strip_suffix("...")
            .is_some_and(|rest| !rest.is_empty() && !rest.contains('.'));
        let pointer = line
            .trim_start()
            .strip_prefix("^ ")
            .is_some_and(|rest| rest.starts_with(char::is_alphabetic));
        ellipsis || pointer
    })
}

/// Every example worth storing as a test case, in reading order. A confident
/// block example wins on its own. A page with blocks that aren't trusted yields
/// nothing. A page without any blocks yields its inline examples whose result is
/// the only number in the same list item or paragraph (`` `abc` gives `3` ``).
pub fn examples(page: &str, part: usize) -> Vec<Example> {
    if let Some(ex) = example(page, part) {
        if ex.confident {
            return vec![ex];
        }
    }
    inline_cases(page, part)
}

fn inline_cases(page: &str, part: usize) -> Vec<Example> {
    let doc = Html::parse_document(page);
    let Some(art) = part
        .checked_sub(1)
        .and_then(|i| parts(&doc).get(i).copied())
    else {
        return Vec::new();
    };
    if usable_blocks(art) > 0 {
        return Vec::new();
    }
    let mut out: Vec<Example> = Vec::new();
    for code in art.select(&selector("code")) {
        let in_pre = code
            .parent()
            .and_then(ElementRef::wrap)
            .is_some_and(|p| p.value().name() == "pre");
        let text = code.text().collect::<String>().trim().to_string();
        let wanted = text.chars().count() >= 3 && !text.contains(char::is_whitespace);
        if in_pre || !wanted || is_numeric(&text) || out.iter().any(|e| e.input.trim() == text) {
            continue;
        }
        let Some(container) = code
            .ancestors()
            .filter_map(ElementRef::wrap)
            .find(|e| matches!(e.value().name(), "li" | "p"))
        else {
            continue;
        };
        let numbers: Vec<(bool, String)> = container
            .select(&selector("code"))
            .scan(false, |seen, k| {
                if k.id() == code.id() {
                    *seen = true;
                }
                Some((*seen, k.text().collect::<String>().trim().to_string()))
            })
            .filter(|(_, t)| is_numeric(t))
            .collect();
        let answer = match numbers.as_slice() {
            [(true, n)] => Some(n.clone()),
            _ => None,
        };
        if let Some(answer) = answer {
            out.push(Example {
                input: format!("{text}\n"),
                answer: Some(answer),
                confident: true,
            });
        }
    }
    out
}

pub struct Candidate {
    pub input: String,
    /// Guess: the first numeric inline code after the candidate.
    pub answer: Option<String>,
}

fn is_numeric(text: &str) -> bool {
    let digits = text.strip_prefix('-').unwrap_or(text);
    !digits.is_empty() && digits.chars().all(|c| c.is_ascii_digit())
}

/// Everything a human might pick as the example input of a part, in reading
/// order: its code blocks and short inline snippets (numbers are treated as
/// answers, not inputs), each with its likely expected answer.
pub fn candidates(page: &str, part: usize) -> Vec<Candidate> {
    let doc = Html::parse_document(page);
    let Some(art) = part
        .checked_sub(1)
        .and_then(|i| parts(&doc).get(i).copied())
    else {
        return Vec::new();
    };
    let codes: Vec<(String, bool)> = art
        .select(&selector("code"))
        .map(|c| {
            let in_pre = c
                .parent()
                .and_then(ElementRef::wrap)
                .is_some_and(|p| p.value().name() == "pre");
            let text = c.text().collect::<String>();
            (
                if in_pre {
                    text
                } else {
                    text.trim().to_string()
                },
                in_pre,
            )
        })
        .collect();

    let mut out: Vec<Candidate> = Vec::new();
    for (i, (text, is_block)) in codes.iter().enumerate() {
        let wanted = if *is_block {
            true
        } else {
            text.chars().count() >= 3 && !text.contains(char::is_whitespace) && !is_numeric(text)
        };
        if !wanted || out.iter().any(|c| c.input.trim() == text.trim()) {
            continue;
        }
        if *is_block && looks_like_illustration(text) {
            continue;
        }
        let answer = codes[i + 1..]
            .iter()
            .find(|(t, block)| !block && is_numeric(t))
            .map(|(t, _)| t.clone());
        out.push(Candidate {
            input: text.clone(),
            answer,
        });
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
        assert!(candidates(html, 1).is_empty());
    }

    #[test]
    fn grid_rows_are_not_illustrations() {
        assert!(!looks_like_illustration("..#...\n.^....\n#....."));
        assert!(looks_like_illustration("abcabc...\n"));
        assert!(looks_like_illustration("abc\n  ^ robot here\n"));
    }

    #[test]
    fn candidates_carry_their_answer() {
        let html = "<article class=\"day-desc\"><ul>\
            <li>Program <code>roygbv</code> travels <code>11</code>.</li>\
            <li>Program <code>vbgyor</code> travels <code>30</code>.</li></ul></article>";
        let c = candidates(html, 1);
        assert_eq!(c.len(), 2);
        assert_eq!(
            (c[0].input.as_str(), c[0].answer.as_deref()),
            ("roygbv", Some("11"))
        );
        assert_eq!(
            (c[1].input.as_str(), c[1].answer.as_deref()),
            ("vbgyor", Some("30"))
        );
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
            let got = examples(&page, part.parse().unwrap()).into_iter().next();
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

    #[test]
    fn inline_cases_need_their_result_in_the_same_item() {
        let html = "<article class=\"day-desc\"><p>Try <code>obbvb</code>:</p>\
            <ul><li>Program <code>roygbv</code> travels <code>11</code>.</li>\
            <li>Program <code>vbgyor</code> travels <code>30</code>.</li></ul>\
            <p>Total <code>16</code>.</p></article>";
        let cases = examples(html, 1);
        let got: Vec<_> = cases
            .iter()
            .map(|c| (c.input.trim(), c.answer.as_deref().unwrap()))
            .collect();
        assert_eq!(got, vec![("roygbv", "11"), ("vbgyor", "30")]);
    }

    #[test]
    fn ambiguous_inline_numbers_are_skipped() {
        let html = "<article class=\"day-desc\"><p><code>FBFBBF</code> is row <code>44</code>, \
            column <code>5</code>, seat <code>357</code>.</p></article>";
        assert!(examples(html, 1).is_empty());
    }

    #[test]
    fn labelled_and_non_numeric_blocks_are_unconfident() {
        let labelled = "<article class=\"day-desc\"><pre><code>Initial state:\n.#.\n</code></pre>\
            <p>gives <code>7</code></p></article>";
        assert!(!example(labelled, 1).unwrap().confident);
        let text_answer = "<article class=\"day-desc\"><pre><code>abc\n</code></pre>\
            <p>gives <code>easter</code></p></article>";
        assert!(!example(text_answer, 1).unwrap().confident);
        let fine = "<article class=\"day-desc\"><pre><code>3   4\n</code></pre>\
            <p>gives <code>7</code></p></article>";
        assert!(example(fine, 1).unwrap().confident);
    }

    #[test]
    fn several_blocks_are_not_trusted() {
        let html = "<article class=\"day-desc\"><pre><code>one\n</code></pre>\
            <p>gives <code>3</code></p><pre><code>two\n</code></pre>\
            <p>gives <code>5</code></p></article>";
        assert!(!example(html, 1).unwrap().confident);
        assert!(examples(html, 1).is_empty());
        assert_eq!(candidates(html, 1).len(), 2);
    }
}
