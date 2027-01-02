// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dennis Walter Godowsky
//! The notes folder (DECISIONS D13, D14): one file per note, Archive/ and
//! Trash/ beside them, attachments/ for photos, and a small index with what
//! can't be in the notes themselves. Deleting the index loses only your own
//! order, the colors shown on locked cards and which reminders already rang.

use crate::lock::{self, Secret};
use crate::note::{now, Note};
use crate::remind::Reminder;
use gtk::glib::{self, DateTime};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::io::{self, Seek, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

pub const TRASH_DAYS: i64 = 7;
pub const MAX_LABELS: usize = 50;
const LOCKED: &str = ".md.age";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Place {
    Board,
    Archive,
    Trash,
}

impl Place {
    fn folder(self) -> &'static str {
        ["", "Archive", "Trash"][self as usize]
    }
}

/// What the index remembers about one file.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Meta {
    pub trashed: String,
    pub rang: String,
    // Only for locked notes, so the board can show the card without the PIN.
    pub color: String,
    pub pinned: bool,
    pub reminder: String,
    /// The note uses the shared Phosphor Notes PIN.
    pub shared: bool,
    pub created: String,
    pub changed: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
struct Index {
    order: Vec<String>,
    notes: HashMap<String, Meta>,
}

#[derive(Clone, Debug)]
pub struct Entry {
    pub file: String,
    pub place: Place,
    pub locked: bool,
    /// None: locked, and nobody typed the PIN.
    pub note: Option<Note>,
    pub secret: Option<Secret>,
    pub meta: Meta,
    seen: Option<SystemTime>,
}

impl Entry {
    pub fn color(&self) -> &str {
        self.note.as_ref().map_or(&self.meta.color, |n| &n.color)
    }
    pub fn pinned(&self) -> bool {
        self.note.as_ref().map_or(self.meta.pinned, |n| n.pinned)
    }
    pub fn reminder(&self) -> Option<Reminder> {
        match &self.note {
            Some(n) => n.reminder.clone(),
            None => Reminder::read(&self.meta.reminder),
        }
    }
    pub fn created(&self) -> &str {
        self.note
            .as_ref()
            .map_or(&self.meta.created, |n| &n.created)
    }
    pub fn changed(&self) -> &str {
        self.note
            .as_ref()
            .map_or(&self.meta.changed, |n| &n.changed)
    }
    pub fn heading(&self) -> String {
        self.note
            .as_ref()
            .map_or_else(|| "Locked note".into(), Note::heading)
    }
}

pub struct Store {
    pub dir: PathBuf,
    pub notes: Vec<Entry>,
    order: Vec<String>,
}

pub fn default_dir() -> PathBuf {
    if let Some(d) = std::env::var_os("PHOSPHOR_NOTES_DIR") {
        return d.into();
    }
    documents().join("Phosphor Notes")
}

pub fn documents() -> PathBuf {
    glib::user_special_dir(glib::UserDirectory::Documents)
        .unwrap_or_else(|| glib::home_dir().join("Documents"))
}

/// Written beside the old file first, so a crash or a full disk never leaves half a note.
pub fn write_file(path: &Path, data: &[u8]) -> io::Result<()> {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let part = path.with_file_name(format!(".{name}.{}.part", random(4)));
    let done = (|| {
        let mut f = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&part)?;
        f.write_all(data)?;
        f.sync_all()?;
        fs::rename(&part, path)
    })();
    if done.is_err() {
        let _ = fs::remove_file(&part);
    }
    done
}

/// Overwrite, then remove. On an SSD the old blocks may survive; the app says so (D18).
fn shred_file(path: &Path) -> io::Result<()> {
    if let Ok(mut f) = fs::OpenOptions::new().write(true).open(path) {
        let mut left = f.metadata()?.len();
        f.rewind()?;
        let zeros = [0u8; 65536];
        while left > 0 {
            let n = left.min(zeros.len() as u64) as usize;
            f.write_all(&zeros[..n])?;
            left -= n as u64;
        }
        f.sync_all()?;
    }
    match fs::remove_file(path) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    }
}

