// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dennis Walter Godowsky
//! Everything that asks something: PINs, reminders, labels, deleting, Settings.

use crate::app::{pixels, work, App, Shared};
use crate::board::{swatches, text};
use crate::theme::LOOKS;
use crate::update_check;
use adw::prelude::*;
use gtk::{gdk, gio, glib};
use phosphor_notes::date::{self, Answer};
use phosphor_notes::lock::{self, Secret, GOOD_PIN, MIN_PIN};
use phosphor_notes::note::clean_label;
use phosphor_notes::remind::{self, Reminder, Repeat};
use phosphor_notes::settings::{relock_name, RELOCK};
use phosphor_notes::store::{self, Entry, Place, MAX_LABELS};
use phosphor_notes::{odt, APP_ID, VERSION};
use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::rc::Rc;

fn ask(
    app: &App,
    title: &str,
    body: &str,
    buttons: &[(&str, &str, adw::ResponseAppearance)],
    then: impl Fn(&str) + 'static,
) {
    let d = adw::AlertDialog::new(Some(title), Some(body));
    d.add_response(
        "cancel",
        if title.starts_with("Saved") {
            "Close"
        } else {
            "Cancel"
        },
    );
    for (id, name, look) in buttons {
        d.add_response(id, name);
        d.set_response_appearance(id, *look);
    }
    d.set_close_response("cancel");
    d.connect_response(None, move |_, r| {
        if r != "cancel" {
            then(r);
        }
    });
    d.present(app.front().as_ref());
}

const PLAIN: adw::ResponseAppearance = adw::ResponseAppearance::Default;
const GOOD: adw::ResponseAppearance = adw::ResponseAppearance::Suggested;
const RISKY: adw::ResponseAppearance = adw::ResponseAppearance::Destructive;

/// A small dialog with a header bar; returns the box to fill.
fn sheet(title: &str, width: i32) -> (adw::Dialog, gtk::Box) {
    let inside = gtk::Box::new(gtk::Orientation::Vertical, 14);
    for f in [
        gtk::Box::set_margin_start,
        gtk::Box::set_margin_end,
        gtk::Box::set_margin_bottom,
    ] {
        f(&inside, 20);
    }
    let v = adw::ToolbarView::new();
    v.add_top_bar(&adw::HeaderBar::new());
    v.set_content(Some(
        &gtk::ScrolledWindow::builder()
            .child(&inside)
            .hscrollbar_policy(gtk::PolicyType::Never)
            .propagate_natural_height(true)
            .build(),
    ));
    (
        adw::Dialog::builder()
            .title(title)
            .child(&v)
            .content_width(width)
            .build(),
        inside,
    )
}

fn wrapped(s: &str, class: &str) -> gtk::Label {
    let l = text(s, class);
    l.set_wrap(true);
    l
}

// ---- PINs ----------------------------------------------------------------------------

#[derive(Clone)]
pub struct PinBox {
    dialog: adw::Dialog,
    entry: gtk::PasswordEntry,
    again: Option<gtk::PasswordEntry>,
    note: gtk::Label,
    go: gtk::Button,
}

impl PinBox {
    fn busy(&self, on: bool) {
        self.go.set_sensitive(!on);
        self.entry.set_sensitive(!on);
        if on {
            self.note.remove_css_class("error");
            self.note.set_text("One moment…");
        }
    }
    fn wrong(&self, why: &str) {
        self.busy(false);
        self.note.add_css_class("error");
        self.note.set_text(why);
        self.entry.set_text("");
        if let Some(a) = &self.again {
            a.set_text("");
        }
        self.entry.grab_focus();
    }
}

fn pin_box(
    app: &Shared,
    title: &str,
    body: &str,
    go: &str,
    twice: bool,
    submit: impl Fn(&PinBox, String) + 'static,
) {
    let (d, inside) = sheet(title, 380);
    inside.append(&wrapped(body, ""));
    let field = |hint: &str| {
        gtk::PasswordEntry::builder()
            .placeholder_text(hint)
            .show_peek_icon(true)
            .build()
    };
    let entry = field(if twice {
        "New PIN or passphrase"
    } else {
        "PIN or passphrase"
    });
    inside.append(&entry);
    let again = twice.then(|| field("The same again"));
    if let Some(a) = &again {
        inside.append(a);
    }
    let note = wrapped("", "");
    inside.append(&note);
    let b = gtk::Button::with_label(go);
    b.add_css_class("suggested-action");
    b.add_css_class("pill");
    b.set_halign(gtk::Align::Center);
    inside.append(&b);
    // Straight on at Enter; a default button waits a moment, and quick typing would go astray.
    let press = |e: &gtk::PasswordEntry| {
        let b = b.clone();
        e.connect_activate(move |_| b.emit_clicked());
    };
    press(&entry);
    again.iter().for_each(press);
    let p = PinBox {
        dialog: d.clone(),
        entry: entry.clone(),
        again,
        note,
        go: b.clone(),
    };
    b.connect_clicked(move |_| {
        let s = p.entry.text().to_string();
        if s.is_empty() {
            p.entry.grab_focus();
        } else if p.again.as_ref().is_some_and(|a| a.text().is_empty()) {
            p.again.as_ref().unwrap().grab_focus();
        } else {
            submit(&p, s);
        }
    });
    d.set_focus(Some(&entry));
    d.present(app.front().as_ref());
}

