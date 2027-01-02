// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dennis Walter Godowsky
//! Search that forgives typing mistakes, and the one-click filters.
//! Locked notes are never found, except by color or reminder: what their card shows anyway.

use crate::store::Entry;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Filter {
    pub text: String,
    pub reminders: bool,
    pub lists: bool,
    pub photos: bool,
    pub links: bool,
    pub color: String,
    pub label: String,
}

impl Filter {
    pub fn active(&self) -> bool {
        *self != Filter::default()
    }

    /// Lower is better. None: doesn't match.
    pub fn score(&self, e: &Entry) -> Option<u32> {
        if (self.reminders && e.reminder().is_none())
            || (!self.color.is_empty() && e.color() != self.color)
        {
            return None;
        }
        let words = words(&self.text);
        let Some(n) = &e.note else {
            let inside = self.lists
                || self.photos
                || self.links
                || !self.label.is_empty()
                || !words.is_empty();
            return (!inside).then_some(0);
        };
        let body = n.plain();
        if (self.lists && !n.has_list())
            || (self.photos && n.photos.is_empty())
            || (self.links
                && !(body.contains("https://")
                    || body.contains("http://")
                    || body.contains("www.")))
            || (!self.label.is_empty() && !n.labels.contains(&self.label))
        {
            return None;
        }
        let title = crate::find::words(&format!("{} {}", n.title, n.labels.join(" ")));
        let body = crate::find::words(&body);
        let mut total = 0;
        for q in &words {
            let best = |hay: &[String]| hay.iter().filter_map(|w| close(q, w)).min();
            total += match (best(&title), best(&body)) {
                (Some(t), Some(b)) => t.min(b + 1),
                (Some(t), None) => t,
                (None, Some(b)) => b + 1,
                (None, None) => return None,
            };
        }
        Some(total)
    }
}

fn plain(c: char) -> char {
    match c {
        'à'..='å' => 'a',
        'ç' => 'c',
        'è'..='ë' => 'e',
        'ì'..='ï' => 'i',
        'ñ' => 'n',
        'ò'..='ö' | 'ø' => 'o',
        'ù'..='ü' => 'u',
        'ý' | 'ÿ' => 'y',
        c => c,
    }
}

fn words(s: &str) -> Vec<String> {
    s.to_lowercase()
        .chars()
        .map(plain)
        .collect::<String>()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(String::from)
        .collect()
}

/// 0 the same word, 1 starts with it, 2 contains it, 4 and up: typing mistakes.
fn close(q: &str, w: &str) -> Option<u32> {
    if w == q {
        return Some(0);
    }
    if w.starts_with(q) {
        return Some(1);
    }
    if q.len() > 1 && w.contains(q) {
        return Some(2);
    }
    let q: Vec<char> = q.chars().collect();
    let w: Vec<char> = w.chars().collect();
    let allowed = match q.len() {
        0..=3 => return None,
        4..=7 => 1,
        _ => 2,
    };
    // Also against the start of a longer word, because people search while still typing.
    let short = &w[..w.len().min(q.len())];
    let d = distance(&q, &w).min(distance(&q, short) + 1);
    (d <= allowed).then_some(3 + d as u32)
}

/// Edits between two words, a swap of neighbours counting as one.
fn distance(a: &[char], b: &[char]) -> usize {
    if a.len().abs_diff(b.len()) > 2 {
        return 99;
    }
    let mut d = vec![vec![0usize; b.len() + 1]; a.len() + 1];
    for (i, row) in d.iter_mut().enumerate() {
        row[0] = i;
    }
    for j in 0..=b.len() {
        d[0][j] = j;
    }
    for i in 1..=a.len() {
        for j in 1..=b.len() {
            let change = usize::from(a[i - 1] != b[j - 1]);
            d[i][j] = (d[i - 1][j] + 1)
                .min(d[i][j - 1] + 1)
                .min(d[i - 1][j - 1] + change);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                d[i][j] = d[i][j].min(d[i - 2][j - 2] + 1);
            }
        }
    }
    d[a.len()][b.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forgives_typing() {
        assert_eq!(close("milk", "milk"), Some(0));
        assert_eq!(close("groc", "groceries"), Some(1));
        assert!(close("grocreies", "groceries").is_some());
        assert!(close("recipie", "recipe").is_some());
        assert!(close("milk", "silver").is_none());
        assert!(close("cat", "car").is_none(), "short words must be right");
        assert!(words("Crème brûlée").contains(&"creme".to_string()));
    }
}
