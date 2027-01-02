// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dennis Walter Godowsky
//! One note and its file format (docs/FORMAT.md): a short header, then Markdown.

use crate::remind::Reminder;
use crate::rich;

pub const COLORS: [&str; 10] = [
    "red", "orange", "yellow", "green", "teal", "blue", "purple", "pink", "brown", "gray",
];

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Item {
    pub text: String,
    pub done: bool,
}

/// A note's body in the order it was written, so text around a list stays where it is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Block {
    Text(String),
    List(Vec<Item>),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Note {
    pub title: String,
    pub blocks: Vec<Block>,
    pub photos: Vec<String>,
    pub color: String,
    pub labels: Vec<String>,
    pub pinned: bool,
    pub reminder: Option<Reminder>,
    pub created: String,
    pub changed: String,
    /// Only in locked notes: the key its photos are encrypted with.
    pub photo_key: String,
    /// Header lines this version doesn't know. Kept, so nothing is lost.
    pub extra: Vec<String>,
}

pub fn now() -> String {
    gtk::glib::DateTime::now_local()
        .and_then(|d| d.format("%Y-%m-%dT%H:%M:%S"))
        .map(Into::into)
        .unwrap_or_default()
}

/// Labels live in a comma-separated list, so a few characters can't be in them.
pub fn clean_label(s: &str) -> String {
    let s: String = s
        .chars()
        .filter(|c| !matches!(c, ',' | '[' | ']' | '\n' | '\r'))
        .collect();
    s.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(40)
        .collect()
}

fn item(line: &str) -> Option<Item> {
    let rest = line.strip_prefix("- [")?;
    let done = match rest.chars().next()? {
        ' ' => false,
        'x' | 'X' => true,
        _ => return None,
    };
    let rest = rest[1..].strip_prefix(']')?;
    if rest.is_empty() {
        return Some(Item {
            text: String::new(),
            done,
        });
    }
    Some(Item {
        text: rest.strip_prefix(' ')?.to_string(),
        done,
    })
}

fn photo(line: &str) -> Option<String> {
    let name = line
        .strip_prefix("![photo](attachments/")?
        .strip_suffix(')')?;
    // A name from a file someone else wrote must never point outside the folder.
    let safe = !name.is_empty()
        && !name.starts_with('.')
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-');
    safe.then(|| name.to_string())
}

impl Note {
    pub fn new() -> Note {
        let t = now();
        Note {
            created: t.clone(),
            changed: t,
            blocks: vec![Block::Text(String::new())],
            ..Default::default()
        }
    }

    pub fn new_list() -> Note {
        Note {
            blocks: vec![Block::List(vec![Item::default()])],
            ..Note::new()
        }
    }

    pub fn is_empty(&self) -> bool {
        self.title.trim().is_empty() && self.photos.is_empty() && self.plain().trim().is_empty()
    }

    pub fn has_list(&self) -> bool {
        self.blocks.iter().any(|b| matches!(b, Block::List(_)))
    }

    /// The words of the body, without formatting marks or check boxes.
    pub fn plain(&self) -> String {
        let mut out = vec![];
        for b in &self.blocks {
            match b {
                Block::Text(t) => out.push(rich::plain(t)),
                Block::List(l) => out.extend(l.iter().map(|i| i.text.clone())),
            }
        }
        out.join("\n")
    }

    pub fn heading(&self) -> String {
        if !self.title.trim().is_empty() {
            return self.title.trim().to_string();
        }
        self.plain()
            .lines()
            .map(str::trim)
            .find(|l| !l.is_empty())
            .map(|l| l.chars().take(60).collect())
            .unwrap_or_else(|| "Untitled note".into())
    }

    /// Text and lists merged where they touch, and no block missing: what the editor needs.
    pub fn tidy(&mut self) {
        let mut out: Vec<Block> = vec![];
        for b in std::mem::take(&mut self.blocks) {
            match (out.last_mut(), b) {
                (Some(Block::Text(a)), Block::Text(b)) => {
                    a.push('\n');
                    a.push_str(&b);
                }
                (Some(Block::List(a)), Block::List(b)) => a.extend(b),
                (_, b) => out.push(b),
            }
        }
        out.retain(|b| !matches!(b, Block::List(l) if l.is_empty()));
        if out.is_empty() {
            out.push(Block::Text(String::new()));
        }
        self.blocks = out;
    }