/// Choose a new PIN: typed twice, 4 characters or more, with a nudge towards 6 (D34).
fn new_pin(app: &Shared, title: &str, body: &str, then: impl Fn(Secret) + 'static) {
    new_pin_again(app, title, body, Rc::new(then));
}

fn new_pin_again(app: &Shared, title: &str, body: &str, then: Rc<dyn Fn(Secret)>) {
    let a = app.clone();
    let retry: Rc<(String, String)> = Rc::new((title.into(), body.into()));
    pin_box(
        app,
        title,
        &format!("{body}\n\nA forgotten PIN can't be reset, by anyone. Keep it somewhere safe."),
        "Use this PIN",
        true,
        move |p, s| {
            if p.again.as_ref().is_some_and(|x| x.text() != s) {
                return p.wrong("The two don't match. Type it again.");
            }
            if s.chars().count() < MIN_PIN {
                return p.wrong(&format!("Use at least {MIN_PIN} digits or letters."));
            }
            p.dialog.force_close();
            if s.chars().count() >= GOOD_PIN {
                return then(lock::secret(&s));
            }
            let (a2, then, retry) = (a.clone(), then.clone(), retry.clone());
            ask(
            &a,
            "Make it 6?",
            "A short PIN keeps people at your desk out. Someone who copies the file could still try all of them; 6 digits or a passphrase makes that a hundred times harder or more.",
            &[("keep", "Keep the short one", PLAIN), ("longer", "Choose a longer one", GOOD)],
            move |r| {
                if r == "keep" {
                    return then(lock::secret(&s));
                }
                new_pin_again(&a2, &retry.0, &retry.1, then.clone());
            },
        );
        },
    );
}

/// Ask for a PIN that opens `sealed`; hands over what was inside.
fn open_with_pin(
    app: &Shared,
    title: &str,
    body: &str,
    go: &str,
    sealed: Vec<u8>,
    then: impl Fn(Vec<u8>, Secret) + 'static,
) {
    let sealed = std::sync::Arc::new(sealed);
    let then = Rc::new(then);
    pin_box(app, title, body, go, false, move |p, s| {
        p.busy(true);
        let (data, secret) = (sealed.clone(), lock::secret(&s));
        let (p, then, keep) = (p.clone(), then.clone(), secret.clone());
        work(
            move || lock::open(&data, &secret),
            move |r| match r {
                Ok(Some(inside)) => {
                    p.dialog.force_close();
                    then(inside, keep);
                }
                Ok(None) => p.wrong("That PIN doesn't open it."),
                Err(e) => p.wrong(&e),
            },
        );
    });
}

pub fn unlock(app: &Shared, file: &str, then: impl Fn() + 'static) {
    let Some(e) = app.entry(file) else { return };
    let data = std::fs::read(app.store.borrow().path(&e))
        .map_err(|x| format!("The note can't be read: {x}"));
    let Some(data) = app.ok(data) else { return };
    let body = if e.meta.shared {
        "Type your Phosphor Notes PIN."
    } else {
        "Type this note's PIN."
    };
    let (a, f) = (app.clone(), file.to_string());
    open_with_pin(
        app,
        "Locked note",
        body,
        "Unlock",
        data,
        move |text, secret| {
            a.unlocked(&f, text, secret);
            then();
        },
    );
}

pub fn lock(app: &Shared, file: &str) {
    let (a, f) = (app.clone(), file.to_string());
    ask(
        app,
        "Lock this note",
        "Its text and photos are encrypted on this PC, and only the PIN opens them. Which PIN?",
        &[
            ("own", "A PIN just for this note", PLAIN),
            ("shared", "My Phosphor Notes PIN", GOOD),
        ],
        move |r| {
            let (a2, f) = (a.clone(), f.clone());
            if r == "own" {
                return new_pin(
                    &a,
                    "A PIN for this note",
                    "You'll need it each time you open this note.",
                    move |s| a2.finish_lock(&f, s, false),
                );
            }
            let pin = a.store.borrow().pin_file();
            match pin {
                Some(sealed) => open_with_pin(
                    &a,
                    "Lock this note",
                    "Type your Phosphor Notes PIN.",
                    "Lock",
                    sealed,
                    move |_, s| a2.finish_lock(&f, s, true),
                ),
                None => set_shared(&a, move |s| a2.finish_lock(&f, s, true)),
            }
        },
    );
}

fn set_shared(app: &Shared, then: impl Fn(Secret) + 'static) {
    let a = app.clone();
    let then = Rc::new(then);
    new_pin(
        app,
        "Your Phosphor Notes PIN",
        "One PIN for every note you lock with it. Notes can have their own PIN too.",
        move |s| {
            let (a, then, keep) = (a.clone(), then.clone(), s.clone());
            work(
                move || lock::seal(store::random(32).as_bytes(), &s),
                move |r| {
                    let r = r.and_then(|b| a.store.borrow().set_pin_file(&b));
                    if a.ok(r).is_some() {
                        then(keep);
                    }
                },
            );
        },
    );
}