pub fn random(bytes: usize) -> String {
    let mut b = vec![0u8; bytes];
    io::Read::read_exact(
        &mut fs::File::open("/dev/urandom").expect("/dev/urandom"),
        &mut b,
    )
    .expect("/dev/urandom");
    b.iter().map(|x| format!("{x:02x}")).collect()
}

/// A title as a file name that also works on a USB stick or another system.
fn file_name(title: &str) -> String {
    let s: String = title
        .chars()
        .map(|c| {
            if c.is_control() || "/\\:*?\"<>|".contains(c) {
                ' '
            } else {
                c
            }
        })
        .collect();
    let s = s.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut s = s.trim_matches(['.', ' ']).to_string();
    while s.len() > 80 {
        s.pop();
    }
    let s = s.trim_end().to_string();
    if s.is_empty() {
        "Note".into()
    } else {
        s
    }
}

fn err(what: &str, e: impl std::fmt::Display) -> String {
    format!("{what}: {e}")
}

impl Store {
    pub fn open(dir: &Path) -> Result<Store, String> {
        for d in ["", "Archive", "Trash", "attachments", ".phosphor-notes"] {
            fs::create_dir_all(dir.join(d))
                .map_err(|e| err(&format!("Can't use {}", dir.join(d).display()), e))?;
        }
        let mut s = Store {
            dir: dir.into(),
            notes: vec![],
            order: vec![],
        };
        s.reload(&[]);
        Ok(s)
    }

    fn index_path(&self) -> PathBuf {
        self.dir.join(".phosphor-notes/index.json")
    }

    fn pin_path(&self) -> PathBuf {
        self.dir.join(".phosphor-notes/notes-pin.age")
    }

    pub fn path(&self, e: &Entry) -> PathBuf {
        self.dir.join(e.place.folder()).join(&e.file)
    }

    pub fn attachment(&self, name: &str) -> PathBuf {
        self.dir.join("attachments").join(name)
    }

    pub fn get(&self, file: &str) -> Option<&Entry> {
        self.notes.iter().find(|e| e.file == file)
    }

    fn get_mut(&mut self, file: &str) -> Result<&mut Entry, String> {
        self.notes
            .iter_mut()
            .find(|e| e.file == file)
            .ok_or_else(|| "That note isn't there any more.".into())
    }

    /// Read the folder again: another program, or a sync, may have changed it.
    /// Notes in `keep` are open in an editor and stay as they are. True if anything changed.
    pub fn reload(&mut self, keep: &[String]) -> bool {
        let index: Index = fs::read(self.index_path())
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default();
        if self.order.is_empty() {
            self.order = index.order;
        }
        let mut old: HashMap<String, Entry> = std::mem::take(&mut self.notes)
            .into_iter()
            .map(|e| (e.file.clone(), e))
            .collect();
        let before = old.len();
        let mut changed = false;
        for place in [Place::Board, Place::Archive, Place::Trash] {
            let Ok(files) = fs::read_dir(self.dir.join(place.folder())) else {
                continue;
            };
            for f in files.flatten() {
                let file = f.file_name().to_string_lossy().into_owned();
                let locked = file.ends_with(LOCKED);
                if file.starts_with('.')
                    || !(locked || file.ends_with(".md"))
                    || !f.path().is_file()
                {
                    continue;
                }
                if self.get(&file).is_some() {
                    continue; // the same name in two places; the first one wins, the other file is left alone
                }
                let seen = f.metadata().ok().and_then(|m| m.modified().ok());
                let prev = old.remove(&file);
                if let Some(mut p) = prev
                    .clone()
                    .filter(|p| keep.contains(&file) || (p.seen == seen && p.locked == locked))
                {
                    changed |= p.place != place;
                    p.place = place;
                    self.notes.push(p);
                    continue;
                }
                changed = true;
                let stamp = || {
                    let secs = seen
                        .and_then(|t| t.duration_since(SystemTime::UNIX_EPOCH).ok())
                        .map_or(0, |d| d.as_secs());
                    DateTime::from_unix_local(secs as i64)
                        .and_then(|d| d.format("%FT%T"))
                        .map(String::from)
                        .unwrap_or_default()
                };
                let mut meta = prev
                    .map(|p| p.meta)
                    .or_else(|| index.notes.get(&file).cloned())
                    .unwrap_or_default();
                let mut note = None;
                if !locked {
                    // Not UTF-8, or unreadable: leave the file alone rather than damage it.
                    let Ok(text) = fs::read_to_string(f.path()) else {
                        continue;
                    };
                    let mut n = Note::read(&text);
                    if n.changed.is_empty() {
                        n.changed = stamp();
                    }
                    if n.created.is_empty() {
                        n.created = n.changed.clone();
                    }
                    note = Some(n);
                } else if meta.changed.is_empty() {
                    meta.changed = stamp();
                    meta.created = meta.changed.clone();
                }
                if place == Place::Trash && meta.trashed.is_empty() {
                    meta.trashed = now();
                }
                self.notes.push(Entry {
                    file,
                    place,
                    locked,
                    note,
                    secret: None,
                    meta,
                    seen,
                });
            }
        }
        changed || before != self.notes.len()
    }

