// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dennis Walter Godowsky
//! `phosphor-notes --selftest`: a whole life of a few notes in a throwaway
//! folder. Needs no window and no network (CI runs it with the network removed).

use crate::find::Filter;
use crate::lock::{self, secret};
use crate::note::{Block, Item, Note};
use crate::odt;
use crate::remind::Reminder;
use crate::store::{random, Place, Store};
use gtk::glib::DateTime;
use std::fs;
use std::path::Path;
use std::sync::atomic::Ordering;

pub fn run() -> i32 {
    let dir = std::env::temp_dir().join(format!("phosphor-notes-selftest-{}", random(6)));
    lock::WORK.store(10, Ordering::Relaxed);
    let r = all(&dir);
    let _ = fs::remove_dir_all(&dir);
    lock::WORK.store(0, Ordering::Relaxed);
    match r {
        Ok(n) => {
            println!("phosphor-notes {}: {n} checks passed", crate::VERSION);
            0
        }
        Err(e) => {
            eprintln!("FAILED: {e}");
            1
        }
    }
}

/// Is this text anywhere in the folder, in a file's name or content?
fn leaked(dir: &Path, what: &str) -> bool {
    fs::read_dir(dir).into_iter().flatten().flatten().any(|f| {
        let p = f.path();
        f.file_name().to_string_lossy().contains(what)
            || if p.is_dir() {
                leaked(&p, what)
            } else {
                fs::read(&p).is_ok_and(|d| d.windows(what.len()).any(|w| w == what.as_bytes()))
            }
    })
}