fn change_shared(app: &Shared) {
    let Some(sealed) = app.store.borrow().pin_file() else {
        let a = app.clone();
        return set_shared(app, move |_| a.say("Your Phosphor Notes PIN is set."));
    };
    let a = app.clone();
    open_with_pin(
        app,
        "Change the PIN",
        "First, the PIN you use now.",
        "Next",
        sealed,
        move |check, old| {
            let a2 = a.clone();
            let check = Rc::new(check);
            new_pin(
                &a,
                "Your new Phosphor Notes PIN",
                "Every note that uses it is locked again with the new one.",
                move |new| {
                    let files = a2.store.borrow().under_shared_pin();
                    files.iter().for_each(|(f, _)| a2.relock_now(f));
                    a2.say("Locking your notes with the new PIN…");
                    let (old, check, a3) = (old.clone(), check.to_vec(), a2.clone());
                    work(
                        move || -> Result<(Vec<u8>, usize, usize), String> {
                            // All of them in memory first, so a problem changes nothing on disk.
                            let mut ready = vec![];
                            let mut other = 0;
                            for (_, p) in files {
                                let data = std::fs::read(&p)
                                    .map_err(|e| format!("A note can't be read: {e}"))?;
                                match lock::open(&data, &old)? {
                                    Some(t) => ready.push((p, lock::seal(&t, &new)?)),
                                    None => other += 1,
                                }
                            }
                            let pin = lock::seal(&check, &new)?;
                            for (p, d) in &ready {
                                store::write_file(p, d).map_err(|e| {
                                    format!("A note wasn't written, and still has the old PIN: {e}")
                                })?;
                            }
                            Ok((pin, ready.len(), other))
                        },
                        move |r| {
                            let r = r.and_then(|(pin, n, other)| {
                                a3.store.borrow().set_pin_file(&pin).map(|_| (n, other))
                            });
                            if let Some((n, other)) = a3.ok(r) {
                                a3.say(&if other > 0 { format!("PIN changed. {other} notes have another PIN and stay as they were.") } else { format!("PIN changed, on {n} notes.") });
                            }
                            a3.reread();
                        },
                    );
                },
            );
        },
    );
}

pub fn remove_lock(app: &Shared, file: &str) {
    let (a, f) = (app.clone(), file.to_string());
    ask(
        app,
        "Remove the lock?",
        "The note becomes an ordinary file that anyone using this PC as you can read.",
        &[("go", "Remove the lock", RISKY)],
        move |_| {
            let a2 = a.clone();
            a.closed_then(&f, move |f| {
                let r = a2.store.borrow_mut().remove_lock(f);
                if a2.ok(r).is_some() {
                    a2.say("The lock is off.");
                }
                a2.refresh();
            });
        },
    );
}

// ---- deleting --------------------------------------------------------------------------

const SHRED: &str = "Shred deletes the note at once and for good. There is no undo.\n\nOn an SSD, parts of an unlocked note's file can survive on the drive for a while. What is left of a locked note can't be read without its PIN.";

pub fn first_delete(app: &Shared, file: &str) {
    let (a, f) = (app.clone(), file.to_string());
    ask(
        app,
        "When you delete a note…",
        "Trash keeps it for 7 days, in case you change your mind. Shred deletes it at once, and can't be undone.\n\nYour choice is used from now on. You can change it in Settings.",
        &[("shred", "Shred", RISKY), ("trash", "Trash", GOOD)],
        move |r| {
            let r = r.to_string();
            a.set(|s| s.delete = r);
            a.delete(&f);
        },
    );
}

pub fn confirm_shred(app: &Shared, _file: &str, then: impl Fn() + 'static) {
    ask(
        app,
        "Shred this note?",
        SHRED,
        &[("go", "Shred", RISKY)],
        move |_| then(),
    );
}

pub fn in_trash(app: &Shared, e: &Entry) {
    let body = e.note.as_ref().map_or("A locked note.".into(), |n| {
        n.plain().chars().take(400).collect::<String>()
    });
    let (a, f) = (app.clone(), e.file.clone());
    ask(
        app,
        &e.heading(),
        &body,
        &[("shred", "Shred now", RISKY), ("back", "Put back", GOOD)],
        move |r| {
            if r == "back" {
                a.to(&f, Place::Board);
            } else {
                let (a2, f) = (a.clone(), f.clone());
                confirm_shred(&a, &f.clone(), move || a2.shred(&f));
            }
        },
    );
}

// ---- color, labels, photos --------------------------------------------------------------

pub fn color(app: &Shared, file: &str) {
    let Some(e) = app.entry(file) else { return };
    let (d, inside) = sheet("Color", 280);
    let (a, f, d2) = (app.clone(), file.to_string(), d.clone());
    let g = swatches(e.color(), false, move |c| {
        let c = c.to_string();
        a.change(&f, |n| n.color = c);
        d2.close();
    });
    g.set_halign(gtk::Align::Center);
    inside.append(&g);
    d.present(app.front().as_ref());
}

