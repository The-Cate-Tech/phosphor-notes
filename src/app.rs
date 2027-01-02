// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dennis Walter Godowsky
//! The running app: one process for the board, every open note and the
//! reminders, so two windows can never overwrite each other's work.

use crate::board::Board;
use crate::dialogs;
use crate::editor::Editor;
use crate::theme::Themer;
use adw::prelude::*;
use gtk::{gdk, gio, glib};
use phosphor_notes::lock::{self, Secret};
use phosphor_notes::note::{now, Note};
use phosphor_notes::settings::Settings;
use phosphor_notes::store::{self, Entry, Place, Store};
use phosphor_notes::{remind, APP_ID};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::{Duration, Instant};

pub type Shared = Rc<App>;

pub struct App {
    pub gapp: adw::Application,
    pub store: RefCell<Store>,
    pub settings: RefCell<Settings>,
    themer: RefCell<Option<Themer>>,
    pub board: RefCell<Option<Rc<Board>>>,
    pub editors: RefCell<HashMap<String, Rc<Editor>>>,
    relock: RefCell<HashMap<String, Instant>>,
    pub thumbs: RefCell<HashMap<String, gdk::Texture>>,
    hold: RefCell<Option<gio::ApplicationHoldGuard>>,
    /// Notification number -> note, for its buttons.
    rung: RefCell<HashMap<u32, String>>,
    snoozed: RefCell<Vec<(Instant, String)>>,
    watch: RefCell<Option<gio::FileMonitor>>,
    stale: Cell<bool>,
}

/// Slow work (encryption, big files) off the window's thread, the result back on it.
pub fn work<T: Send + 'static>(
    job: impl FnOnce() -> T + Send + 'static,
    done: impl FnOnce(T) + 'static,
) {
    glib::spawn_future_local(async move {
        if let Ok(v) = gio::spawn_blocking(job).await {
            done(v);
        }
    });
}

impl App {
    pub fn new(gapp: &adw::Application) -> Result<Shared, String> {
        let mut store = Store::open(&store::default_dir())?;
        store.empty_old_trash();
        let app = Rc::new(App {
            gapp: gapp.clone(),
            store: RefCell::new(store),
            settings: RefCell::new(Settings::load()),
            themer: RefCell::new(None),
            board: RefCell::default(),
            editors: RefCell::default(),
            relock: RefCell::default(),
            thumbs: RefCell::default(),
            hold: RefCell::default(),
            rung: RefCell::default(),
            snoozed: RefCell::default(),
            watch: RefCell::default(),
            stale: Cell::new(false),
        });
        *app.themer.borrow_mut() = Some(Themer::install());
        app.apply_look();
        let a = app.clone();
        adw::StyleManager::default().connect_dark_notify(move |_| {
            let a = a.clone();
            glib::idle_add_local_once(move || a.apply_look());
        });
        app.watch_folder();
        app.listen_for_buttons();
        let a = app.clone();
        glib::timeout_add_seconds_local(10, move || {
            a.tick();
            glib::ControlFlow::Continue
        });
        app.tick();
        app.keep_running();
        Ok(app)
    }

    pub fn apply_look(&self) {
        let look = self.settings.borrow().look.clone();
        if let Some(t) = self.themer.borrow().as_ref() {
            t.apply(&look);
        }
    }

    pub fn set(&self, change: impl FnOnce(&mut Settings)) {
        change(&mut self.settings.borrow_mut());
        self.settings.borrow().save();
    }

    pub fn entry(&self, file: &str) -> Option<Entry> {
        self.store.borrow().get(file).cloned()
    }

    pub fn show_board(self: &Rc<Self>) -> Rc<Board> {
        let have = self.board.borrow().clone();
        let new = have.is_none();
        let b = have.unwrap_or_else(|| {
            let b = Board::new(self);
            *self.board.borrow_mut() = Some(b.clone());
            b
        });
        b.refresh();
        b.win.present();
        if new {
            b.rest();
        }
        b
    }

