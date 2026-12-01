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
}

/// Best-effort guess at the example of a part (1-based): the first code block
/// is the input, the last emphasized code after it is the expected answer.
pub fn example(page: &str, part: usize) -> Option<Example> {
    let doc = Html::parse_document(page);
    let arts = parts(&doc);
    let index = part.checked_sub(1)?;
    let art = *arts.get(index)?;

    let own_input = first_code_block(art);
    let mut seen_input = false;
    let mut answer = None;
    for el in art.select(&selector("pre > code, em")) {
        if el.value().name() == "code" {
            seen_input = true;
        } else if (seen_input || own_input.is_none()) && is_code_emphasis(el) {
            let text = el.text().collect::<String>().trim().to_string();
            if !text.is_empty() {
                answer = Some(text);
            }
        }
    }
    if answer.is_none() {
        answer = last_inline_code(art);
    }

    let mut input = own_input.or_else(|| {
        arts[..index]
            .iter()
            .rev()
            .find_map(|a| first_code_block(*a))
    })?;
    if !input.ends_with('\n') {
        input.push('\n');
    }
    Some(Example { input, answer })
}

fn first_code_block(art: ElementRef) -> Option<String> {
    art.select(&selector("pre > code"))
        .next()
        .map(|c| c.text().collect())
}

fn last_inline_code(art: ElementRef) -> Option<String> {
    art.select(&selector("code"))
        .filter(|c| {
            c.parent()
                .and_then(ElementRef::wrap)
                .is_none_or(|p| p.value().name() != "pre")
        })
        .map(|c| c.text().collect::<String>().trim().to_string())
        .filter(|t| !t.is_empty())
        .last()
}

fn is_code_emphasis(em: ElementRef) -> bool {
    em.select(&selector("code")).next().is_some()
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
}