pub fn labels(app: &Shared, file: &str) {
    let Some(n) = app.entry(file).and_then(|e| e.note) else {
        return app.say("Unlock the note first.");
    };
    // The open note may have labels that aren't written yet.
    let ed = app.editors.borrow().get(file).cloned();
    let mine = ed.and_then(|e| e.unsaved()).map_or(n.labels, |n| n.labels);
    let mut all = app.store.borrow().labels();
    all.extend(
        mine.iter()
            .filter(|l| !all.contains(l))
            .cloned()
            .collect::<Vec<_>>(),
    );
    all.sort_by_key(|l| l.to_lowercase());
    let picked = Rc::new(RefCell::new(mine));
    let known = Rc::new(RefCell::new(all));
    let (d, inside) = sheet("Labels", 340);
    let entry = gtk::Entry::builder()
        .placeholder_text("New label, then Enter")
        .max_length(40)
        .build();
    let list = gtk::ListBox::builder()
        .selection_mode(gtk::SelectionMode::None)
        .build();
    list.add_css_class("boxed-list");
    inside.append(&entry);
    inside.append(&list);
    let (a, f, p, l) = (app.clone(), file.to_string(), picked.clone(), list.clone());
    let row: Rc<dyn Fn(&str)> = Rc::new(move |name| {
        let r = adw::SwitchRow::builder()
            .title(glib::markup_escape_text(name))
            .active(p.borrow().iter().any(|x| x == name))
            .build();
        let (a, f, p, name) = (a.clone(), f.clone(), p.clone(), name.to_string());
        r.connect_active_notify(move |r| {
            p.borrow_mut().retain(|x| *x != name);
            if r.is_active() {
                p.borrow_mut().push(name.clone());
            }
            let v = p.borrow().clone();
            // The note's file name may have changed since; the editor knows.
            a.change(&f, |n| n.labels = v);
        });
        l.append(&r);
    });
    known.borrow().iter().for_each(|n| row(n));
    list.set_visible(!known.borrow().is_empty());
    let (a, f, l) = (app.clone(), file.to_string(), list);
    entry.connect_activate(move |e| {
        let name = clean_label(&e.text());
        if name.is_empty()
            || known
                .borrow()
                .iter()
                .any(|k| k.to_lowercase() == name.to_lowercase())
        {
            return;
        }
        if known.borrow().len() >= MAX_LABELS {
            return a.say(&format!("{MAX_LABELS} labels is the most Notes keeps."));
        }
        known.borrow_mut().push(name.clone());
        picked.borrow_mut().push(name.clone());
        let v = picked.borrow().clone();
        a.change(&f, |n| n.labels = v);
        row(&name);
        l.set_visible(true);
        e.set_text("");
    });
    d.set_focus(Some(&entry));
    d.present(app.front().as_ref());
}

pub fn pick_photos(app: &Shared, then: impl FnOnce(Vec<PathBuf>) + 'static) {
    let f = gtk::FileFilter::new();
    f.set_name(Some("Photos"));
    ["image/jpeg", "image/png", "image/webp", "image/gif"]
        .iter()
        .for_each(|m| f.add_mime_type(m));
    let filters = gio::ListStore::new::<gtk::FileFilter>();
    filters.append(&f);
    let d = gtk::FileDialog::builder()
        .title("Add photos")
        .filters(&filters)
        .modal(true)
        .build();
    d.open_multiple(app.front().as_ref(), gio::Cancellable::NONE, move |r| {
        let Ok(files) = r else { return };
        then(
            (0..files.n_items())
                .filter_map(|i| files.item(i).and_downcast::<gio::File>()?.path())
                .collect(),
        );
    });
}

pub fn photo(app: &Shared, file: &str, name: &str) {
    let Some(e) = app.entry(file) else { return };
    let data = app.store.borrow().photo(&e, name);
    let Some(data) = app.ok(data) else { return };
    let p = gtk::Picture::builder()
        .content_fit(gtk::ContentFit::ScaleDown)
        .hexpand(true)
        .vexpand(true)
        .build();
    let v = adw::ToolbarView::new();
    v.add_top_bar(&adw::HeaderBar::new());
    v.set_content(Some(&p));
    let d = adw::Dialog::builder()
        .title("Photo")
        .child(&v)
        .content_width(1100)
        .content_height(800)
        .build();
    work(
        move || pixels(&data, 3000),
        move |r| {
            if let Some((b, w, h, stride, alpha)) = r {
                let f = if alpha {
                    gdk::MemoryFormat::R8g8b8a8
                } else {
                    gdk::MemoryFormat::R8g8b8
                };
                p.set_paintable(Some(&gdk::MemoryTexture::new(w, h, f, &b, stride)));
            }
        },
    );
    d.present(app.front().as_ref());
}

// ---- reminders ---------------------------------------------------------------------------