    pub fn refresh(&self) {
        let b = self.board.borrow().clone();
        if let Some(b) = b {
            b.refresh();
        }
        self.keep_running();
    }

    pub fn say(&self, text: &str) {
        match self.board.borrow().as_ref() {
            Some(b) => b.toasts.add_toast(adw::Toast::new(text)),
            None => eprintln!("phosphor-notes: {text}"),
        }
    }

    /// Show the message of a failed step; pass the value of one that worked.
    pub fn ok<T>(&self, r: Result<T, String>) -> Option<T> {
        r.map_err(|e| self.say(&e)).ok()
    }

    /// The window a dialog belongs on.
    pub fn front(&self) -> Option<gtk::Window> {
        self.gapp
            .active_window()
            .or_else(|| self.board.borrow().as_ref().map(|b| b.win.clone().upcast()))
    }

    // ---- the folder ----------------------------------------------------------------

    fn watch_folder(self: &Rc<Self>) {
        let dir = gio::File::for_path(&self.store.borrow().dir);
        let Ok(m) =
            dir.monitor_directory(gio::FileMonitorFlags::WATCH_MOVES, gio::Cancellable::NONE)
        else {
            return;
        };
        let weak = Rc::downgrade(self);
        m.connect_changed(move |_, f, _, _| {
            let hidden = f
                .basename()
                .is_some_and(|n| n.to_string_lossy().starts_with('.'));
            let Some(a) = weak.upgrade().filter(|a| !hidden && !a.stale.replace(true)) else {
                return;
            };
            // One look for a burst of changes.
            glib::timeout_add_local_once(Duration::from_millis(600), move || {
                a.stale.set(false);
                a.reread();
            });
        });
        *self.watch.borrow_mut() = Some(m);
    }

    pub fn reread(self: &Rc<Self>) {
        let open: Vec<String> = self.editors.borrow().keys().cloned().collect();
        if self.store.borrow_mut().reload(&open) {
            self.refresh();
        }
    }

    // ---- opening notes -------------------------------------------------------------

    pub fn new_note(self: &Rc<Self>, note: Note) {
        let made = self.store.borrow_mut().create(note);
        if let Some(f) = self.ok(made) {
            self.open(&f, false);
        }
    }

    /// Open a note in the board's window, or in one of its own like a sticky note.
    pub fn open(self: &Rc<Self>, file: &str, own_window: bool) {
        let have = self.editors.borrow().get(file).cloned();
        if let Some(e) = have {
            if own_window && !e.own_window() {
                let a = self.clone();
                e.close_then(move |f| a.open(f, true));
            } else {
                e.present();
            }
            return;
        }
        let Some(e) = self.entry(file) else { return };
        if e.place == Place::Trash {
            dialogs::in_trash(self, &e);
            return;
        }
        if e.note.is_none() {
            let (a, f) = (self.clone(), file.to_string());
            dialogs::unlock(self, file, move || a.open(&f, own_window));
            return;
        }
        let ed = Editor::new(self, &e, own_window);
        self.editors.borrow_mut().insert(file.into(), ed.clone());
        self.touch(file);
        ed.present();
    }

    /// A note's file got another name.
    pub fn renamed(&self, old: &str, new: &str) {
        if old == new {
            return;
        }
        let mut m = self.editors.borrow_mut();
        if let Some(e) = m.remove(old) {
            e.set_file(new);
            m.insert(new.into(), e);
        }
        drop(m);
        let mut r = self.relock.borrow_mut();
        if let Some(t) = r.remove(old) {
            r.insert(new.into(), t);
        }
    }

    /// Close a note's editor if it is open, keeping what was typed.
    pub fn closed_then(&self, file: &str, then: impl FnOnce(&str) + 'static) {
        let e = self.editors.borrow().get(file).cloned();
        match e {
            Some(e) => e.close_then(then),
            None => then(file),
        }
    }