    pub fn save_index(&self) {
        let notes = self
            .notes
            .iter()
            .filter(|e| e.meta != Meta::default())
            .map(|e| (e.file.clone(), e.meta.clone()))
            .collect();
        let ix = Index {
            order: self
                .order
                .iter()
                .filter(|f| self.get(f).is_some())
                .cloned()
                .collect(),
            notes,
        };
        if let Err(e) = write_file(
            &self.index_path(),
            &serde_json::to_vec_pretty(&ix).unwrap_or_default(),
        ) {
            eprintln!("phosphor-notes: the board's order wasn't saved: {e}");
        }
    }

    fn free_name(&self, title: &str, ext: &str, mine: Option<&str>) -> String {
        let stem = if ext == LOCKED {
            random(12)
        } else {
            file_name(title)
        };
        let taken = |f: &str| {
            mine != Some(f)
                && [Place::Board, Place::Archive, Place::Trash]
                    .iter()
                    .any(|p| self.dir.join(p.folder()).join(f).symlink_metadata().is_ok())
        };
        (1..)
            .map(|n| {
                if n == 1 {
                    format!("{stem}{ext}")
                } else {
                    format!("{stem} ({n}){ext}")
                }
            })
            .find(|f| !taken(f))
            .unwrap()
    }

    /// Notes of one place in the order the board shows them, pinned first.
    pub fn sorted(&self, place: Place, sort: &str) -> Vec<&Entry> {
        let mut v: Vec<&Entry> = self.notes.iter().filter(|e| e.place == place).collect();
        let pos: HashMap<&str, usize> = self
            .order
            .iter()
            .enumerate()
            .map(|(i, f)| (f.as_str(), i))
            .collect();
        v.sort_by(|a, b| {
            let newest = |x: &str, y: &str| y.cmp(x);
            b.pinned().cmp(&a.pinned()).then_with(|| match sort {
                "created" => newest(a.created(), b.created()),
                "changed" => newest(a.changed(), b.changed()),
                // Your own order; notes it doesn't know yet come first, newest on top.
                _ => match (pos.get(a.file.as_str()), pos.get(b.file.as_str())) {
                    (Some(x), Some(y)) => x.cmp(y),
                    (None, Some(_)) => std::cmp::Ordering::Less,
                    (Some(_), None) => std::cmp::Ordering::Greater,
                    (None, None) => newest(a.created(), b.created()),
                },
            })
        });
        v
    }

    /// Put `file` right before `target` (or last) in your own order.
    pub fn move_before(&mut self, file: &str, target: Option<&str>) {
        let mut all: Vec<String> = [Place::Board, Place::Archive, Place::Trash]
            .iter()
            .flat_map(|p| self.sorted(*p, "own"))
            .map(|e| e.file.clone())
            .collect();
        all.retain(|f| f != file);
        let at = target
            .and_then(|t| all.iter().position(|f| f == t))
            .unwrap_or(all.len());
        all.insert(at, file.into());
        self.order = all;
        self.save_index();
    }