pub fn reminder(app: &Shared, file: &str) {
    let Some(e) = app.entry(file) else { return };
    if e.note.is_none() {
        return app.say("Unlock the note first.");
    }
    let Ok(now) = glib::DateTime::now_local() else {
        return;
    };
    let old = e.reminder();
    let first = now.add_hours(1).unwrap_or(now.clone());
    let start = old.as_ref().and_then(|r| r.start()).unwrap_or(first);
    let shown = |d: &glib::DateTime| {
        d.format(remind::clock())
            .map(String::from)
            .unwrap_or_default()
    };
    let (d, inside) = sheet("Remind me", 380);

    let cal = gtk::Calendar::new();
    cal.select_day(&start);
    let time = adw::EntryRow::builder()
        .title("Time, like 9:30 or 9 PM")
        .text(if old.is_some() {
            shown(&start)
        } else {
            start
                .format("%H:00")
                .ok()
                .and_then(|t| Reminder::read(&format!("2026-01-01T{t}")))
                .and_then(|r| r.start())
                .map(|t| shown(&t))
                .unwrap_or_default()
        })
        .activates_default(true)
        .build();
    let quick = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    quick.set_homogeneous(true);
    let monday = 8 - now.day_of_week();
    for (name, days, at) in [
        ("This evening", 0, "18:00"),
        ("Tomorrow", 1, "09:00"),
        ("Monday", monday, "09:00"),
    ] {
        let Some(t) = now
            .add_days(days)
            .ok()
            .and_then(|x| x.format("%F").ok())
            .and_then(|x| Reminder::read(&format!("{x}T{at}")))
            .and_then(|r| r.start())
            .filter(|t| *t > now)
        else {
            continue;
        };
        let b = gtk::Button::with_label(name);
        let (c, tm, s) = (cal.clone(), time.clone(), shown(&t));
        b.connect_clicked(move |_| {
            c.select_day(&t);
            tm.set_text(&s);
        });
        quick.append(&b);
    }
    inside.append(&quick);
    inside.append(&cal);
    let group = adw::PreferencesGroup::new();
    group.add(&time);
    let repeat = adw::ComboRow::builder()
        .title("Repeat")
        .model(&gtk::StringList::new(&Repeat::ALL.map(Repeat::name)))
        .build();
    repeat.set_selected(old.as_ref().map_or(0, |r| r.repeat as u32));
    group.add(&repeat);
    let also = adw::SwitchRow::builder()
        .title("Also add it to Phosphor Date")
        .subtitle(if e.locked {
            "Not for locked notes: Date would show the title"
        } else {
            "Date opens its editor; you save it there"
        })
        .sensitive(!e.locked)
        .build();
    group.add(&also);
    inside.append(&group);
    let bad = wrapped("", "error");
    bad.set_visible(false);
    inside.append(&bad);
    let row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    row.set_homogeneous(true);
    if old.is_some() {
        let b = gtk::Button::with_label("Remove");
        b.add_css_class("pill");
        let (a, f, d) = (app.clone(), file.to_string(), d.clone());
        b.connect_clicked(move |_| {
            a.change(&f, |n| n.reminder = None);
            d.close();
        });
        row.append(&b);
    }
    let save = gtk::Button::with_label("Remind me");
    save.add_css_class("suggested-action");
    save.add_css_class("pill");
    row.append(&save);
    inside.append(&row);
    d.set_default_widget(Some(&save));
    let (a, f, d2, heading) = (app.clone(), file.to_string(), d.clone(), e.heading());
    save.connect_clicked(move |_| {
        let tell = |s: &str| {
            bad.set_text(s);
            bad.set_visible(true);
        };
        let Some(t) = remind::read_time(&time.text()) else {
            return tell("Write the time like 9:30, 21:15 or 9 PM.");
        };
        let day = cal
            .date()
            .format("%F")
            .map(String::from)
            .unwrap_or_default();
        let r = Reminder {
            at: format!("{day}T{t}"),
            repeat: Repeat::ALL[repeat.selected() as usize % 5],
        };
        if r.over() {
            return tell("That time has already passed.");
        }
        let r2 = r.clone();
        a.change(&f, |n| n.reminder = Some(r2));
        a.say(&format!("Reminder: {}", r.label()));
        d2.close();
        if also.is_active() {
            to_date(&a, heading.clone(), r);
        }
    });
    d.present(app.front().as_ref());
}

fn to_date(app: &Shared, title: String, r: Reminder) {
    if !date::available() {
        let have = glib::find_program_in_path("phosphor-date").is_some();
        let (a, r) = (app.clone(), r);
        let (body, button) = if have {
            ("Your reminder is set here. To add it to Phosphor Date too, open Date and turn on Settings → Phosphor → Allow suggestions. Then press Try again.", "Open Phosphor Date")
        } else {
            ("Your reminder is set here. Phosphor Date isn't installed; it's in Software, search for: phosphor", "Open Software")
        };
        return ask(
            app,
            "Phosphor Date didn't answer",
            body,
            &[("open", button, PLAIN), ("again", "Try again", GOOD)],
            move |x| {
                if x == "again" {
                    return to_date(&a, title.clone(), r.clone());
                }
                let cmd: &[&str] = if have {
                    &["phosphor-date"]
                } else {
                    &["gnome-software", "--search=phosphor date"]
                };
                start(&a, cmd);
                if have {
                    to_date(&a, title.clone(), r.clone()); // the question stays, for Try again
                }
            },
        );
    }
    let a = app.clone();
    app.say("Phosphor Date is asking you to save it there.");
    work(
        move || date::propose(&title, &r),
        move |answer| match answer {
            Answer::Saved => a.say("Added to Phosphor Date."),
            Answer::Cancelled => a.say("Not added to Phosphor Date. The reminder here stays."),
            Answer::NoAnswer => {
                a.say("Phosphor Date closed before answering. The reminder here stays.")
            }
            Answer::Refused(e) => a.say(&format!("Phosphor Date said no: {e}")),
        },
    );
}