    /// Change a note that may or may not be open: color, pin, labels, reminder.
    pub fn change(self: &Rc<Self>, file: &str, f: impl FnOnce(&mut Note)) {
        let ed = self.editors.borrow().get(file).cloned();
        if let Some(ed) = ed {
            ed.change(f);
            return;
        }
        let Some(mut n) = self.entry(file).and_then(|e| e.note) else {
            self.say("Unlock the note first.");
            return;
        };
        f(&mut n);
        self.save(file, n, |_| {});
    }

    /// Write a note, encrypting it first if it is locked.
    pub fn save(self: &Rc<Self>, file: &str, note: Note, done: impl FnOnce(bool) + 'static) {
        self.write(file, note, false, done)
    }

    pub fn write(
        self: &Rc<Self>,
        file: &str,
        note: Note,
        draft: bool,
        done: impl FnOnce(bool) + 'static,
    ) {
        let Some(e) = self.entry(file) else {
            return done(false);
        };
        if !e.locked {
            let r = if draft {
                self.store.borrow_mut().save_draft(file, note)
            } else {
                self.store.borrow_mut().save(file, note)
            };
            let r = self.ok(r);
            if let Some(new) = &r {
                self.renamed(file, new);
                self.refresh();
            }
            return done(r.is_some());
        }
        let Some(secret) = e.secret else {
            return done(false);
        };
        let (text, s) = (note.write(), secret.clone());
        let (a, f, guard) = (self.clone(), file.to_string(), self.gapp.hold());
        work(
            move || lock::seal(text.as_bytes(), &s),
            move |r| {
                let r = r
                    .and_then(|sealed| a.store.borrow_mut().save_sealed(&f, note, secret, &sealed));
                let good = a.ok(r).is_some();
                a.refresh();
                done(good);
                drop(guard);
            },
        );
    }

    // ---- locks ---------------------------------------------------------------------

    /// The note was unlocked or used: start its minutes again.
    pub fn touch(&self, file: &str) {
        let m = self.settings.borrow().relock_minutes;
        let mut r = self.relock.borrow_mut();
        if m > 0 && self.store.borrow().get(file).is_some_and(|e| e.locked) {
            r.insert(
                file.into(),
                Instant::now() + Duration::from_secs(m as u64 * 60),
            );
        } else {
            r.remove(file);
        }
    }

    pub fn relock_changed(&self) {
        let open: Vec<String> = self
            .store
            .borrow()
            .notes
            .iter()
            .filter(|e| e.locked && e.note.is_some())
            .map(|e| e.file.clone())
            .collect();
        open.iter().for_each(|f| self.touch(f));
    }

    /// Lock it again now: save what was typed, close it, forget the PIN and the text.
    pub fn relock_now(self: &Rc<Self>, file: &str) {
        self.relock.borrow_mut().remove(file);
        let ed = self.editors.borrow().get(file).cloned();
        let a = self.clone();
        let forget = move |f: &str| {
            a.store.borrow_mut().relock(f);
            a.thumbs.borrow_mut().clear();
            a.refresh();
        };
        match ed {
            Some(e) => e.close_then(forget),
            None => forget(file),
        }
    }

    pub fn unlocked(self: &Rc<Self>, file: &str, text: Vec<u8>, secret: Secret) {
        let r = self.store.borrow_mut().unlocked(file, &text, secret);
        if self.ok(r).is_some() {
            self.touch(file);
            self.refresh();
        }
    }