    /// Every line of text becomes an item, or every item a line of text.
    pub fn toggle_list(&mut self) {
        let to_text = self.has_list();
        let mut out = vec![];
        for b in std::mem::take(&mut self.blocks) {
            out.push(match b {
                Block::List(l) if to_text => {
                    let mut lines = vec![];
                    for i in l {
                        let mut line = rich::Line::default();
                        i.text
                            .chars()
                            .for_each(|c| line.push(c, Default::default()));
                        lines.push(line);
                    }
                    Block::Text(rich::write(&lines))
                }
                Block::Text(t) if !to_text => {
                    let items: Vec<Item> = rich::plain(&t)
                        .lines()
                        .filter(|l| !l.trim().is_empty())
                        .map(|l| Item {
                            text: l.trim().into(),
                            done: false,
                        })
                        .collect();
                    Block::List(if items.is_empty() {
                        vec![Item::default()]
                    } else {
                        items
                    })
                }
                other => other,
            });
        }
        self.blocks = out;
        self.tidy();
    }

    pub fn write(&self) -> String {
        let mut h = vec!["---".to_string()];
        if !self.color.is_empty() {
            h.push(format!("color: {}", self.color));
        }
        if !self.labels.is_empty() {
            h.push(format!("labels: [{}]", self.labels.join(", ")));
        }
        if self.pinned {
            h.push("pinned: true".into());
        }
        if let Some(r) = &self.reminder {
            h.push(format!("reminder: {}", r.write()));
        }
        h.push(format!("created: {}", self.created));
        h.push(format!("changed: {}", self.changed));
        if self.title.trim().is_empty() {
            h.push("title: none".into());
        }
        if !self.photo_key.is_empty() {
            h.push(format!("photo-key: {}", self.photo_key));
        }
        h.extend(self.extra.iter().cloned());
        h.push("---".into());
        let mut body = vec![];
        if !self.title.trim().is_empty() {
            body.push(format!(
                "# {}",
                self.title.replace(['\n', '\r'], " ").trim()
            ));
            body.push(String::new());
        }
        for b in &self.blocks {
            match b {
                Block::Text(t) => body.push(t.clone()),
                Block::List(l) => body.extend(l.iter().map(|i| {
                    let text = i.text.replace(['\n', '\r'], " ");
                    format!("- [{}] {}", if i.done { 'x' } else { ' ' }, text)
                })),
            }
        }
        body.extend(
            self.photos
                .iter()
                .map(|p| format!("![photo](attachments/{p})")),
        );
        format!("{}\n{}\n", h.join("\n"), body.join("\n"))
    }