    pub fn create(&mut self, note: Note) -> Result<String, String> {
        let file = self.free_name(&note.heading(), ".md", None);
        self.notes.push(Entry {
            file: file.clone(),
            place: Place::Board,
            locked: false,
            note: None,
            secret: None,
            meta: Meta::default(),
            seen: None,
        });
        // On top of your own order, also above notes it has never seen (copied in by hand).
        let first = self
            .sorted(Place::Board, "own")
            .iter()
            .map(|e| e.file.clone())
            .find(|f| *f != file);
        self.move_before(&file, first.as_deref());
        match self.save(&file, note) {
            Ok(f) => Ok(f),
            Err(e) => {
                self.notes.retain(|e| e.file != file);
                Err(e)
            }
        }
    }

    /// Write a note that isn't locked. Its file follows its title; returns the file's name.
    pub fn save(&mut self, file: &str, note: Note) -> Result<String, String> {
        self.write_plain(file, note, true)
    }

    /// The same while someone is still typing: the file keeps its name for now.
    pub fn save_draft(&mut self, file: &str, note: Note) -> Result<String, String> {
        self.write_plain(file, note, false)
    }

    fn write_plain(&mut self, file: &str, note: Note, rename: bool) -> Result<String, String> {
        let e = self
            .get(file)
            .ok_or("That note isn't there any more.")?
            .clone();
        if e.locked {
            return Err("This note is locked.".into());
        }
        let path = self.path(&e);
        let on_disk = path.metadata().and_then(|m| m.modified()).ok();
        if e.seen.is_some() && on_disk.is_some() && on_disk != e.seen {
            // Changed by a sync or another program while it was open here: keep both.
            let theirs = self.free_name(&format!("{} (other copy)", note.heading()), ".md", None);
            fs::copy(&path, path.with_file_name(theirs))
                .map_err(|x| err("The other copy wasn't kept", x))?;
        }
        let stem = file_name(&note.heading());
        let fits = !rename
            || file == format!("{stem}.md")
            || file
                .strip_prefix(&format!("{stem} ("))
                .and_then(|r| r.strip_suffix(").md"))
                .is_some_and(|n| n.parse::<u32>().is_ok());
        let new = if fits {
            file.to_string()
        } else {
            self.free_name(&stem, ".md", Some(file))
        };
        write_file(&path, note.write().as_bytes()).map_err(|x| err("The note wasn't saved", x))?;
        if new != file {
            fs::rename(&path, path.with_file_name(&new))
                .map_err(|x| err("The note's file wasn't renamed", x))?;
            self.order
                .iter_mut()
                .filter(|f| *f == file)
                .for_each(|f| *f = new.clone());
        }
        let e = self.get_mut(file)?;
        e.file = new.clone();
        if e.note.as_ref().is_some_and(|n| n.reminder != note.reminder) {
            e.meta.rang.clear();
        }
        e.note = Some(note);
        let path = path.with_file_name(&new);
        e.seen = path.metadata().and_then(|m| m.modified()).ok();
        self.save_index();
        Ok(new)
    }

    /// Store a locked note's new content. `sealed` is `lock::seal(note.write(), secret)`, made off the window's thread.
    pub fn save_sealed(
        &mut self,
        file: &str,
        note: Note,
        secret: Secret,
        sealed: &[u8],
    ) -> Result<(), String> {
        let e = self
            .get(file)
            .ok_or("That note isn't there any more.")?
            .clone();
        let path = self.path(&e);
        write_file(&path, sealed).map_err(|x| err("The note wasn't saved", x))?;
        let e = self.get_mut(file)?;
        let rang = if e.meta.reminder
            == note
                .reminder
                .as_ref()
                .map(Reminder::write)
                .unwrap_or_default()
        {
            e.meta.rang.clone()
        } else {
            String::new()
        };
        e.meta = Meta {
            trashed: e.meta.trashed.clone(),
            shared: e.meta.shared,
            rang,
            color: note.color.clone(),
            pinned: note.pinned,
            reminder: note
                .reminder
                .as_ref()
                .map(Reminder::write)
                .unwrap_or_default(),
            created: note.created.clone(),
            changed: note.changed.clone(),
        };
        e.note = Some(note);
        e.secret = Some(secret);
        e.seen = path.metadata().and_then(|m| m.modified()).ok();
        self.save_index();
        Ok(())
    }