    pub fn finish_lock(self: &Rc<Self>, file: &str, secret: Secret, shared: bool) {
        let ed = self.editors.borrow().get(file).cloned();
        let a = self.clone();
        let go = move |f: &str| {
            let f = f.to_string();
            let Some(note) = a
                .store
                .borrow()
                .to_lock(&f)
                .map_err(|e| a.not_locked(&e))
                .ok()
            else {
                return;
            };
            let (text, s) = (note.write(), secret.clone());
            work(
                move || lock::seal(text.as_bytes(), &s),
                move |r| {
                    let r = r.and_then(|sealed| {
                        a.store.borrow_mut().lock(&f, note, secret, &sealed, shared)
                    });
                    match r {
                        Ok(new) => {
                            a.store.borrow_mut().relock(&new);
                            a.thumbs.borrow_mut().clear();
                            a.say("Locked. The note is encrypted on this PC.");
                        }
                        Err(e) => a.not_locked(&e),
                    }
                    a.refresh();
                },
            );
        };
        match ed {
            Some(e) => e.close_then(go),
            None => go(file),
        }
    }

    /// Someone who believes a note is locked must not find out later that it isn't.
    fn not_locked(&self, why: &str) {
        let d = adw::AlertDialog::new(
            Some("The note is NOT locked"),
            Some(&format!(
                "{why}\n\nIt is still an ordinary, readable note. Try again."
            )),
        );
        d.add_response("ok", "OK");
        d.present(self.front().as_ref());
    }

    // ---- deleting ------------------------------------------------------------------

    pub fn delete(self: &Rc<Self>, file: &str) {
        let how = self.settings.borrow().delete.clone();
        let (a, f) = (self.clone(), file.to_string());
        match how.as_str() {
            "trash" => self.to(file, Place::Trash),
            "shred" => dialogs::confirm_shred(self, file, move || a.shred(&f)),
            _ => dialogs::first_delete(self, file),
        }
    }

    pub fn shred(self: &Rc<Self>, file: &str) {
        let ed = self.editors.borrow().get(file).cloned();
        if let Some(e) = ed {
            e.discard();
        }
        let r = self.store.borrow_mut().shred(file);
        if self.ok(r).is_some() {
            self.say("Shredded.");
        }
        self.refresh();
    }

    pub fn to(self: &Rc<Self>, file: &str, place: Place) {
        let ed = self.editors.borrow().get(file).cloned();
        let a = self.clone();
        let go = move |f: &str| {
            let f = f.to_string();
            let from = a.entry(&f).map(|e| e.place);
            let r = a.store.borrow_mut().put(&f, place);
            if a.ok(r).is_none() {
                return;
            }
            a.refresh();
            let (Some(from), Some(b)) = (from, a.board.borrow().clone()) else {
                return;
            };
            let t = adw::Toast::new(match place {
                Place::Board => "Back on the board",
                Place::Archive => "Archived",
                Place::Trash => "In Trash for 7 days",
            });
            if from != place {
                t.set_button_label(Some("Undo"));
                let a = a.clone();
                t.connect_button_clicked(move |_| {
                    let r = a.store.borrow_mut().put(&f, from);
                    a.ok(r);
                    a.refresh();
                });
            }
            b.toasts.add_toast(t);
        };
        match ed {
            Some(e) => e.close_then(go),
            None => go(file),
        }
    }

    // ---- reminders -----------------------------------------------------------------

    fn tick(self: &Rc<Self>) {
        let t = Instant::now();
        let over: Vec<String> = self
            .relock
            .borrow()
            .iter()
            .filter(|(_, at)| **at <= t)
            .map(|(f, _)| f.clone())
            .collect();
        over.iter().for_each(|f| self.relock_now(f));
        if let Ok(n) = glib::DateTime::now_local() {
            let due = self.store.borrow_mut().ring(&n);
            for (file, title, when) in due {
                let late = n.difference(&when).as_minutes() >= 2;
                self.notify(
                    &file,
                    &title,
                    &if late {
                        format!("Missed: {}", remind::say(&when))
                    } else {
                        remind::say(&when)
                    },
                );
            }
        }
        let mut again = vec![];
        self.snoozed.borrow_mut().retain(|(at, f)| {
            let ring = *at <= t;
            if ring {
                again.push(f.clone());
            }
            !ring
        });
        for f in again {
            if let Some(e) = self.entry(&f) {
                self.notify(&f, &e.heading(), "Snoozed reminder");
            }
        }
        self.keep_running();
    }