    pub fn read(text: &str) -> Note {
        let text = text.trim_start_matches('\u{feff}').replace("\r\n", "\n");
        let mut n = Note::default();
        let mut untitled = false;
        let mut body = text.as_str();
        if let Some((head, rest)) = text.strip_prefix("---\n").and_then(|t| {
            t.split_once("\n---\n")
                .or_else(|| t.strip_suffix("\n---").map(|h| (h, "")))
        }) {
            let keyed = |l: &str| {
                l.split_once(':').is_some_and(|(k, _)| {
                    !k.is_empty()
                        && k.chars()
                            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
                })
            };
            // A hand-written file may start with a plain horizontal line; that isn't a header.
            if head
                .lines()
                .find(|l| !l.trim().is_empty())
                .is_some_and(keyed)
            {
                body = rest;
                for l in head.lines().filter(|l| !l.trim().is_empty()) {
                    let (k, v) = l.split_once(':').unwrap_or((l, ""));
                    let v = v.trim();
                    match k {
                        "color" if COLORS.contains(&v) => n.color = v.into(),
                        "labels" => {
                            for x in v
                                .trim_matches(['[', ']'])
                                .split(',')
                                .map(clean_label)
                                .filter(|x| !x.is_empty())
                            {
                                if !n.labels.contains(&x) {
                                    n.labels.push(x);
                                }
                            }
                        }
                        "pinned" => n.pinned = v == "true",
                        "reminder" if Reminder::read(v).is_some() => n.reminder = Reminder::read(v),
                        "created" => n.created = v.into(),
                        "changed" => n.changed = v.into(),
                        "photo-key" => n.photo_key = v.into(),
                        "title" if v == "none" => untitled = true,
                        _ => n.extra.push(l.into()),
                    }
                }
            }
        }
        let body = body.strip_suffix('\n').unwrap_or(body);
        let mut lines: Vec<&str> = body.split('\n').collect();
        if !untitled && lines[0].starts_with("# ") {
            n.title = lines.remove(0)[2..].trim().into();
            if lines.first() == Some(&"") {
                lines.remove(0);
            }
        }
        while let Some(p) = lines.last().and_then(|l| photo(l)) {
            n.photos.insert(0, p);
            lines.pop();
        }
        let mut text: Option<String> = None;
        for l in lines {
            match item(l) {
                Some(i) => {
                    n.blocks.extend(text.take().map(Block::Text));
                    match n.blocks.last_mut() {
                        Some(Block::List(list)) => list.push(i),
                        _ => n.blocks.push(Block::List(vec![i])),
                    }
                }
                None => match &mut text {
                    Some(t) => {
                        t.push('\n');
                        t.push_str(l);
                    }
                    None => text = Some(l.into()),
                },
            }
        }
        n.blocks.extend(text.map(Block::Text));
        n.tidy();
        n
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_full_note_comes_back_the_same() {
        let mut n = Note::new();
        n.title = "Grocery list".into();
        n.color = "yellow".into();
        n.labels = vec!["Home".into(), "Weekly shop".into()];
        n.pinned = true;
        n.reminder = Reminder::read("2026-12-26T09:00 weekly");
        n.extra = vec!["mood: sunny".into()];
        n.photos = vec!["a1b2.jpg".into()];
        n.blocks = vec![
            Block::Text("For **Sunday**\n".into()),
            Block::List(vec![
                Item {
                    text: "Milk".into(),
                    done: true,
                },
                Item {
                    text: "- [x] not a box".into(),
                    done: false,
                },
                Item::default(),
            ]),
            Block::Text("\nAsk about the ham".into()),
        ];
        assert_eq!(Note::read(&n.write()), n);
        n.title.clear();
        n.blocks = vec![Block::Text("# A heading, not the title".into())];
        assert_eq!(Note::read(&n.write()), n);
        assert_eq!(
            Note::read(&Note::new_list().write()).blocks,
            Note::new_list().blocks
        );
    }

    #[test]
    fn hand_written_files_open() {
        let n = Note::read("# Trip\nPack:\n- [ ] Tent\n- [X] Stove\n\nDone.\n");
        assert_eq!(n.title, "Trip");
        assert_eq!(n.blocks.len(), 3);
        assert_eq!(
            Note::read("---\nJust a line above\n---\nx").blocks,
            vec![Block::Text("---\nJust a line above\n---\nx".into())]
        );
        assert_eq!(Note::read("").blocks, vec![Block::Text(String::new())]);
    }

    #[test]
    fn a_photo_can_not_point_outside_the_folder() {
        for bad in ["../../.ssh/id_rsa", ".hidden", "/etc/passwd", ""] {
            assert!(Note::read(&format!("x\n![photo](attachments/{bad})"))
                .photos
                .is_empty());
        }
    }

    #[test]
    fn text_to_list_and_back() {
        let mut n = Note {
            blocks: vec![Block::Text("Milk\n\n2 * eggs\n**Bread**".into())],
            ..Note::new()
        };
        n.toggle_list();
        assert_eq!(n.plain(), "Milk\n2 * eggs\nBread");
        assert!(n.has_list());
        n.toggle_list();
        assert_eq!(n.blocks, vec![Block::Text("Milk\n2 * eggs\nBread".into())]);
    }
}