    /// Before locking: the note as it will be written inside the lock, with a key for its photos.
    pub fn to_lock(&self, file: &str) -> Result<Note, String> {
        let mut n = self
            .get(file)
            .and_then(|e| e.note.clone())
            .ok_or("That note isn't there any more.")?;
        if n.photo_key.is_empty() {
            n.photo_key = lock::new_key();
        }
        Ok(n)
    }

    /// Turn a plain note into a locked one. Returns its new file name, which says nothing about it.
    pub fn lock(
        &mut self,
        file: &str,
        note: Note,
        secret: Secret,
        sealed: &[u8],
        shared: bool,
    ) -> Result<String, String> {
        let mut e = self
            .get(file)
            .ok_or("That note isn't there any more.")?
            .clone();
        let plain = self.path(&e);
        // The photos first: if one fails, the note is still there, unlocked, and nothing is lost.
        let mut done = vec![];
        for p in &note.photos {
            let from = self.attachment(p);
            let Ok(data) = fs::read(&from) else { continue };
            let sealed = lock::seal_photo(&data, &note.photo_key)?;
            write_file(&from.with_extension("age"), &sealed)
                .map_err(|x| err("A photo couldn't be locked", x))?;
            done.push(from);
        }
        let new = self.free_name("", LOCKED, None);
        write_file(&plain.with_file_name(&new), sealed)
            .map_err(|x| err("The note wasn't locked", x))?;
        shred_file(&plain).map_err(|x| err("The unlocked copy couldn't be removed", x))?;
        for p in done {
            shred_file(&p).map_err(|x| err("An unlocked photo couldn't be removed", x))?;
        }
        e.file = new.clone();
        e.locked = true;
        e.meta.shared = shared;
        self.order
            .iter_mut()
            .filter(|f| *f == file)
            .for_each(|f| *f = new.clone());
        self.notes.retain(|x| x.file != file);
        self.notes.push(e);
        self.save_sealed(&new, note, secret, sealed)?;
        Ok(new)
    }

    /// After `lock::open` gave the text: the note is readable here until `relock`.
    pub fn unlocked(&mut self, file: &str, text: &[u8], secret: Secret) -> Result<(), String> {
        let text = std::str::from_utf8(text).map_err(|_| "This file isn't a note.")?;
        let n = Note::read(text);
        let e = self.get_mut(file)?;
        e.meta.color = n.color.clone();
        e.meta.pinned = n.pinned;
        e.meta.reminder = n.reminder.as_ref().map(Reminder::write).unwrap_or_default();
        e.note = Some(n);
        e.secret = Some(secret);
        Ok(())
    }

    /// Forget the readable copy. The file was encrypted all along.
    pub fn relock(&mut self, file: &str) {
        if let Ok(e) = self.get_mut(file) {
            if e.locked {
                e.note = None;
                e.secret = None;
            }
        }
    }

    /// Take the lock off for good.
    pub fn remove_lock(&mut self, file: &str) -> Result<String, String> {
        let mut e = self
            .get(file)
            .ok_or("That note isn't there any more.")?
            .clone();
        let mut note = e.note.clone().ok_or("Unlock the note first.")?;
        let sealed = self.path(&e);
        for p in &note.photos {
            let to = self.attachment(p);
            let Ok(data) = fs::read(to.with_extension("age")) else {
                continue;
            };
            write_file(&to, &lock::open_photo(&data, &note.photo_key)?)
                .map_err(|x| err("A photo couldn't be unlocked", x))?;
        }
        note.photo_key.clear();
        let new = self.free_name(&note.heading(), ".md", None);
        write_file(&sealed.with_file_name(&new), note.write().as_bytes())
            .map_err(|x| err("The note wasn't unlocked", x))?;
        fs::remove_file(&sealed).map_err(|x| err("The locked copy couldn't be removed", x))?;
        for p in &note.photos {
            let _ = fs::remove_file(self.attachment(p).with_extension("age"));
        }
        e.meta = Meta {
            trashed: e.meta.trashed,
            rang: e.meta.rang,
            ..Meta::default()
        };
        e.file = new.clone();
        e.locked = false;
        e.secret = None;
        e.note = Some(note);
        e.seen = sealed
            .with_file_name(&new)
            .metadata()
            .and_then(|m| m.modified())
            .ok();
        self.order
            .iter_mut()
            .filter(|f| *f == file)
            .for_each(|f| *f = new.clone());
        self.notes.retain(|x| x.file != file);
        self.notes.push(e);
        self.save_index();
        Ok(new)
    }

