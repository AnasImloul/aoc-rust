pub struct Equation<'a> {
    pub terms: Vec<(&'a str, i64)>,
    pub rhs: (i64, i64),
}

fn coords(s: &str) -> (i64, i64) {
    let (x, y) = s
        .split_once(',')
        .unwrap_or_else(|| panic!("bad coordinates: {s:?}"));
    let num = |t: &str| {
        t.parse()
            .unwrap_or_else(|e| panic!("bad number {t:?}: {e}"))
    };
    (num(x), num(y))
}

fn parse_line(line: &str) -> Equation<'_> {
    let words: Vec<&str> = line.split_whitespace().collect();

    match words[..] {
        [name, "is", "at", pos] => Equation {
            terms: vec![(name, 1)],
            rhs: coords(pos),
        },
        [name, "is", offset, "from", reference] => Equation {
            terms: vec![(name, 1), (reference, -1)],
            rhs: coords(offset),
        },
        // 2 * name - first - second = 0
        [name, "is", "between", first, "and", second] => Equation {
            terms: vec![(name, 2), (first, -1), (second, -1)],
            rhs: (0, 0),
        },
        _ => panic!("unrecognized instruction: {line:?}"),
    }
}

pub fn parse_equations(input: &str) -> Vec<Equation<'_>> {
    input
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(parse_line)
        .collect()
}