fn start(app: &App, cmd: &[&str]) {
    let args: Vec<&std::ffi::OsStr> = cmd.iter().map(|s| s.as_ref()).collect();
    if let Err(e) = gio::Subprocess::newv(&args, gio::SubprocessFlags::NONE) {
        app.say(&format!("{} didn't start: {e}", cmd[0]));
    }
}

// ---- open as a document --------------------------------------------------------------------

pub fn document(app: &Shared, file: &str) {
    let Some(e) = app.entry(file) else { return };
    let ed = app.editors.borrow().get(file).cloned();
    let Some(n) = ed.and_then(|x| x.unsaved()).or(e.note.clone()) else {
        return;
    };
    let a = app.clone();
    let e2 = e.clone();
    let go = move || {
        let photos: Vec<(String, Vec<u8>)> = n
            .photos
            .iter()
            .filter_map(|p| Some((p.clone(), a.store.borrow().photo(&e2, p).ok()?)))
            .collect();
        let (n, a) = (n.clone(), a.clone());
        work(
            move || -> Result<PathBuf, String> {
                let sized: Vec<(String, Vec<u8>, i32, i32)> = photos
                    .into_iter()
                    .filter_map(|(p, d)| pixels(&d, 0).map(|x| (p, d, x.1, x.2)))
                    .collect();
                let doc = odt::write(&n, &sized);
                let dir = store::documents();
                std::fs::create_dir_all(&dir)
                    .map_err(|e| format!("Documents can't be used: {e}"))?;
                let stem: String = n
                    .heading()
                    .chars()
                    .map(|c| {
                        if c.is_control() || "/\\:*?\"<>|".contains(c) {
                            ' '
                        } else {
                            c
                        }
                    })
                    .take(80)
                    .collect();
                let stem = stem.trim().trim_start_matches('.').to_string();
                let to = (1..)
                    .map(|k| {
                        dir.join(if k == 1 {
                            format!("{stem}.odt")
                        } else {
                            format!("{stem} ({k}).odt")
                        })
                    })
                    .find(|p| !p.exists())
                    .unwrap();
                store::write_file(&to, &doc)
                    .map_err(|e| format!("The document wasn't saved: {e}"))?;
                Ok(to)
            },
            move |r| {
                let Some(to) = a.ok(r) else { return };
                let path = to.to_string_lossy().to_string();
                let name = to
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_string();
                let docs = glib::find_program_in_path("phosphor-doc-doc").is_some();
                let convert = glib::find_program_in_path("phosphor-convert").is_some();
                let mut b = vec![];
                if convert {
                    b.push(("convert", "Another format", PLAIN));
                }
                b.push((
                    "open",
                    if docs { "Open in Doc-Docs" } else { "Open it" },
                    GOOD,
                ));
                let a2 = a.clone();
                ask(
                    &a,
                    "Saved in Documents",
                    &format!(
                        "{name}\n\nThe note stays as it is.{}",
                        if convert {
                            " For Word, PDF and others, choose Another format."
                        } else {
                            ""
                        }
                    ),
                    &b,
                    move |r| {
                        if r == "convert" {
                            start(&a2, &["phosphor-convert", &path]);
                        } else if docs {
                            start(&a2, &["phosphor-doc-doc", &path]);
                        } else {
                            gtk::FileLauncher::new(Some(&gio::File::for_path(&path))).launch(
                                a2.front().as_ref(),
                                gio::Cancellable::NONE,
                                |_| {},
                            );
                        }
                    },
                );
            },
        );
    };
    if e.locked {
        ask(app, "The document won't be locked", "It's saved in Documents, where anyone using this PC as you can read it. The note itself stays locked.", &[("go", "Make the document", RISKY)], move |_| go());
    } else {
        go();
    }
}

// ---- welcome, Settings, About -----------------------------------------------------------------

pub fn welcome(app: &Shared) {
    app.set(|s| s.welcomed = true);
    if app.store.borrow().has_shared_pin() {
        return;
    }
    let d = adw::AlertDialog::new(
        Some("Welcome to Phosphor Notes"),
        Some("Your notes are plain files in Documents, in the folder Phosphor Notes. Nothing leaves this PC.\n\nYou can lock any note with a PIN, which encrypts it. Do you want to choose your Phosphor Notes PIN now? You can also do it later."),
    );
    d.add_response("later", "Later");
    d.add_response("now", "Choose a PIN");
    d.set_response_appearance("now", GOOD);
    d.set_close_response("later");
    let a = app.clone();
    d.connect_response(Some("now"), move |_, _| {
        let a2 = a.clone();
        set_shared(&a, move |_| a2.say("Your Phosphor Notes PIN is set."));
    });
    d.present(app.front().as_ref());
}