    /// A GNOME notification with the system's alarm sound. Straight to the
    /// desktop's notification service, because GTK's own have no sound.
    fn notify(self: &Rc<Self>, file: &str, title: &str, body: &str) {
        let Some(bus) = self.gapp.dbus_connection() else {
            return;
        };
        let hints = glib::VariantDict::new(None);
        hints.insert("desktop-entry", APP_ID);
        hints.insert("sound-name", "alarm-clock-elapsed");
        hints.insert("urgency", 2u8); // stays until it's answered
        let buttons = vec!["default", "Open", "snooze", "In 10 minutes", "done", "Done"];
        // Put together by hand: inside a Rust tuple the hints would become a variant in a variant.
        let args = glib::Variant::tuple_from_iter([
            "Phosphor Notes".to_variant(),
            0u32.to_variant(),
            APP_ID.to_variant(),
            title.to_variant(),
            glib::markup_escape_text(body).as_str().to_variant(),
            buttons.to_variant(),
            hints.end(),
            0i32.to_variant(),
        ]);
        let (a, f) = (Rc::downgrade(self), file.to_string());
        let plain = gio::Notification::new(title);
        plain.set_body(Some(body));
        plain.set_priority(gio::NotificationPriority::Urgent);
        bus.call(
            Some("org.freedesktop.Notifications"),
            "/org/freedesktop/Notifications",
            "org.freedesktop.Notifications",
            "Notify",
            Some(&args),
            Some(glib::VariantTy::new("(u)").unwrap()),
            gio::DBusCallFlags::NONE,
            -1,
            gio::Cancellable::NONE,
            move |r| match (r, a.upgrade()) {
                (Ok(v), Some(a)) => {
                    if let Some((id,)) = v.get::<(u32,)>() {
                        a.rung.borrow_mut().insert(id, f);
                    }
                }
                // A reminder must show, so the simpler kind then: no buttons, no sound.
                (Err(e), Some(a)) => {
                    eprintln!("phosphor-notes: {e}");
                    a.gapp.send_notification(None, &plain);
                }
                _ => {}
            },
        );
    }

    fn listen_for_buttons(self: &Rc<Self>) {
        let Some(bus) = self.gapp.dbus_connection() else {
            return;
        };
        let weak = Rc::downgrade(self);
        // Kept for the life of the app.
        let sub = bus.subscribe_to_signal(
            Some("org.freedesktop.Notifications"),
            Some("org.freedesktop.Notifications"),
            Some("ActionInvoked"),
            Some("/org/freedesktop/Notifications"),
            None,
            gio::DBusSignalFlags::NONE,
            move |s| {
                let (Some(a), Some((id, button))) =
                    (weak.upgrade(), s.parameters.get::<(u32, String)>())
                else {
                    return;
                };
                let Some(f) = a.rung.borrow_mut().remove(&id) else {
                    return;
                };
                match button.as_str() {
                    "snooze" => a
                        .snoozed
                        .borrow_mut()
                        .push((Instant::now() + Duration::from_secs(600), f)),
                    "default" => {
                        a.show_board();
                        a.open(&f, false);
                    }
                    _ => {}
                }
            },
        );
        std::mem::forget(sub);
    }