pub fn all(dir: &Path) -> Result<usize, String> {
    let mut n = 0;
    let mut check = |ok: bool, what: &str| {
        n += 1;
        if ok {
            Ok(())
        } else {
            Err(what.to_string())
        }
    };
    let mut s = Store::open(dir)?;

    // Writing, naming and finding
    let mut a = Note::new_list();
    a.title = "Grocery: list/1".into();
    a.blocks = vec![Block::List(vec![
        Item {
            text: "Oat milk".into(),
            done: false,
        },
        Item {
            text: "Eggs".into(),
            done: true,
        },
    ])];
    a.labels = vec!["Home".into()];
    let a = s.create(a)?;
    check(a == "Grocery list 1.md", "a title becomes a safe file name")?;
    let text = fs::read_to_string(dir.join(&a)).map_err(|e| e.to_string())?;
    check(
        text.contains("- [ ] Oat milk\n- [x] Eggs"),
        "a list is ordinary Markdown",
    )?;
    let twin = s.create(Note {
        title: "Grocery: list/1".into(),
        ..Note::new()
    })?;
    check(
        twin == "Grocery list 1 (2).md",
        "two notes with one title get two files",
    )?;
    let hits = |s: &Store, f: Filter| s.notes.iter().filter(|e| f.score(e).is_some()).count();
    check(
        hits(
            &s,
            Filter {
                text: "oat mlik".into(),
                ..Default::default()
            },
        ) == 1,
        "search forgives a typo",
    )?;
    check(
        hits(
            &s,
            Filter {
                lists: true,
                ..Default::default()
            },
        ) == 1,
        "the list filter",
    )?;
    let mut n2 = s.get(&twin).unwrap().note.clone().unwrap();
    n2.title = "Car".into();
    let twin = s.save(&twin, n2)?;
    check(
        twin == "Car.md" && !dir.join("Grocery list 1 (2).md").exists(),
        "the file follows the title",
    )?;

    // Your own order, archive, trash
    fs::write(dir.join("Copied in.md"), "by hand\n").map_err(|e| e.to_string())?;
    s.reload(&[]);
    let top = s.create(Note {
        title: "Newest".into(),
        ..Note::new()
    })?;
    check(
        s.sorted(Place::Board, "own")[0].file == top,
        "a new note goes on top",
    )?;
    s.shred(&top)?;
    s.shred("Copied in.md")?;
    s.move_before(&a, Some(&twin));
    check(s.sorted(Place::Board, "own")[0].file == a, "your own order")?;
    s.put(&twin, Place::Archive)?;
    check(dir.join("Archive/Car.md").exists(), "archive is a folder")?;
    s.put(&twin, Place::Trash)?;
    check(s.empty_old_trash() == 0, "Trash keeps a note at first")?;
    s.notes
        .iter_mut()
        .find(|e| e.file == twin)
        .unwrap()
        .meta
        .trashed = "2020-01-01T00:00:00".into();
    check(
        s.empty_old_trash() == 1 && !dir.join("Trash/Car.md").exists(),
        "Trash empties after 7 days",
    )?;

    // A change made by another program while the note was open here
    let path = dir.join(&a);
    fs::write(&path, "# Grocery: list/1\nchanged elsewhere\n").map_err(|e| e.to_string())?;
    let mine = s.get(&a).unwrap().note.clone().unwrap();
    s.save(&a, mine)?;
    s.reload(&[]);
    check(
        s.notes.iter().any(|e| {
            e.note
                .as_ref()
                .is_some_and(|n| n.plain().contains("changed elsewhere"))
        }),
        "both versions are kept",
    )?;

    // Locking, with a photo
    let png = dir.join("in.png");
    let pixel: &[u8] = b"\x89PNG\r\n\x1a\nSECRETPIXELS";
    fs::write(&png, pixel).map_err(|e| e.to_string())?;
    let v = s.create(Note {
        title: "Safe".into(),
        color: "blue".into(),
        blocks: vec![Block::Text("behind the clock".into())],
        ..Note::new()
    })?;
    let mut note = s.get(&v).unwrap().note.clone().unwrap();
    note.photos.push(s.add_photo(&v, &png)?);
    let v = s.save(&v, note)?;
    fs::remove_file(&png).map_err(|e| e.to_string())?;
    let pin = secret("482913");
    let note = s.to_lock(&v)?;
    let sealed = lock::seal(note.write().as_bytes(), &pin)?;
    let v = s.lock(&v, note, pin.clone(), &sealed, true)?;
    s.relock(&v);
    for w in ["Safe", "behind", "SECRETPIXELS"] {
        check(!leaked(dir, w), "nothing readable is left of a locked note")?;
    }
    let e = s.get(&v).unwrap();
    check(
        e.note.is_none() && e.color() == "blue",
        "a locked card shows only its color",
    )?;
    check(
        hits(
            &s,
            Filter {
                text: "clock".into(),
                ..Default::default()
            },
        ) == 0,
        "search skips locked notes",
    )?;
    let mut s = Store::open(dir)?;
    let data =
        fs::read(s.path(s.get(&v).ok_or("the locked note is gone")?)).map_err(|e| e.to_string())?;
    check(
        lock::open(&data, &secret("482914"))?.is_none(),
        "a wrong PIN opens nothing",
    )?;
    let open = lock::open(&data, &pin)?.ok_or("the right PIN didn't open it")?;
    s.unlocked(&v, &open, pin.clone())?;
    let e = s.get(&v).unwrap().clone();
    let photo = e.note.as_ref().unwrap().photos[0].clone();
    check(
        s.photo(&e, &photo)? == pixel,
        "the photo opens with the note",
    )?;
    let v = s.remove_lock(&v)?;
    check(
        v == "Safe.md" && fs::read(s.attachment(&photo)).is_ok_and(|d| d == pixel),
        "taking the lock off brings it all back",
    )?;
    s.shred(&v)?;
    check(
        !leaked(dir, "behind") && !leaked(dir, "SECRETPIXELS"),
        "Shred takes the photo too",
    )?;

    // Reminders
    let soon = DateTime::now_local()
        .and_then(|d| d.add_minutes(-1))
        .and_then(|d| d.format("%FT%H:%M"))
        .map_err(|e| e.to_string())?;
    s.create(Note {
        title: "Call Ron".into(),
        reminder: Reminder::read(&soon),
        ..Note::new()
    })?;
    let now = DateTime::now_local().map_err(|e| e.to_string())?;
    check(s.ring(&now).len() == 1, "a due reminder rings")?;
    check(
        s.ring(&now).is_empty() && Store::open(dir)?.ring(&now).is_empty(),
        "and only once",
    )?;

    // The index is only a convenience
    fs::remove_file(dir.join(".phosphor-notes/index.json")).map_err(|e| e.to_string())?;
    let count = s.notes.len();
    check(
        Store::open(dir)?.notes.len() == count,
        "deleting the index loses no note",
    )?;

    let doc = odt::write(
        &Note {
            title: "A & B".into(),
            ..Note::new()
        },
        &[],
    );
    check(
        doc.starts_with(b"PK\x03\x04")
            && doc[30..38] == *b"mimetype"
            && doc.windows(9).any(|w| w == b"A &amp; B"),
        "the document",
    )?;
    Ok(n)
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_whole_life() {
        let d = tempfile::tempdir().unwrap();
        crate::lock::WORK.store(4, std::sync::atomic::Ordering::Relaxed);
        super::all(d.path()).unwrap();
    }
}