pub fn settings(app: &Shared) {
    let set = app.settings.borrow().clone();
    let d = adw::PreferencesDialog::builder()
        .title("Settings")
        .search_enabled(false)
        .build();
    let page = adw::PreferencesPage::new();

    let look = adw::PreferencesGroup::builder().title("Look").build();
    let r = adw::ComboRow::builder()
        .title("Theme")
        .model(&gtk::StringList::new(&LOOKS.map(|l| l.1)))
        .build();
    r.set_selected(LOOKS.iter().position(|l| l.0 == set.look).unwrap_or(0) as u32);
    let a = app.clone();
    r.connect_selected_notify(move |r| {
        a.set(|s| s.look = LOOKS[r.selected() as usize % LOOKS.len()].0.into());
        a.apply_look();
    });
    look.add(&r);
    page.add(&look);

    let lists = adw::PreferencesGroup::builder().title("Checklists").build();
    let r = adw::SwitchRow::builder()
        .title("New items go on top")
        .active(set.new_items_top)
        .build();
    let a = app.clone();
    r.connect_active_notify(move |r| a.set(|s| s.new_items_top = r.is_active()));
    lists.add(&r);
    let r = adw::SwitchRow::builder()
        .title("Move ticked items to the bottom")
        .subtitle("Off: they stay where they are")
        .active(set.done_apart)
        .build();
    let a = app.clone();
    r.connect_active_notify(move |r| {
        a.set(|s| s.done_apart = r.is_active());
        a.refresh();
    });
    lists.add(&r);
    page.add(&lists);

    let locks = adw::PreferencesGroup::builder().title("Locked notes").description("A PIN keeps out people at your desk or looking through your files. For a stolen laptop, use a long PIN or a passphrase, and full-disk encryption.").build();
    let has = app.store.borrow().has_shared_pin();
    let r = adw::ActionRow::builder()
        .title("Phosphor Notes PIN")
        .subtitle(if has {
            "Set. It can be changed, not shown"
        } else {
            "Not set yet"
        })
        .build();
    let b = gtk::Button::builder()
        .label(if has { "Change…" } else { "Choose…" })
        .valign(gtk::Align::Center)
        .build();
    let (a, d2) = (app.clone(), d.clone());
    b.connect_clicked(move |_| {
        d2.close();
        change_shared(&a);
    });
    r.add_suffix(&b);
    locks.add(&r);
    let r = adw::ActionRow::builder()
        .title("Lock again after")
        .subtitle(relock_name(set.relock_minutes))
        .build();
    let sc = gtk::Scale::with_range(
        gtk::Orientation::Horizontal,
        0.0,
        (RELOCK.len() - 1) as f64,
        1.0,
    );
    sc.set_width_request(190);
    sc.set_draw_value(false);
    sc.set_round_digits(0);
    (0..RELOCK.len()).for_each(|i| sc.add_mark(i as f64, gtk::PositionType::Bottom, None));
    sc.set_value(
        RELOCK
            .iter()
            .position(|m| *m == set.relock_minutes)
            .unwrap_or(2) as f64,
    );
    let (a, r2) = (app.clone(), r.clone());
    sc.connect_value_changed(move |s| {
        let m = RELOCK[(s.value().round() as usize).min(RELOCK.len() - 1)];
        r2.set_subtitle(&relock_name(m));
        a.set(|s| s.relock_minutes = m);
        a.relock_changed();
    });
    r.add_suffix(&sc);
    locks.add(&r);
    page.add(&locks);

    let del = adw::PreferencesGroup::builder().title("Deleting").build();
    let choices = [
        ("", "Ask the first time"),
        ("trash", "Trash, for 7 days"),
        ("shred", "Shred at once"),
    ];
    let r = adw::ComboRow::builder()
        .title("Delete means")
        .model(&gtk::StringList::new(&choices.map(|c| c.1)))
        .build();
    r.set_selected(choices.iter().position(|c| c.0 == set.delete).unwrap_or(0) as u32);
    let a = app.clone();
    r.connect_selected_notify(move |r| {
        a.set(|s| s.delete = choices[r.selected() as usize % 3].0.into())
    });
    del.add(&r);
    page.add(&del);

    let sys = adw::PreferencesGroup::builder().title("This PC").build();
    let dir = app.store.borrow().dir.clone();
    let r = adw::ActionRow::builder()
        .title("Your notes")
        .subtitle(glib::markup_escape_text(&dir.to_string_lossy()))
        .build();
    let b = gtk::Button::builder()
        .label("Open folder")
        .valign(gtk::Align::Center)
        .build();
    let a = app.clone();
    b.connect_clicked(move |_| {
        gtk::FileLauncher::new(Some(&gio::File::for_path(&dir))).launch(
            a.front().as_ref(),
            gio::Cancellable::NONE,
            |_| {},
        )
    });
    r.add_suffix(&b);
    sys.add(&r);
    if let Some(on) = shortcut_set() {
        let r = adw::SwitchRow::builder()
            .title("Shortcut for a new note")
            .subtitle("Super+Alt+N, from anywhere. GNOME keeps it with your custom shortcuts")
            .active(on)
            .build();
        r.connect_active_notify(|r| set_shortcut(r.is_active()));
        sys.add(&r);
    }
    let r = adw::ActionRow::builder()
        .title(format!("Version {VERSION}"))
        .subtitle("Asks your package manager. Notes itself never uses the network")
        .build();
    let b = gtk::Button::builder()
        .label("Check for updates")
        .valign(gtk::Align::Center)
        .build();
    let r2 = r.clone();
    let ready = Rc::new(Cell::new(false));
    let a = app.clone();
    b.connect_clicked(move |b| {
        if ready.get() {
            if !update_check::open_software() {
                a.say("To install it, run in a terminal: sudo dnf upgrade phosphor-notes");
            }
            return;
        }
        b.set_sensitive(false);
        r2.set_subtitle("Looking…");
        let (r, b, ready) = (r2.clone(), b.clone(), ready.clone());
        work(check_updates, move |answer| {
            b.set_sensitive(true);
            match answer {
                Ok(None) => r.set_subtitle("This is the newest version"),
                Ok(Some(v)) => {
                    r.set_subtitle(&format!(
                        "{v} is ready. Or: sudo dnf upgrade phosphor-notes"
                    ));
                    b.set_label("Open Software");
                    ready.set(true);
                }
                Err(e) => r.set_subtitle(&glib::markup_escape_text(&e)),
            }
        });
    });
    r.add_suffix(&b);
    sys.add(&r);
    page.add(&sys);
    d.add(&page);
    d.present(app.front().as_ref());
}