    /// Reminders have to ring with the window closed and after a restart, so while any
    /// is waiting the app stays in the background and starts with your session.
    fn keep_running(&self) {
        let need = self.store.borrow().has_reminders() || !self.snoozed.borrow().is_empty();
        let mut hold = self.hold.borrow_mut();
        if need && hold.is_none() {
            *hold = Some(self.gapp.hold());
        } else if !need {
            *hold = None;
        }
        let file = glib::user_config_dir().join(format!("autostart/{APP_ID}.desktop"));
        if need && !file.exists() {
            let exe = std::env::var_os("APPIMAGE")
                .map(PathBuf::from)
                .or_else(|| std::env::current_exe().ok())
                .unwrap_or_else(|| "phosphor-notes".into());
            let _ = file.parent().map(std::fs::create_dir_all);
            let text = format!("[Desktop Entry]\nType=Application\nName=Phosphor Notes reminders\nExec=\"{}\" --background\nIcon={APP_ID}\nX-GNOME-Autostart-enabled=true\nNoDisplay=true\n", exe.display());
            if let Err(e) = store::write_file(&file, text.as_bytes()) {
                eprintln!("phosphor-notes: reminders won't start with your session: {e}");
            }
        } else if !need && file.exists() {
            let _ = std::fs::remove_file(file);
        }
    }

    /// What is typed but not yet written, when the app is told to quit.
    pub fn flush(&self) {
        let all: Vec<Rc<Editor>> = self.editors.borrow().values().cloned().collect();
        for e in all {
            let Some(mut n) = e.unsaved() else { continue };
            n.changed = now();
            let f = e.file();
            let Some(en) = self.entry(&f) else { continue };
            let r = match (en.locked, en.secret) {
                (false, _) => self.store.borrow_mut().save(&f, n).map(|_| ()),
                (true, Some(s)) => lock::seal(n.write().as_bytes(), &s)
                    .and_then(|b| self.store.borrow_mut().save_sealed(&f, n, s, &b)),
                _ => Ok(()),
            };
            if let Err(e) = r {
                eprintln!("phosphor-notes: {e}");
            }
        }
    }

    // ---- pictures ------------------------------------------------------------------

    /// A photo scaled to `width`, decoded away from the window's thread and kept for next time.
    pub fn thumb(self: &Rc<Self>, file: &str, photo: &str, width: i32, to: &gtk::Picture) {
        let key = format!("{photo}@{width}");
        if let Some(t) = self.thumbs.borrow().get(&key) {
            to.set_paintable(Some(t));
            return;
        }
        let Some(e) = self.entry(file) else { return };
        let data = self.store.borrow().photo(&e, photo);
        let Ok(data) = data else { return };
        let (a, to) = (self.clone(), to.downgrade());
        work(
            move || pixels(&data, width),
            move |r| {
                let Some((bytes, w, h, stride, alpha)) = r else {
                    return;
                };
                let format = if alpha {
                    gdk::MemoryFormat::R8g8b8a8
                } else {
                    gdk::MemoryFormat::R8g8b8
                };
                let t: gdk::Texture =
                    gdk::MemoryTexture::new(w, h, format, &bytes, stride).upcast();
                if let Some(p) = to.upgrade() {
                    p.set_paintable(Some(&t));
                }
                a.thumbs.borrow_mut().insert(key, t);
            },
        );
    }
}

/// Decoded, turned the way the camera was held, and made smaller.
pub fn pixels(data: &[u8], width: i32) -> Option<(glib::Bytes, i32, i32, usize, bool)> {
    use gtk::gdk_pixbuf::{InterpType, PixbufLoader};
    let l = PixbufLoader::new();
    let wrote = l.write(data);
    let closed = l.close();
    wrote.and(closed).ok()?;
    let p = l.pixbuf()?;
    let p = p.apply_embedded_orientation().unwrap_or(p);
    let (w, h) = (p.width(), p.height());
    let p = if width > 0 && w > width {
        p.scale_simple(
            width,
            (h as i64 * width as i64 / w as i64).max(1) as i32,
            InterpType::Bilinear,
        )?
    } else {
        p
    };
    Some((
        p.read_pixel_bytes(),
        p.width(),
        p.height(),
        p.rowstride() as usize,
        p.has_alpha(),
    ))
}