    // ---- the Phosphor Notes PIN ----------------------------------------------------

    pub fn has_shared_pin(&self) -> bool {
        self.pin_path().exists()
    }

    /// The file that tells whether a PIN is the right one: random bytes, sealed with it.
    pub fn pin_file(&self) -> Option<Vec<u8>> {
        fs::read(self.pin_path()).ok()
    }

    pub fn set_pin_file(&self, sealed: &[u8]) -> Result<(), String> {
        write_file(&self.pin_path(), sealed).map_err(|e| err("The PIN wasn't saved", e))
    }

    /// (file, sealed bytes) of every note under the shared PIN, for changing it.
    pub fn under_shared_pin(&self) -> Vec<(String, PathBuf)> {
        self.notes
            .iter()
            .filter(|e| e.locked && e.meta.shared)
            .map(|e| (e.file.clone(), self.path(e)))
            .collect()
    }

    // ---- moving, copying, deleting -------------------------------------------------

    pub fn put(&mut self, file: &str, place: Place) -> Result<(), String> {
        let e = self
            .get(file)
            .ok_or("That note isn't there any more.")?
            .clone();
        if e.place == place {
            return Ok(());
        }
        fs::rename(self.path(&e), self.dir.join(place.folder()).join(file))
            .map_err(|x| err("The note wasn't moved", x))?;
        let e = self.get_mut(file)?;
        e.place = place;
        e.meta.trashed = if place == Place::Trash {
            now()
        } else {
            String::new()
        };
        self.save_index();
        Ok(())
    }

    pub fn shred(&mut self, file: &str) -> Result<(), String> {
        let e = self
            .get(file)
            .ok_or("That note isn't there any more.")?
            .clone();
        // A locked note's photos can only be named with its PIN. What stays behind can't be read by anyone.
        let photos = e
            .note
            .as_ref()
            .map(|n| n.photos.clone())
            .unwrap_or_default();
        shred_file(&self.path(&e)).map_err(|x| err("The note wasn't shredded", x))?;
        for p in photos {
            let _ = shred_file(&self.attachment(&p));
            let _ = shred_file(&self.attachment(&p).with_extension("age"));
        }
        self.notes.retain(|e| e.file != file);
        self.save_index();
        Ok(())
    }

    /// Remove what has been in Trash for 7 days. Returns how many.
    pub fn empty_old_trash(&mut self) -> usize {
        let Ok(limit) = DateTime::now_local()
            .and_then(|d| d.add_days(-(TRASH_DAYS as i32)))
            .and_then(|d| d.format("%FT%T"))
        else {
            return 0;
        };
        let old: Vec<String> = self
            .notes
            .iter()
            .filter(|e| {
                e.place == Place::Trash
                    && !e.meta.trashed.is_empty()
                    && e.meta.trashed.as_str() < limit.as_str()
            })
            .map(|e| e.file.clone())
            .collect();
        old.iter().filter(|f| self.shred(f).is_ok()).count()
    }