/// The suite's rule: the button agrees with the software manager, because both ask the
/// Phosphor repository. It installs nothing and needs no password.
fn check_updates() -> Result<Option<String>, String> {
    update_check::check("phosphor-notes")
}

// GNOME has no way for an app to ask for a shortcut on Rocky 10, so it goes where the ones
// you add in GNOME's Settings go (D22).
const KEYS: &str = "org.gnome.settings-daemon.plugins.media-keys";
const KEY_PATH: &str =
    "/org/gnome/settings-daemon/plugins/media-keys/custom-keybindings/phosphor-notes/";

fn shortcut_set() -> Option<bool> {
    gio::SettingsSchemaSource::default()?.lookup(KEYS, true)?;
    Some(
        gio::Settings::new(KEYS)
            .strv("custom-keybindings")
            .iter()
            .any(|s| s == KEY_PATH),
    )
}

fn set_shortcut(on: bool) {
    let s = gio::Settings::new(KEYS);
    let mut v: Vec<String> = s
        .strv("custom-keybindings")
        .iter()
        .map(|s| s.to_string())
        .filter(|s| s != KEY_PATH)
        .collect();
    let k = gio::Settings::with_path(&format!("{KEYS}.custom-keybinding"), KEY_PATH);
    if on {
        let _ = k.set_string("name", "New Phosphor note");
        let _ = k.set_string("command", "phosphor-notes --new");
        let _ = k.set_string("binding", "<Super><Alt>n");
        v.push(KEY_PATH.into());
    } else {
        ["name", "command", "binding"]
            .iter()
            .for_each(|x| k.reset(x));
    }
    let _ = s.set_strv("custom-keybindings", v);
}

pub fn keys(app: &Shared) {
    let (d, inside) = sheet("Keyboard shortcuts", 420);
    for (title, rows) in [
        (
            "On the board",
            &[
                ("C or Ctrl+N", "New note"),
                ("L", "New list"),
                ("/ or Ctrl+F", "Search"),
                ("J and K", "Next and previous note"),
                ("Enter", "Open"),
                ("F", "Pin or unpin"),
                ("E", "Archive, or put back"),
                ("Delete", "Delete"),
                ("Menu or Shift+F10", "Everything else for a note"),
            ][..],
        ),
        (
            "In a note",
            &[
                ("Ctrl+B, I, U", "Bold, italic, underline"),
                ("Ctrl+Shift+8", "Checklist on or off"),
                ("Alt+↑ and Alt+↓", "Move a list item"),
                ("Ctrl+Z, Ctrl+Shift+Z", "Undo, redo"),
                ("Ctrl+F", "Find in the note"),
                ("Esc", "Close; everything is saved"),
            ][..],
        ),
    ] {
        let g = adw::PreferencesGroup::builder().title(title).build();
        for (k, what) in rows {
            let r = adw::ActionRow::builder().title(*what).build();
            r.add_suffix(&text(k, "dim-label"));
            g.add(&r);
        }
        inside.append(&g);
    }
    d.present(app.front().as_ref());
}

pub fn about(app: &Shared) {
    let d = adw::AboutDialog::builder()
        .application_name("Phosphor Notes")
        .application_icon(APP_ID)
        .version(VERSION)
        .developer_name("Dennis Godowsky, a.k.a. Cate-Tech")
        .copyright("© 2026 Dennis Walter Godowsky")
        .license_type(gtk::License::Gpl30)
        .website("https://github.com/The-Cate-Tech/phosphor-notes")
        .issue_url("https://github.com/The-Cate-Tech/phosphor-notes/issues")
        .comments("Notes, checklists and sticky notes as plain files. No account, no cloud, no telemetry.")
        .build();
    d.add_acknowledgement_section(
        Some("Built with"),
        &[
            "GTK and libadwaita (LGPL)",
            "age, for locked notes (MIT or Apache-2.0)",
            "gtk-rs and serde (MIT or Apache-2.0)",
        ],
    );
    d.present(app.front().as_ref());
}
