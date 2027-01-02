// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dennis Walter Godowsky
//! Formatted text and the small part of Markdown it is saved as (DECISIONS D19):
//! `# ` and `## ` headings, `**bold**`, `_italic_` and `<u>underline</u>`.
//! Anything else in a file someone wrote by hand is shown and kept as it is.

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Style {
    pub bold: bool,
    pub italic: bool,
    pub under: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Line {
    /// 0 = normal text, 1 = Heading 1, 2 = Heading 2.
    pub heading: u8,
    pub runs: Vec<(String, Style)>,
}

impl Line {
    pub fn plain(&self) -> String {
        self.runs.iter().map(|r| r.0.as_str()).collect()
    }

    pub fn push(&mut self, ch: char, st: Style) {
        match self.runs.last_mut() {
            Some((s, last)) if *last == st => s.push(ch),
            _ => self.runs.push((ch.to_string(), st)),
        }
    }
}

pub fn parse(text: &str) -> Vec<Line> {
    text.split('\n').map(parse_line).collect()
}

pub fn write(lines: &[Line]) -> String {
    lines.iter().map(write_line).collect::<Vec<_>>().join("\n")
}

/// The text without any formatting marks: for previews and search.
pub fn plain(text: &str) -> String {
    parse(text)
        .iter()
        .map(Line::plain)
        .collect::<Vec<_>>()
        .join("\n")
}

fn starts(c: &[char], i: usize, what: &str) -> bool {
    let mut n = i;
    for w in what.chars() {
        if c.get(n) != Some(&w) {
            return false;
        }
        n += 1;
    }
    true
}

fn wordy(c: Option<&char>) -> bool {
    c.is_some_and(|c| c.is_alphanumeric())
}
fn solid(c: Option<&char>) -> bool {
    c.is_some_and(|c| !c.is_whitespace())
}
fn before(c: &[char], i: usize) -> Option<&char> {
    i.checked_sub(1).and_then(|p| c.get(p))
}

/// A backslash hides these; anywhere else a backslash is just a backslash.
fn escapes(c: Option<&char>) -> bool {
    matches!(c, Some('*' | '_' | '<' | '\\' | '#' | '-' | '!'))
}

fn closes(c: &[char], from: usize, mark: &str) -> bool {
    let mut i = from;
    while i < c.len() {
        if c[i] == '\\' && escapes(c.get(i + 1)) {
            i += 2;
        } else if i > from && starts(c, i, mark) && can_close(c, i, mark) {
            return true;
        } else {
            i += 1;
        }
    }
    false
}

fn can_open(c: &[char], i: usize, mark: &str) -> bool {
    match mark {
        "**" => solid(c.get(i + 2)),
        "*" => solid(c.get(i + 1)) && c.get(i + 1) != Some(&'*'),
        "_" => solid(c.get(i + 1)) && c.get(i + 1) != Some(&'_') && !wordy(before(c, i)),
        _ => true,
    }
}

fn can_close(c: &[char], i: usize, mark: &str) -> bool {
    match mark {
        "**" => solid(before(c, i)),
        "*" => solid(before(c, i)) && c.get(i + 1) != Some(&'*') && before(c, i) != Some(&'*'),
        "_" => solid(before(c, i)) && !wordy(c.get(i + 1)),
        _ => true,
    }
}

fn parse_line(raw: &str) -> Line {
    let (heading, rest) = match raw {
        r if r.starts_with("# ") => (1, &r[2..]),
        r if r.starts_with("## ") => (2, &r[3..]),
        r => (0, r),
    };
    let c: Vec<char> = rest.chars().collect();
    let mut line = Line {
        heading,
        runs: vec![],
    };
    let mut st = Style::default();
    let mut italic_mark = "";
    let mut i = 0;
    while i < c.len() {
        if c[i] == '\\' && escapes(c.get(i + 1)) {
            line.push(c[i + 1], st);
            i += 2;
            continue;
        }
        if starts(&c, i, "**") {
            if !st.bold && can_open(&c, i, "**") && closes(&c, i + 2, "**") {
                st.bold = true;
                i += 2;
                continue;
            } else if st.bold && can_close(&c, i, "**") {
                st.bold = false;
                i += 2;
                continue;
            }
        }
        let mut hit = false;
        for (open, close) in [("<i>", "</i>"), ("_", "_"), ("*", "*")] {
            if st.italic {
                if italic_mark == close && starts(&c, i, close) && can_close(&c, i, close) {
                    st.italic = false;
                    i += close.len();
                    hit = true;
                    break;
                }
            } else if starts(&c, i, open)
                && can_open(&c, i, open)
                && closes(&c, i + open.len(), close)
            {
                st.italic = true;
                italic_mark = close;
                i += open.len();
                hit = true;
                break;
            }
        }
        if hit {
            continue;
        }
        if !st.under && starts(&c, i, "<u>") && closes(&c, i + 3, "</u>") {
            st.under = true;
            i += 3;
            continue;
        }
        if st.under && starts(&c, i, "</u>") {
            st.under = false;
            i += 4;
            continue;
        }
        line.push(c[i], st);
        i += 1;
    }
    line
}

fn write_line(line: &Line) -> String {
    // One style per character; spaces at the edge of a run lose bold and italic,
    // because Markdown doesn't allow "** like this**".
    let mut c: Vec<(char, Style)> = line
        .runs
        .iter()
        .flat_map(|(s, st)| s.chars().map(move |ch| (ch, *st)))
        .collect();
    for pass in 0..2 {
        let on = |s: &Style| if pass == 0 { s.bold } else { s.italic };
        let mut i = 0;
        while i < c.len() {
            if !on(&c[i].1) {
                i += 1;
                continue;
            }
            let mut j = i;
            // A run ends where an outer mark changes, because the inner one is closed there too.
            let same = |a: &Style, b: &Style| a.under == b.under && (pass == 0 || a.bold == b.bold);
            while j < c.len() && on(&c[j].1) && same(&c[i].1, &c[j].1) {
                j += 1;
            }
            let off = |x: &mut (char, Style)| {
                if pass == 0 {
                    x.1.bold = false
                } else {
                    x.1.italic = false
                }
            };
            let (mut a, mut b) = (i, j);
            while a < b && c[a].0.is_whitespace() {
                off(&mut c[a]);
                a += 1;
            }
            while b > a && c[b - 1].0.is_whitespace() {
                off(&mut c[b - 1]);
                b -= 1;
            }
            i = j;
        }
    }
    let mut out = String::from(match line.heading {
        1 => "# ",
        2 => "## ",
        _ => "",
    });
    let chars: Vec<char> = c.iter().map(|x| x.0).collect();
    let mut now = Style::default();
    // Order of opening: underline, bold, italic. Closing is the reverse, so nothing overlaps.
    // <i> rather than _ or *, whenever the run touches a letter or another mark.
    let mut italic = "_";
    for i in 0..=c.len() {
        let want = c.get(i).map(|x| x.1).unwrap_or_default();
        if want != now {
            let keep_u = now.under && want.under;
            let keep_b = keep_u == now.under && now.bold && want.bold;
            if now.italic {
                out.push_str(if italic == "_" { "_" } else { "</i>" });
            }
            if now.bold && !keep_b {
                out.push_str("**");
            }
            if now.under && !keep_u {
                out.push_str("</u>");
            }
            if want.under && !keep_u {
                out.push_str("<u>");
            }
            if want.bold && !keep_b {
                out.push_str("**");
            }
            if want.italic {
                let mut end = i;
                while end < c.len() && c[end].1 == want {
                    end += 1;
                }
                let edge = |k: Option<&char>| k.is_none() || k.is_some_and(|k| k.is_whitespace());
                let simple = edge(before(&chars, i))
                    && edge(chars.get(end))
                    && !chars[i..end].contains(&'_')
                    && !chars[i..end].contains(&'*');
                italic = if simple { "_" } else { "<i>" };
                out.push_str(italic);
            }
            now = want;
        }
        let Some(&ch) = chars.get(i) else { break };
        let (prev, next) = (before(&chars, i), chars.get(i + 1));
        let loose = |k: Option<&char>| k.is_none_or(|k| k.is_whitespace());
        let hide = match ch {
            '*' => {
                let left = (0..i).rev().find(|k| chars[*k] != '*');
                let right = (i..chars.len()).find(|k| chars[*k] != '*');
                let alone = c[left.unwrap_or(0)..right.map_or(c.len(), |k| k + 1)]
                    .iter()
                    .all(|x| x.1 == Style::default());
                !(alone && loose(left.map(|k| &chars[k])) && loose(right.map(|k| &chars[k])))
            }
            '_' => !(wordy(prev) && wordy(next) && c[i - 1].1 == c[i].1 && c[i + 1].1 == c[i].1),
            '<' => ["<u>", "</u>", "<i>", "</i>"]
                .iter()
                .any(|t| starts(&chars, i, t)),
            '\\' => escapes(next) || next.is_none() || c.get(i + 1).is_some_and(|n| n.1 != c[i].1),
            // A line that would otherwise read as a heading, a list item, a picture or the file's header.
            '#' => {
                i == 0 && line.heading == 0 && (starts(&chars, 0, "# ") || starts(&chars, 0, "## "))
            }
            '-' => {
                i == 0
                    && line.heading == 0
                    && (starts(&chars, 0, "- [") || starts(&chars, 0, "---"))
            }
            '!' => i == 0 && line.heading == 0 && starts(&chars, 0, "!["),
            _ => false,
        };
        if hide {
            out.push('\\');
        }
        out.push(ch);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn joined(l: &Line) -> Vec<(char, Style)> {
        l.runs
            .iter()
            .flat_map(|(s, st)| s.chars().map(move |c| (c, *st)))
            .collect()
    }

    #[test]
    fn reads_ordinary_markdown() {
        let l = &parse("Get **two** eggs, _fresh_, and *milk* <u>today</u>")[0];
        assert_eq!(l.plain(), "Get two eggs, fresh, and milk today");
        assert!(l.runs.iter().any(|r| r.0 == "two" && r.1.bold));
        assert!(l.runs.iter().any(|r| r.0 == "fresh" && r.1.italic));
        assert!(l.runs.iter().any(|r| r.0 == "milk" && r.1.italic));
        assert!(l.runs.iter().any(|r| r.0 == "today" && r.1.under));
        assert_eq!(parse("## Shopping")[0].heading, 2);
    }

    #[test]
    fn leaves_other_text_alone() {
        for s in [
            "2 * 3 = 6",
            "snake_case_name",
            "C:\\Users\\me",
            "a < b",
            "[link](https://x.y)",
            "`code`",
            "#nospace",
            "5 ** 2",
            "100% \\o/",
        ] {
            assert_eq!(parse(s)[0].plain(), s);
            assert_eq!(write(&parse(s)), s, "{s} was rewritten");
        }
    }

    /// Whatever someone types and formats comes back exactly the same.
    #[test]
    fn round_trip() {
        let letters: Vec<char> = "ab *_<\\#-!ui/> [x]é".chars().collect();
        let mut seed = 7u64;
        let mut roll = move |n: usize| {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (seed >> 33) as usize % n
        };
        for _ in 0..400_000 {
            let mut l = Line {
                heading: [0, 0, 0, 1, 2][roll(5)],
                runs: vec![],
            };
            let mut st = Style::default();
            for _ in 0..roll(12) {
                if roll(3) == 0 {
                    st = Style {
                        bold: roll(2) == 0,
                        italic: roll(2) == 0,
                        under: roll(2) == 0,
                    };
                }
                l.push(letters[roll(letters.len())], st);
            }
            let text = write_line(&l);
            let back = parse_line(&text);
            assert_eq!(back.plain(), l.plain(), "text changed: {text:?}");
            assert_eq!(back.heading, l.heading, "{text:?}");
            // Spaces may lose bold and italic at the edge of a run; nothing else may change.
            for (a, b) in joined(&l).iter().zip(joined(&back)) {
                if !a.0.is_whitespace() {
                    assert_eq!(a.1, b.1, "style changed: {text:?}");
                }
            }
            assert_eq!(write_line(&back), text, "not stable");
        }
    }
}