    /// A copy to use as a template. Of a locked note: only while it's unlocked, and the copy isn't locked.
    pub fn copy(&mut self, file: &str) -> Result<String, String> {
        let e = self
            .get(file)
            .ok_or("That note isn't there any more.")?
            .clone();
        let mut n = e.note.clone().ok_or("Unlock the note first.")?;
        for p in n.photos.iter_mut() {
            let data = self.photo(&e, p)?;
            let new = format!("{}.{}", random(8), p.rsplit('.').next().unwrap_or("jpg"));
            write_file(&self.attachment(&new), &data)
                .map_err(|x| err("A photo wasn't copied", x))?;
            *p = new;
        }
        if !n.title.is_empty() {
            n.title = format!("{} (copy)", n.title);
        }
        n.photo_key.clear();
        n.pinned = false;
        n.reminder = None;
        n.created = now();
        n.changed = n.created.clone();
        self.create(n)
    }

    // ---- photos --------------------------------------------------------------------

    pub fn photo(&self, e: &Entry, name: &str) -> Result<Vec<u8>, String> {
        let p = self.attachment(name);
        let read = |p: &Path| fs::read(p).map_err(|x| err("The photo can't be opened", x));
        match (&e.note, e.locked) {
            (Some(n), true) => lock::open_photo(&read(&p.with_extension("age"))?, &n.photo_key),
            _ => read(&p),
        }
    }

    /// Copy a picture into the notes folder. Returns the name to put in the note.
    pub fn add_photo(&self, file: &str, from: &Path) -> Result<String, String> {
        let e = self.get(file).ok_or("That note isn't there any more.")?;
        let data = fs::read(from).map_err(|x| err("The picture can't be read", x))?;
        if data.len() > 60_000_000 {
            return Err("That picture is over 60 MB. Notes keeps smaller ones.".into());
        }
        let ext = match &data[..data.len().min(12)] {
            [0xff, 0xd8, 0xff, ..] => "jpg",
            [0x89, b'P', b'N', b'G', ..] => "png",
            [b'G', b'I', b'F', b'8', ..] => "gif",
            [b'R', b'I', b'F', b'F', _, _, _, _, b'W', b'E', b'B', b'P'] => "webp",
            _ => return Err("Notes takes JPG, PNG, WebP and GIF pictures. Phosphor Convert can turn others into JPG.".into()),
        };
        let name = format!("{}.{ext}", random(8));
        let to = self.attachment(&name);
        match (&e.note, e.locked) {
            (Some(n), true) => write_file(
                &to.with_extension("age"),
                &lock::seal_photo(&data, &n.photo_key)?,
            ),
            _ => write_file(&to, &data),
        }
        .map_err(|x| err("The picture wasn't added", x))?;
        Ok(name)
    }

    pub fn drop_photo(&self, name: &str) {
        let _ = shred_file(&self.attachment(name));
        let _ = shred_file(&self.attachment(name).with_extension("age"));
    }

    // ---- labels --------------------------------------------------------------------

    pub fn labels(&self) -> Vec<String> {
        let mut v: Vec<String> = self
            .notes
            .iter()
            .filter(|e| e.place != Place::Trash)
            .filter_map(|e| e.note.as_ref())
            .flat_map(|n| n.labels.clone())
            .collect();
        v.sort_by_key(|l| l.to_lowercase());
        v.dedup();
        v
    }

    // ---- reminders -----------------------------------------------------------------

    pub fn has_reminders(&self) -> bool {
        self.notes
            .iter()
            .any(|e| e.place != Place::Trash && e.reminder().is_some_and(|r| !r.over()))
    }

    /// Reminders to ring now: (file, heading, when it was due). Marks them as rung.
    pub fn ring(&mut self, now: &DateTime) -> Vec<(String, String, DateTime)> {
        let mut out = vec![];
        for e in self.notes.iter_mut().filter(|e| e.place != Place::Trash) {
            let Some(r) = e.reminder() else { continue };
            let rang = DateTime::from_iso8601(&e.meta.rang, Some(&now.timezone())).ok();
            if let Some(due) = r.due(now, rang.as_ref()) {
                e.meta.rang = due.format("%FT%T").map(String::from).unwrap_or_default();
                out.push((e.file.clone(), e.heading(), due));
            }
        }
        if !out.is_empty() {
            self.save_index();
        }
        out
    }
}
