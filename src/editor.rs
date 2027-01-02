// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dennis Walter Godowsky
//! One open note, inside the board's window or in one of its own. The note in
//! memory is the truth; the widgets show it and report every change to it.

use crate::app::{App, Shared};
use crate::board::{button, chip, note_actions, note_menu, text};
use crate::dialogs;
use adw::prelude::*;
use gtk::{gdk, gio, glib};
use phosphor_notes::note::{now, Block, Item, Note};
use phosphor_notes::remind;
use phosphor_notes::rich::{self, Line, Style};
use phosphor_notes::store::Entry;
use phosphor_notes::APP_ID;
use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::rc::{Rc, Weak};
use std::time::{Duration, Instant};

enum Holder {
    Page(adw::NavigationPage),
    Window(adw::Window),
}

/// Where the cursor goes after the body is drawn again: block, item, character.
type Spot = (usize, Option<usize>, i32);

pub struct Editor {
    app: Weak<App>,
    file: RefCell<String>,
    note: RefCell<Note>,
    /// As it was last written.
    saved: RefCell<Note>,
    edited: Cell<bool>,
    writing: Cell<bool>,
    closed: Cell<bool>,
    drawing: Cell<bool>,
    timer: RefCell<Option<glib::SourceId>>,
    undo: RefCell<Vec<Note>>,
    redo: RefCell<Vec<Note>>,
    typed: Cell<Option<(Instant, usize)>>,
    photos: RefCell<Vec<String>>,
    pending: Cell<Option<Style>>,
    holder: RefCell<Option<Holder>>,
    paper: gtk::Box,
    title: gtk::TextView,
    body: gtk::Box,
    foot: gtk::Box,
    pics: gtk::FlowBox,
    views: RefCell<Vec<(usize, Option<usize>, gtk::TextView)>>,
    lock: gtk::Button,
    pin: gtk::ToggleButton,
    menu: gtk::MenuButton,
    undo_b: gtk::Button,
    redo_b: gtk::Button,
    find: gtk::SearchBar,
    find_text: gtk::SearchEntry,
    found: Cell<usize>,
    actions: RefCell<Option<gio::SimpleActionGroup>>,
}

/// Right after the current signal, before the next key is read.
fn soon(f: impl FnOnce() + 'static) {
    let mut f = Some(f);
    glib::idle_add_local_full(glib::Priority::HIGH, move || {
        if let Some(f) = f.take() {
            f();
        }
        glib::ControlFlow::Break
    });
}

const TAGS: [&str; 5] = ["h1", "h2", "b", "i", "u"];

fn add_tags(b: &gtk::TextBuffer) {
    b.create_tag(Some("h1"), &[("weight", &800i32), ("scale", &1.45f64)]);
    b.create_tag(Some("h2"), &[("weight", &700i32), ("scale", &1.2f64)]);
    b.create_tag(Some("b"), &[("weight", &700i32)]);
    b.create_tag(Some("i"), &[("style", &gtk::pango::Style::Italic)]);
    b.create_tag(Some("u"), &[("underline", &gtk::pango::Underline::Single)]);
    b.create_tag(
        Some("find"),
        &[("background", &"#f2b25c"), ("foreground", &"#111318")],
    );
}

fn put_text(b: &gtk::TextBuffer, text: &str) {
    b.set_text("");
    let lines = rich::parse(text);
    for (i, l) in lines.iter().enumerate() {
        let mut end = b.end_iter();
        for (s, st) in &l.runs {
            let mut tags = vec![];
            match l.heading {
                1 => tags.push("h1"),
                2 => tags.push("h2"),
                _ => {}
            }
            tags.extend(
                [(st.bold, "b"), (st.italic, "i"), (st.under, "u")]
                    .iter()
                    .filter(|t| t.0)
                    .map(|t| t.1),
            );
            b.insert_with_tags_by_name(&mut end, s, &tags);
        }
        if i + 1 < lines.len() {
            b.insert_with_tags_by_name(&mut end, "\n", &[]);
        }
    }
}

fn tag(b: &gtk::TextBuffer, name: &str) -> gtk::TextTag {
    b.tag_table().lookup(name).expect("tag")
}

fn style_at(b: &gtk::TextBuffer, it: &gtk::TextIter) -> Style {
    let on = |n| it.has_tag(&tag(b, n));
    Style {
        bold: on("b"),
        italic: on("i"),
        under: on("u"),
    }
}

fn get_text(b: &gtk::TextBuffer) -> String {
    let (h1, h2) = (tag(b, "h1"), tag(b, "h2"));
    let mut lines = vec![];
    let mut line = Line::default();
    let mut it = b.start_iter();
    let mut first = true;
    while !it.is_end() {
        let c = it.char();
        if c == '\n' {
            lines.push(std::mem::take(&mut line));
            first = true;
        } else {
            if first {
                line.heading = if it.has_tag(&h1) {
                    1
                } else if it.has_tag(&h2) {
                    2
                } else {
                    0
                };
                first = false;
            }
            line.push(c, style_at(b, &it));
        }
        it.forward_char();
    }
    lines.push(line);
    rich::write(&lines)
}

fn plain_view() -> gtk::TextView {
    let v = gtk::TextView::builder()
        .wrap_mode(gtk::WrapMode::WordChar)
        .accepts_tab(false)
        .hexpand(true)
        .build();
    v.buffer().set_enable_undo(false); // ours covers the whole note
                                       // GTK measures a text view with the width it had last, and a new one had none: its text
                                       // counts as empty, or as one letter per line. Measure again as soon as the width is known.
    v.connect_map(|v| {
        let seen = Cell::new((0, 0));
        v.add_tick_callback(move |v, _| {
            let (w, frames) = (v.width(), seen.get().1);
            if w != seen.get().0 {
                let n = v.pixels_below_lines();
                v.set_pixels_below_lines(n + 1);
                v.set_pixels_below_lines(n);
                v.queue_resize();
            }
            seen.set((w, frames + 1));
            if frames > 8 {
                glib::ControlFlow::Break
            } else {
                glib::ControlFlow::Continue
            }
        });
    });
    v
}

fn all_of(b: &gtk::TextBuffer) -> String {
    b.text(&b.start_iter(), &b.end_iter(), false).into()
}

impl Editor {
    pub fn new(app: &Shared, e: &Entry, own_window: bool) -> Rc<Editor> {
        let mut note = e.note.clone().unwrap_or_default();
        note.tidy();

        let head = adw::HeaderBar::new();
        head.set_show_title(false);
        let lock = button("changes-allow-symbolic", "");
        let pin = gtk::ToggleButton::builder()
            .icon_name("view-pin-symbolic")
            .tooltip_text("Pin to the top of the board")
            .build();
        pin.add_css_class("flat");
        let undo_b = button("edit-undo-symbolic", "Undo");
        let redo_b = button("edit-redo-symbolic", "Redo");
        for w in [
            lock.upcast_ref::<gtk::Widget>(),
            pin.upcast_ref(),
            undo_b.upcast_ref(),
            redo_b.upcast_ref(),
        ] {
            head.pack_start(w);
        }
        let menu = gtk::MenuButton::builder()
            .icon_name("view-more-symbolic")
            .tooltip_text("More")
            .build();
        head.pack_end(&menu);
        let bell = button("alarm-symbolic", "Remind me…");
        bell.set_action_name(Some("note.reminder"));
        head.pack_end(&bell);

        let find_text = gtk::SearchEntry::builder()
            .placeholder_text("Find in this note")
            .width_chars(28)
            .build();
        let find = gtk::SearchBar::builder()
            .child(&find_text)
            .show_close_button(true)
            .build();
        find.connect_entry(&find_text);

        let title = plain_view();
        title.add_css_class("note-title");
        title.update_property(&[gtk::accessible::Property::Label("Title")]);
        let hint = text("Title", "note-title");
        hint.set_opacity(0.35);
        hint.set_can_target(false);
        let title_over = gtk::Overlay::new();
        title_over.set_child(Some(&title));
        title_over.add_overlay(&hint);
        title_over.set_measure_overlay(&hint, true);
        let h = hint.clone();
        title
            .buffer()
            .connect_changed(move |b| h.set_visible(b.char_count() == 0));

        let body = gtk::Box::new(gtk::Orientation::Vertical, 6);
        body.add_css_class("note-body");
        body.set_vexpand(true);
        let pics = gtk::FlowBox::builder()
            .selection_mode(gtk::SelectionMode::None)
            .column_spacing(8)
            .row_spacing(8)
            .max_children_per_line(4)
            .build();
        let foot = gtk::Box::new(gtk::Orientation::Vertical, 8);
        let inside = gtk::Box::new(gtk::Orientation::Vertical, 10);
        inside.append(&title_over);
        inside.append(&pics);
        inside.append(&body);
        inside.append(&foot);
        let side = if own_window { 14 } else { 22 };
        inside.set_margin_start(side);
        inside.set_margin_end(side);
        inside.set_margin_bottom(14);
        let clamp = adw::Clamp::builder()
            .maximum_size(760)
            .child(&inside)
            .build();
        let scroll = gtk::ScrolledWindow::builder()
            .child(&clamp)
            .hscrollbar_policy(gtk::PolicyType::Never)
            .vexpand(true)
            .build();

        let bar = gtk::Box::new(gtk::Orientation::Horizontal, 2);
        bar.add_css_class("toolbar");
        let bar_scroll = gtk::ScrolledWindow::builder()
            .child(&bar)
            .vscrollbar_policy(gtk::PolicyType::Never)
            .hscrollbar_policy(gtk::PolicyType::External)
            .build();

        let view = adw::ToolbarView::new();
        view.add_top_bar(&head);
        view.add_top_bar(&find);
        view.set_content(Some(&scroll));
        view.add_bottom_bar(&bar_scroll);
        view.set_vexpand(true);
        let paper = gtk::Box::new(gtk::Orientation::Vertical, 0);
        paper.append(&view);

        let ed = Rc::new(Editor {
            app: Rc::downgrade(app),
            file: RefCell::new(e.file.clone()),
            photos: RefCell::new(note.photos.clone()),
            saved: RefCell::new(note.clone()),
            note: RefCell::new(note),
            edited: Cell::new(false),
            writing: Cell::new(false),
            closed: Cell::new(false),
            drawing: Cell::new(false),
            timer: RefCell::default(),
            undo: RefCell::default(),
            redo: RefCell::default(),
            typed: Cell::new(None),
            pending: Cell::new(None),
            holder: RefCell::default(),
            paper: paper.clone(),
            title: title.clone(),
            body,
            foot,
            pics,
            views: RefCell::default(),
            lock: lock.clone(),
            pin: pin.clone(),
            menu,
            undo_b: undo_b.clone(),
            redo_b: redo_b.clone(),
            find: find.clone(),
            find_text: find_text.clone(),
            found: Cell::new(0),
            actions: RefCell::default(),
        });

        // The bar at the bottom
        for (n, icon, label, tip) in [
            ("h1", "", "H1", "Heading 1"),
            ("h2", "", "H2", "Heading 2"),
            ("b", "format-text-bold-symbolic", "", "Bold (Ctrl+B)"),
            ("i", "format-text-italic-symbolic", "", "Italic (Ctrl+I)"),
            (
                "u",
                "format-text-underline-symbolic",
                "",
                "Underline (Ctrl+U)",
            ),
            ("", "edit-clear-all-symbolic", "", "Clear formatting"),
        ] {
            let b = if icon.is_empty() {
                gtk::Button::with_label(label)
            } else {
                gtk::Button::from_icon_name(icon)
            };
            b.add_css_class("flat");
            b.set_tooltip_text(Some(tip));
            b.set_focus_on_click(false);
            let me = Rc::downgrade(&ed);
            b.connect_clicked(move |_| {
                if let Some(e) = me.upgrade() {
                    e.format(n);
                }
            });
            bar.append(&b);
        }
        bar.append(&gtk::Separator::new(gtk::Orientation::Vertical));
        for (action, icon, tip) in [
            (
                "note.list",
                "checkbox-checked-symbolic",
                "Checklist on or off (Ctrl+Shift+8)",
            ),
            ("note.photo", "camera-photo-symbolic", "Add photos…"),
            ("note.color", "preferences-color-symbolic", "Color…"),
            ("note.labels", "starred-symbolic", "Labels…"),
        ] {
            let b = button(icon, tip);
            b.set_action_name(Some(action));
            bar.append(&b);
        }

        let me = Rc::downgrade(&ed);
        title.buffer().connect_changed(move |b| {
            let Some(e) = me.upgrade().filter(|e| !e.drawing.get()) else {
                return;
            };
            let t = all_of(b);
            if t.contains('\n') {
                // Lines pasted into the title become one.
                let me = Rc::downgrade(&e);
                soon(move || {
                    if let Some(e) = me.upgrade() {
                        e.title
                            .buffer()
                            .set_text(&t.split_whitespace().collect::<Vec<_>>().join(" "));
                    }
                });
                return;
            }
            e.step(usize::MAX);
            e.note.borrow_mut().title = t;
            e.after();
        });
        let click = |b: &gtk::Button, f: fn(&Rc<Editor>)| {
            let me = Rc::downgrade(&ed);
            b.connect_clicked(move |_| {
                if let Some(e) = me.upgrade() {
                    f(&e);
                }
            });
        };
        click(&undo_b, |e| e.go_back(false));
        click(&redo_b, |e| e.go_back(true));
        lock.set_action_name(Some("note.lock"));
        let me = Rc::downgrade(&ed);
        pin.connect_toggled(move |p| {
            if let Some(e) = me.upgrade().filter(|e| !e.drawing.get()) {
                let on = p.is_active();
                e.change(|n| n.pinned = on);
            }
        });
        let me = Rc::downgrade(&ed);
        find_text.connect_search_changed(move |_| {
            if let Some(e) = me.upgrade() {
                e.found.set(0);
                e.mark_found(false);
            }
        });
        let me = Rc::downgrade(&ed);
        find_text.connect_activate(move |_| {
            if let Some(e) = me.upgrade() {
                e.mark_found(true);
            }
        });
        let me = Rc::downgrade(&ed);
        find.connect_search_mode_enabled_notify(move |b| {
            if let Some(e) = me.upgrade().filter(|_| !b.is_search_mode()) {
                e.find_text.set_text("");
                e.mark_found(false);
            }
        });
        let k = gtk::EventControllerKey::new();
        k.set_propagation_phase(gtk::PropagationPhase::Capture);
        let me = Rc::downgrade(&ed);
        k.connect_key_pressed(move |_, key, _, _| {
            let Some(e) = me.upgrade() else {
                return glib::Propagation::Proceed;
            };
            let b = e.title.buffer();
            let next = matches!(key, gdk::Key::Return | gdk::Key::KP_Enter)
                || (key == gdk::Key::Down && b.cursor_position() == b.char_count());
            let first = e.views.borrow().first().map(|v| v.2.clone());
            match first.filter(|_| next) {
                Some(v) => {
                    v.grab_focus();
                    glib::Propagation::Stop
                }
                None if next => glib::Propagation::Stop,
                None => glib::Propagation::Proceed,
            }
        });
        title.add_controller(k);
        ed.keys();
        ed.set_actions();

        // Where it lives
        let board = app.board.borrow().clone();
        let holder = match board.filter(|_| !own_window) {
            Some(_) => {
                let p = adw::NavigationPage::builder()
                    .child(&paper)
                    .title("Note")
                    .build();
                let me = Rc::downgrade(&ed);
                p.connect_hidden(move |_| {
                    if let Some(e) = me.upgrade() {
                        e.finish(|_| {});
                    }
                });
                Holder::Page(p)
            }
            None => {
                let w = adw::Window::builder()
                    .application(&app.gapp)
                    .content(&paper)
                    .default_width(380)
                    .default_height(440)
                    .width_request(300)
                    .height_request(240)
                    .icon_name(APP_ID)
                    .build();
                let me = Rc::downgrade(&ed);
                w.connect_close_request(move |_| {
                    if let Some(e) = me.upgrade() {
                        e.finish(|_| {});
                    }
                    glib::Propagation::Proceed
                });
                Holder::Window(w)
            }
        };
        *ed.holder.borrow_mut() = Some(holder);
        ed.draw(None);
        ed
    }

    // ---- outside -------------------------------------------------------------------

    pub fn file(&self) -> String {
        self.file.borrow().clone()
    }

    pub fn set_file(self: &Rc<Self>, new: &str) {
        *self.file.borrow_mut() = new.into();
        self.set_actions();
    }

    pub fn own_window(&self) -> bool {
        matches!(*self.holder.borrow(), Some(Holder::Window(_)))
    }

    pub fn present(self: &Rc<Self>) {
        let Some(app) = self.app.upgrade() else {
            return;
        };
        match self.holder.borrow().as_ref() {
            Some(Holder::Window(w)) => w.present(),
            Some(Holder::Page(p)) => {
                if let Some(b) = app.board.borrow().as_ref() {
                    if b.nav.visible_page().as_ref() != Some(p) {
                        b.nav.push(p);
                    }
                    b.win.present();
                }
            }
            None => {}
        }
        let n = self.note.borrow();
        if n.is_empty() {
            if n.has_list() {
                self.title.grab_focus();
            } else if let Some(v) = self.views.borrow().first() {
                v.2.grab_focus();
            }
        } else if let Some(v) = self.views.borrow().iter().rfind(|v| v.1.is_none()) {
            // On at the end of the text. In a list, nothing is picked for you.
            v.2.buffer().place_cursor(&v.2.buffer().end_iter());
            v.2.grab_focus();
        } else {
            self.menu.grab_focus();
        }
    }

    /// What was typed and isn't on disk yet.
    pub fn unsaved(&self) -> Option<Note> {
        let n = self.note.borrow().clone();
        (!self.closed.get() && n != *self.saved.borrow()).then_some(n)
    }

    /// Change the note from a dialog or a menu.
    pub fn change(self: &Rc<Self>, f: impl FnOnce(&mut Note)) {
        f(&mut self.note.borrow_mut());
        self.after();
        self.draw_frame();
        self.save_soon(10);
    }

    pub fn close(self: &Rc<Self>) {
        self.close_then(|_| {});
    }

    /// Close it, and go on once everything typed is on disk. Closing can rename the
    /// file, so `then` gets the name it has now: never use an older one.
    pub fn close_then(self: &Rc<Self>, then: impl FnOnce(&str) + 'static) {
        self.finish(then);
        self.leave();
    }

    pub fn discard(self: &Rc<Self>) {
        self.closed.set(true);
        if let Some(t) = self.timer.borrow_mut().take() {
            t.remove();
        }
        if let Some(a) = self.app.upgrade() {
            a.editors.borrow_mut().remove(&self.file());
        }
        self.leave();
    }

    fn leave(&self) {
        let Some(app) = self.app.upgrade() else {
            return;
        };
        // Taken out first: leaving calls back into this editor.
        let h = self.holder.borrow_mut().take();
        match h {
            Some(Holder::Window(w)) => w.close(),
            Some(Holder::Page(p)) => {
                let b = app.board.borrow().clone();
                if let Some(b) = b.filter(|b| b.nav.visible_page().as_ref() == Some(&p)) {
                    b.nav.pop();
                }
            }
            None => {}
        }
    }

    fn finish(self: &Rc<Self>, then: impl FnOnce(&str) + 'static) {
        let Some(app) = self.app.upgrade() else {
            return;
        };
        if self.closed.get() {
            return then(&self.file());
        }
        if let Some(t) = self.timer.borrow_mut().take() {
            t.remove();
        }
        let mut n = self.note.borrow().clone();
        let me = self.clone();
        let tidy_photos = move |app: &Shared| {
            let kept = me.note.borrow().photos.clone();
            me.photos
                .borrow()
                .iter()
                .filter(|p| !kept.contains(p))
                .for_each(|p| app.store.borrow().drop_photo(p));
        };
        let locked = app.entry(&self.file()).is_some_and(|e| e.locked);
        if n.is_empty() && !locked {
            // Opened by mistake, or emptied: no file full of nothing.
            self.closed.set(true);
            app.editors.borrow_mut().remove(&self.file());
            tidy_photos(&app);
            let gone = app.store.borrow_mut().shred(&self.file());
            app.ok(gone);
            app.refresh();
            return;
        }
        if !self.edited.get() {
            self.closed.set(true);
            app.editors.borrow_mut().remove(&self.file());
            app.refresh();
            return then(&self.file());
        }
        if n != *self.saved.borrow() {
            n.changed = now();
        }
        // Items left empty at the end of a list aren't worth keeping.
        for b in n.blocks.iter_mut() {
            if let Block::List(l) = b {
                l.retain(|i| !i.text.trim().is_empty());
            }
        }
        n.tidy();
        let (a, me) = (app.clone(), self.clone());
        app.save(&self.file(), n, move |good| {
            if good {
                tidy_photos(&a);
                then(&me.file());
            }
        });
        self.closed.set(true);
        app.editors.borrow_mut().remove(&self.file());
    }

    // ---- saving --------------------------------------------------------------------

    /// Something changed: show it in the buttons, and write it when the typing pauses.
    fn after(self: &Rc<Self>) {
        self.edited.set(true);
        self.undo_b.set_sensitive(!self.undo.borrow().is_empty());
        self.redo_b.set_sensitive(!self.redo.borrow().is_empty());
        let locked = self.app.upgrade().is_some_and(|a| {
            a.touch(&self.file());
            a.entry(&self.file()).is_some_and(|e| e.locked)
        });
        // Encrypting takes about a second of one core, so locked notes wait for a longer pause.
        self.save_soon(if locked { 2500 } else { 900 });
    }

    fn save_soon(self: &Rc<Self>, ms: u64) {
        if self.closed.get() {
            return;
        }
        if let Some(t) = self.timer.borrow_mut().take() {
            t.remove();
        }
        let me = Rc::downgrade(self);
        *self.timer.borrow_mut() = Some(glib::timeout_add_local_once(
            Duration::from_millis(ms),
            move || {
                let Some(e) = me.upgrade() else { return };
                e.timer.borrow_mut().take();
                let Some(app) = e.app.upgrade().filter(|_| !e.closed.get()) else {
                    return;
                };
                if e.writing.get() {
                    return e.save_soon(500);
                }
                let Some(mut n) = e.unsaved() else { return };
                n.changed = now();
                e.note.borrow_mut().changed = n.changed.clone();
                e.writing.set(true);
                let (e2, n2) = (e.clone(), n.clone());
                app.write(&e.file(), n, true, move |good| {
                    e2.writing.set(false);
                    if good {
                        *e2.saved.borrow_mut() = n2;
                        e2.draw_foot();
                    }
                });
            },
        ));
    }

    // ---- undo ----------------------------------------------------------------------

    /// Remember the note as it is before a change. Typing in one place counts as one
    /// step until there's a pause. `place` 0: a change that always stands alone.
    fn step(&self, place: usize) {
        let t = Instant::now();
        let same = place > 0
            && self
                .typed
                .get()
                .is_some_and(|(at, p)| p == place && t - at < Duration::from_millis(1200));
        self.typed.set((place > 0).then_some((t, place)));
        if !same {
            let mut u = self.undo.borrow_mut();
            u.push(self.note.borrow().clone());
            if u.len() > 200 {
                u.remove(0);
            }
        }
        self.redo.borrow_mut().clear();
    }

    fn go_back(self: &Rc<Self>, forward: bool) {
        let (from, to) = if forward {
            (&self.redo, &self.undo)
        } else {
            (&self.undo, &self.redo)
        };
        let Some(old) = from.borrow_mut().pop() else {
            return;
        };
        let mut now = self.note.borrow_mut();
        to.borrow_mut().push(now.clone());
        now.title = old.title;
        now.blocks = old.blocks;
        now.photos = old.photos;
        drop(now);
        self.typed.set(None);
        let at = self.cursor();
        self.draw(at);
        self.after();
    }

    fn cursor(&self) -> Option<Spot> {
        self.views
            .borrow()
            .iter()
            .find(|v| v.2.has_focus())
            .map(|(b, i, v)| (*b, *i, v.buffer().cursor_position()))
    }

    // ---- drawing -------------------------------------------------------------------

    fn set_actions(self: &Rc<Self>) {
        let Some(app) = self.app.upgrade() else {
            return;
        };
        let g = note_actions(&app, &self.paper, &self.file());
        let add = |name: &str, f: fn(&Rc<Editor>)| {
            let a = gio::SimpleAction::new(name, None);
            let me = Rc::downgrade(self);
            a.connect_activate(move |_, _| {
                if let Some(e) = me.upgrade() {
                    f(&e);
                }
            });
            g.add_action(&a);
        };
        add("list", |e| {
            e.structure(|n| n.toggle_list(), None);
        });
        add("untick", |e| {
            let f = |n: &mut Note| {
                n.blocks.iter_mut().for_each(|b| {
                    if let Block::List(l) = b {
                        l.iter_mut().for_each(|i| i.done = false)
                    }
                })
            };
            e.structure(f, None);
        });
        add("clear-ticked", |e| {
            let f = |n: &mut Note| {
                n.blocks.iter_mut().for_each(|b| {
                    if let Block::List(l) = b {
                        l.retain(|i| !i.done)
                    }
                });
                n.tidy();
            };
            e.structure(f, None);
        });
        add("find", |e| {
            e.find.set_search_mode(true);
            e.find_text.grab_focus();
        });
        add("photo", |e| {
            let Some(app) = e.app.upgrade() else { return };
            let me = e.clone();
            dialogs::pick_photos(&app, move |p| me.add_photos(&p));
        });
        *self.actions.borrow_mut() = Some(g);
    }

    /// A change to the note's shape: one undo step, then draw it.
    fn structure(self: &Rc<Self>, f: impl FnOnce(&mut Note), at: Option<Spot>) {
        self.step(0);
        f(&mut self.note.borrow_mut());
        self.draw(at);
        self.after();
    }

    /// Color, pin, lock and menu.
    fn draw_frame(self: &Rc<Self>) {
        let Some(app) = self.app.upgrade() else {
            return;
        };
        let was = self.drawing.replace(true);
        let n = self.note.borrow().clone();
        self.paper.set_css_classes(&["paper"]);
        if !n.color.is_empty() {
            self.paper.add_css_class(&format!("c-{}", n.color));
        }
        self.pin.set_active(n.pinned);
        if let Some(mut e) = app.entry(&self.file()) {
            self.lock.set_icon_name(if e.locked {
                "changes-prevent-symbolic"
            } else {
                "changes-allow-symbolic"
            });
            self.lock.set_tooltip_text(Some(if e.locked {
                "Lock again now"
            } else {
                "Not locked. Lock with a PIN…"
            }));
            e.note = Some(n.clone());
            self.menu.set_menu_model(Some(&note_menu(&e, true)));
        }
        if let Some(Holder::Window(w)) = self.holder.borrow().as_ref() {
            w.set_title(Some(&n.heading()));
        }
        self.drawing.set(was);
        self.draw_foot();
    }

    fn draw_foot(&self) {
        while let Some(c) = self.foot.first_child() {
            self.foot.remove(&c);
        }
        let n = self.note.borrow();
        let chips = gtk::FlowBox::builder()
            .selection_mode(gtk::SelectionMode::None)
            .column_spacing(6)
            .row_spacing(6)
            .max_children_per_line(10)
            .halign(gtk::Align::Start)
            .build();
        if let Some(r) = &n.reminder {
            let c = chip("alarm-symbolic", &r.label());
            if r.over() {
                c.add_css_class("over");
            }
            chips.append(&c);
        }
        n.labels.iter().for_each(|l| chips.append(&chip("", l)));
        if chips.first_child().is_some() {
            self.foot.append(&chips);
        }
        if let Ok(t) = glib::DateTime::from_iso8601(&n.changed, Some(&glib::TimeZone::local())) {
            self.foot.append(&text(
                &format!("Edited {}", remind::say(&t).replacen("Today", "today", 1)),
                "dim-label",
            ));
        }
    }

    fn draw(self: &Rc<Self>, at: Option<Spot>) {
        let Some(app) = self.app.upgrade() else {
            return;
        };
        self.drawing.set(true);
        let n = self.note.borrow().clone();
        if all_of(&self.title.buffer()) != n.title {
            self.title.buffer().set_text(&n.title);
        }
        while let Some(c) = self.body.first_child() {
            self.body.remove(&c);
        }
        self.views.borrow_mut().clear();
        let apart = app.settings.borrow().done_apart;
        for (bi, b) in n.blocks.iter().enumerate() {
            match b {
                Block::Text(t) => {
                    let v = self.text_block(bi, t);
                    if n.blocks.len() == 1 {
                        v.set_vexpand(true);
                    }
                    self.body.append(&v);
                }
                Block::List(items) => {
                    let list = gtk::Box::new(gtk::Orientation::Vertical, 1);
                    for (ii, i) in items.iter().enumerate().filter(|x| !apart || !x.1.done) {
                        list.append(&self.item_row(bi, ii, i));
                    }
                    self.body.append(&list);
                    let more = gtk::Box::new(gtk::Orientation::Horizontal, 6);
                    let plus = gtk::Button::builder()
                        .child(
                            &adw::ButtonContent::builder()
                                .icon_name("list-add-symbolic")
                                .label("Add item")
                                .build(),
                        )
                        .build();
                    plus.add_css_class("flat");
                    let me = Rc::downgrade(self);
                    plus.connect_clicked(move |_| {
                        if let Some(e) = me.upgrade() {
                            e.add_item(bi);
                        }
                    });
                    more.append(&plus);
                    if bi + 1 == n.blocks.len() {
                        let t = gtk::Button::with_label("Add text below");
                        t.add_css_class("flat");
                        t.add_css_class("dim-label");
                        let me = Rc::downgrade(self);
                        t.connect_clicked(move |_| {
                            if let Some(e) = me.upgrade() {
                                e.structure(
                                    |n| n.blocks.push(Block::Text(String::new())),
                                    Some((bi + 1, None, 0)),
                                );
                            }
                        });
                        more.append(&t);
                    }
                    self.body.append(&more);
                    let ticked = items.iter().filter(|i| i.done).count();
                    if apart && ticked > 0 {
                        let list = gtk::Box::new(gtk::Orientation::Vertical, 1);
                        for (ii, i) in items.iter().enumerate().filter(|x| x.1.done) {
                            list.append(&self.item_row(bi, ii, i));
                        }
                        let x = gtk::Expander::builder()
                            .label(format!("Ticked items ({ticked})"))
                            .expanded(true)
                            .child(&list)
                            .margin_top(4)
                            .build();
                        self.body.append(&x);
                    }
                }
            }
        }
        self.pics.remove_all();
        self.pics.set_visible(!n.photos.is_empty());
        for p in &n.photos {
            self.pics.append(&self.picture(&app, p));
        }
        self.drawing.set(false);
        self.draw_frame();
        self.undo_b.set_sensitive(!self.undo.borrow().is_empty());
        self.redo_b.set_sensitive(!self.redo.borrow().is_empty());
        if let Some((b, i, c)) = at {
            let v = {
                let vs = self.views.borrow();
                vs.iter()
                    .find(|v| (v.0, v.1) == (b, i))
                    .or_else(|| vs.iter().find(|v| v.0 == b))
                    .map(|v| v.2.clone())
            };
            if let Some(v) = v {
                let buf = v.buffer();
                let c = if c < 0 {
                    buf.char_count()
                } else {
                    c.min(buf.char_count())
                };
                buf.place_cursor(&buf.iter_at_offset(c));
                // At once, so the next key already lands in the right place.
                v.grab_focus();
            }
        }
    }

    // ---- text ----------------------------------------------------------------------

    fn text_block(self: &Rc<Self>, bi: usize, t: &str) -> gtk::TextView {
        let v = plain_view();
        v.set_pixels_below_lines(3);
        v.set_top_margin(2);
        v.update_property(&[gtk::accessible::Property::Label("Note text")]);
        let b = v.buffer();
        add_tags(&b);
        put_text(&b, t);
        // What is typed looks like the character before it, or like the button just pressed.
        let me = Rc::downgrade(self);
        let start: Rc<Cell<i32>> = Rc::default();
        let s = start.clone();
        b.connect_insert_text(move |_, it, _| s.set(it.offset()));
        b.connect_closure(
            "insert-text",
            true,
            glib::closure_local!(move |b: gtk::TextBuffer,
                                       end: gtk::TextIter,
                                       _t: &str,
                                       _n: i32| {
                let Some(e) = me.upgrade().filter(|e| !e.drawing.get()) else {
                    return;
                };
                let from = b.iter_at_offset(start.get());
                let mut prev = from;
                let has = !from.starts_line() && prev.backward_char();
                let st = e.pending.take().unwrap_or(if has {
                    style_at(&b, &prev)
                } else {
                    Style::default()
                });
                for (n, on) in [("b", st.bold), ("i", st.italic), ("u", st.under)] {
                    if on {
                        b.apply_tag_by_name(n, &from, &end)
                    } else {
                        b.remove_tag_by_name(n, &from, &end)
                    }
                }
                // A heading is one line: the rest of it follows, the next line doesn't.
                for n in ["h1", "h2"] {
                    let on = has && prev.has_tag(&tag(&b, n));
                    b.remove_tag_by_name(n, &from, &end);
                    if on {
                        let mut stop = from;
                        if !stop.ends_line() {
                            stop.forward_to_line_end();
                        }
                        b.apply_tag_by_name(
                            n,
                            &from,
                            &if stop.offset() < end.offset() {
                                stop
                            } else {
                                end
                            },
                        );
                    }
                }
            }),
        );
        let me = Rc::downgrade(self);
        b.connect_changed(move |b| {
            let Some(e) = me.upgrade().filter(|e| !e.drawing.get()) else {
                return;
            };
            // After the tags are right.
            let b = b.clone();
            e.step(bi + 1);
            soon(move || e.read_block(bi, &b));
        });
        let me = Rc::downgrade(self);
        b.connect_mark_set(move |_, _, m| {
            if m.name().as_deref() == Some("insert") {
                if let Some(e) = me.upgrade() {
                    e.pending.set(None);
                }
            }
        });
        self.views.borrow_mut().push((bi, None, v.clone()));
        v
    }

    fn read_block(self: &Rc<Self>, bi: usize, b: &gtk::TextBuffer) {
        let ours = self
            .views
            .borrow()
            .iter()
            .any(|v| v.0 == bi && v.2.buffer() == *b);
        if !ours || self.closed.get() {
            return;
        }
        let t = get_text(b);
        if let Some(Block::Text(old)) = self.note.borrow_mut().blocks.get_mut(bi) {
            *old = t;
        }
        self.after();
    }

    fn format(self: &Rc<Self>, what: &str) {
        let Some((bi, v)) = self
            .views
            .borrow()
            .iter()
            .find(|v| v.1.is_none() && v.2.has_focus())
            .map(|v| (v.0, v.2.clone()))
        else {
            if let Some(a) = self.app.upgrade() {
                a.say("Click into the text first. List items are plain text.");
            }
            return;
        };
        let b = v.buffer();
        let (mut s, mut e) = b.selection_bounds().unwrap_or_else(|| {
            let c = b.iter_at_offset(b.cursor_position());
            (c, c)
        });
        let picked = s != e;
        if matches!(what, "b" | "i" | "u") && !picked {
            let mut prev = s;
            let at = !s.starts_line() && prev.backward_char();
            let mut st = self.pending.get().unwrap_or(if at {
                style_at(&b, &prev)
            } else {
                Style::default()
            });
            match what {
                "b" => st.bold = !st.bold,
                "i" => st.italic = !st.italic,
                _ => st.under = !st.under,
            }
            self.pending.set(Some(st));
            return;
        }
        self.step(0);
        if what.starts_with('h') || (what.is_empty() && !picked) {
            s.set_line_offset(0);
            if !e.ends_line() {
                e.forward_to_line_end();
            }
        }
        match what {
            "" => TAGS.iter().for_each(|t| b.remove_tag_by_name(t, &s, &e)),
            "h1" | "h2" => {
                let had = s.has_tag(&tag(&b, what));
                TAGS[..2]
                    .iter()
                    .for_each(|t| b.remove_tag_by_name(t, &s, &e));
                if !had {
                    b.apply_tag_by_name(what, &s, &e);
                }
            }
            _ => {
                let t = tag(&b, what);
                let mut it = s;
                let mut all = true;
                while it < e {
                    all &= it.has_tag(&t) || it.char() == '\n';
                    it.forward_char();
                }
                if all {
                    b.remove_tag(&t, &s, &e)
                } else {
                    b.apply_tag(&t, &s, &e)
                }
            }
        }
        self.read_block(bi, &b);
    }

    // ---- lists ---------------------------------------------------------------------

    fn with_list(n: &mut Note, bi: usize, f: impl FnOnce(&mut Vec<Item>)) {
        if let Some(Block::List(l)) = n.blocks.get_mut(bi) {
            f(l);
        }
    }

    fn add_item(self: &Rc<Self>, bi: usize) {
        let top = self
            .app
            .upgrade()
            .is_some_and(|a| a.settings.borrow().new_items_top);
        let len = match self.note.borrow().blocks.get(bi) {
            Some(Block::List(l)) => l.len(),
            _ => return,
        };
        let at = if top { 0 } else { len };
        self.structure(
            |n| Self::with_list(n, bi, |l| l.insert(at, Item::default())),
            Some((bi, Some(at), 0)),
        );
    }

    fn item_row(self: &Rc<Self>, bi: usize, ii: usize, i: &Item) -> gtk::Widget {
        let row = gtk::Box::new(gtk::Orientation::Horizontal, 6);
        row.add_css_class("item-row");
        let grip = gtk::Image::from_icon_name("list-drag-handle-symbolic");
        grip.add_css_class("grip");
        grip.set_tooltip_text(Some("Drag to move (or Alt+↑ and Alt+↓)"));
        grip.set_cursor_from_name(Some("grab"));
        let tick = gtk::CheckButton::builder()
            .active(i.done)
            .valign(gtk::Align::Start)
            .build();
        tick.update_property(&[gtk::accessible::Property::Label(&format!(
            "Tick {}",
            i.text
        ))]);
        let v = plain_view();
        v.set_top_margin(4);
        v.set_bottom_margin(4);
        v.update_property(&[gtk::accessible::Property::Label("List item")]);
        let b = v.buffer();
        b.create_tag(
            Some("find"),
            &[("background", &"#f2b25c"), ("foreground", &"#111318")],
        );
        b.create_tag(Some("done"), &[("strikethrough", &true)]);
        b.set_text(&i.text);
        if i.done {
            v.set_opacity(0.55);
            b.apply_tag_by_name("done", &b.start_iter(), &b.end_iter());
        }
        let del = button("window-close-symbolic", "Remove this item");
        del.add_css_class("remove");
        del.set_valign(gtk::Align::Start);
        for w in [
            grip.upcast_ref::<gtk::Widget>(),
            tick.upcast_ref(),
            v.upcast_ref(),
            del.upcast_ref(),
        ] {
            row.append(w);
        }

        let me = Rc::downgrade(self);
        tick.connect_toggled(move |t| {
            let Some(e) = me.upgrade().filter(|e| !e.drawing.get()) else {
                return;
            };
            let on = t.is_active();
            // Drawn again after the click has finished with this row.
            soon(move || e.structure(|n| Self::with_list(n, bi, |l| l[ii].done = on), None));
        });
        let me = Rc::downgrade(self);
        del.connect_clicked(move |_| {
            let Some(e) = me.upgrade() else { return };
            soon(move || {
                let f = |n: &mut Note| {
                    Self::with_list(n, bi, |l| {
                        l.remove(ii);
                    });
                    n.tidy();
                };
                e.structure(f, None);
            });
        });
        let me = Rc::downgrade(self);
        b.connect_changed(move |b| {
            let Some(e) = me.upgrade().filter(|e| !e.drawing.get()) else {
                return;
            };
            let t = all_of(b);
            if !t.contains('\n') {
                e.step((bi + 1) * 100_000 + ii);
                Self::with_list(&mut e.note.borrow_mut(), bi, |l| l[ii].text = t);
                e.after();
                return;
            }
            // Several lines pasted: one item for each line.
            let cut = b.iter_at_offset(b.cursor_position());
            let tail = b.text(&cut, &b.end_iter(), false).chars().count() as i32;
            let mut lines: Vec<String> = t
                .split('\n')
                .map(|l| l.strip_suffix('\r').unwrap_or(l).to_string())
                .collect();
            if lines.len() > 2 {
                lines.retain(|l| !l.trim().is_empty());
                lines = lines
                    .into_iter()
                    .map(|l| l.trim_start_matches(['•', '-', '*', ' ', '\t']).to_string())
                    .collect();
            }
            if lines.is_empty() {
                lines.push(String::new());
            }
            let last = ii + lines.len() - 1;
            let end = lines
                .last()
                .map_or(0, |l| l.chars().count() as i32 - tail)
                .max(0);
            soon(move || {
                let f = |n: &mut Note| {
                    Self::with_list(n, bi, |l| {
                        let done = l[ii].done;
                        l.splice(
                            ii..=ii,
                            lines.into_iter().enumerate().map(|(k, text)| Item {
                                text,
                                done: done && k == 0,
                            }),
                        );
                    })
                };
                e.structure(f, Some((bi, Some(last), end)));
            });
        });
        let me = Rc::downgrade(self);
        let k = gtk::EventControllerKey::new();
        k.set_propagation_phase(gtk::PropagationPhase::Capture);
        let v2 = v.downgrade();
        k.connect_key_pressed(move |_, key, _, mods| {
            let (Some(e), Some(v)) = (me.upgrade(), v2.upgrade()) else {
                return glib::Propagation::Proceed;
            };
            let b = v.buffer();
            let (at, len) = (b.cursor_position(), b.char_count());
            let alt = mods.contains(gdk::ModifierType::ALT_MASK);
            match key {
                gdk::Key::Return | gdk::Key::KP_Enter => {
                    b.delete_selection(true, true);
                    let at = b.cursor_position() as usize;
                    let f = |n: &mut Note| {
                        Self::with_list(n, bi, |l| {
                            let (a, z): (String, String) = (
                                l[ii].text.chars().take(at).collect(),
                                l[ii].text.chars().skip(at).collect(),
                            );
                            l[ii].text = a;
                            l.insert(
                                ii + 1,
                                Item {
                                    text: z,
                                    done: false,
                                },
                            );
                        })
                    };
                    e.structure(f, Some((bi, Some(ii + 1), 0)));
                    glib::Propagation::Stop
                }
                gdk::Key::BackSpace if at == 0 && !b.has_selection() => {
                    // Joins the item above.
                    let above = {
                        let vs = e.views.borrow();
                        vs.iter()
                            .position(|x| x.0 == bi && x.1 == Some(ii))
                            .and_then(|p| p.checked_sub(1))
                            .map(|p| (vs[p].0, vs[p].1))
                    };
                    match above {
                        Some((pb, Some(pi))) if pb == bi => {
                            let join = |n: &mut Note| {
                                Self::with_list(n, bi, |l| {
                                    let t = l[ii].text.clone();
                                    l[pi].text.push_str(&t);
                                    l.remove(ii);
                                })
                            };
                            let end = match e.note.borrow().blocks.get(bi) {
                                Some(Block::List(l)) => l[pi].text.chars().count() as i32,
                                _ => 0,
                            };
                            let pi = if pi > ii { pi - 1 } else { pi };
                            e.structure(join, Some((bi, Some(pi), end)));
                        }
                        _ if len == 0 => {
                            let f = |n: &mut Note| {
                                Self::with_list(n, bi, |l| {
                                    l.remove(ii);
                                });
                                n.tidy();
                            };
                            e.structure(f, Some((bi, Some(0), 0)));
                        }
                        _ => {}
                    }
                    glib::Propagation::Stop
                }
                gdk::Key::Up | gdk::Key::Down if alt => {
                    let next = e.neighbour(bi, ii, key == gdk::Key::Down);
                    if let Some(j) = next {
                        e.structure(
                            |n| Self::with_list(n, bi, |l| l.swap(ii, j)),
                            Some((bi, Some(j), at)),
                        );
                    }
                    glib::Propagation::Stop
                }
                gdk::Key::Up if at == 0 => {
                    e.step_view(&v, false);
                    glib::Propagation::Stop
                }
                gdk::Key::Down if at == len => {
                    e.step_view(&v, true);
                    glib::Propagation::Stop
                }
                _ => glib::Propagation::Proceed,
            }
        });
        v.add_controller(k);

        // Moving with the grip
        let d = gtk::DragSource::builder()
            .actions(gdk::DragAction::MOVE)
            .build();
        let r = row.downgrade();
        d.connect_prepare(move |d, _, _| {
            let r = r.upgrade()?;
            d.set_icon(Some(&gtk::WidgetPaintable::new(Some(&r))), 10, 12);
            Some(gdk::ContentProvider::for_value(
                &format!("phosphor-item:{bi}:{ii}").to_value(),
            ))
        });
        grip.add_controller(d);
        let t = gtk::DropTarget::new(glib::Type::STRING, gdk::DragAction::MOVE);
        let r = row.clone();
        t.connect_enter(move |_, _, _| {
            r.add_css_class("drop-here");
            gdk::DragAction::MOVE
        });
        let r = row.clone();
        t.connect_leave(move |_| r.remove_css_class("drop-here"));
        let me = Rc::downgrade(self);
        t.connect_drop(move |_, v, _, _| {
            let (Some(e), Ok(s)) = (me.upgrade(), v.get::<String>()) else {
                return false;
            };
            let Some((fb, fi)) = s
                .strip_prefix("phosphor-item:")
                .and_then(|s| s.split_once(':'))
                .and_then(|(a, b)| Some((a.parse::<usize>().ok()?, b.parse::<usize>().ok()?)))
            else {
                return false;
            };
            if fb != bi || fi == ii {
                return false;
            }
            soon(move || {
                let f = |n: &mut Note| {
                    Self::with_list(n, bi, |l| {
                        let x = l.remove(fi);
                        l.insert(ii.min(l.len()), x);
                    })
                };
                e.structure(f, None);
            });
            true
        });
        // Before the text view's own drop handling, which would type the text in.
        t.set_propagation_phase(gtk::PropagationPhase::Capture);
        row.add_controller(t);

        self.views.borrow_mut().push((bi, Some(ii), v));
        row.upcast()
    }

    /// The item shown right above or below this one.
    fn neighbour(&self, bi: usize, ii: usize, down: bool) -> Option<usize> {
        let vs = self.views.borrow();
        let p = vs.iter().position(|x| x.0 == bi && x.1 == Some(ii))?;
        let q = if down { p + 1 } else { p.checked_sub(1)? };
        vs.get(q).filter(|x| x.0 == bi).and_then(|x| x.1)
    }

    fn step_view(&self, v: &gtk::TextView, down: bool) {
        let vs = self.views.borrow();
        let Some(p) = vs.iter().position(|x| x.2 == *v) else {
            return;
        };
        let next = if down {
            vs.get(p + 1)
        } else {
            p.checked_sub(1).and_then(|q| vs.get(q))
        };
        match next {
            Some(n) => {
                n.2.grab_focus();
            }
            None if !down => {
                self.title.grab_focus();
            }
            None => {}
        }
    }

    // ---- photos --------------------------------------------------------------------

    pub fn add_photos(self: &Rc<Self>, paths: &[PathBuf]) {
        let Some(app) = self.app.upgrade() else {
            return;
        };
        let mut new = vec![];
        for p in paths {
            let r = app.store.borrow().add_photo(&self.file(), p);
            new.extend(app.ok(r));
        }
        if !new.is_empty() {
            self.photos.borrow_mut().extend(new.iter().cloned());
            self.structure(move |n| n.photos.extend(new), None);
        }
    }

    fn picture(self: &Rc<Self>, app: &Shared, name: &str) -> gtk::Widget {
        let p = gtk::Picture::builder()
            .content_fit(gtk::ContentFit::Cover)
            .height_request(170)
            .width_request(150)
            .build();
        app.thumb(&self.file(), name, 640, &p);
        let show = gtk::Button::builder()
            .child(&p)
            .tooltip_text("Look at the photo")
            .overflow(gtk::Overflow::Hidden)
            .build();
        show.add_css_class("note-card");
        let (a, me, n) = (app.clone(), Rc::downgrade(self), name.to_string());
        show.connect_clicked(move |_| {
            if let Some(e) = me.upgrade() {
                dialogs::photo(&a, &e.file(), &n);
            }
        });
        let o = gtk::Overlay::new();
        o.set_child(Some(&show));
        let x = button("window-close-symbolic", "Remove this photo");
        x.remove_css_class("flat");
        x.add_css_class("osd");
        x.add_css_class("circular");
        x.set_halign(gtk::Align::End);
        x.set_valign(gtk::Align::Start);
        x.set_margin_top(6);
        x.set_margin_end(6);
        let (me, n) = (Rc::downgrade(self), name.to_string());
        x.connect_clicked(move |_| {
            let Some(e) = me.upgrade() else { return };
            let n = n.clone();
            soon(move || e.structure(|note| note.photos.retain(|p| *p != n), None));
        });
        o.add_overlay(&x);
        o.upcast()
    }

    // ---- find ----------------------------------------------------------------------

    fn mark_found(&self, next: bool) {
        let want = self.find_text.text().to_lowercase();
        let mut hits: Vec<(gtk::TextView, i32, i32)> = vec![];
        for (_, _, v) in self.views.borrow().iter() {
            let b = v.buffer();
            b.remove_tag_by_name("find", &b.start_iter(), &b.end_iter());
            if want.is_empty() {
                continue;
            }
            let mut it = b.start_iter();
            while let Some((s, e)) =
                it.forward_search(&want, gtk::TextSearchFlags::CASE_INSENSITIVE, None)
            {
                b.apply_tag_by_name("find", &s, &e);
                hits.push((v.clone(), s.offset(), e.offset()));
                it = e;
            }
        }
        if hits.is_empty() {
            return;
        }
        let i = (self.found.get() + usize::from(next)) % hits.len();
        self.found.set(i);
        let (v, s, e) = &hits[i];
        let b = v.buffer();
        b.select_range(&b.iter_at_offset(*s), &b.iter_at_offset(*e));
        // Bring it into view without taking the focus from the search field.
        if let Some(sc) = v
            .ancestor(gtk::ScrolledWindow::static_type())
            .and_downcast::<gtk::ScrolledWindow>()
        {
            let r = v.iter_location(&b.iter_at_offset(*s));
            if let Some(p) = sc
                .child()
                .and_then(|c| v.compute_point(&c, &gtk::graphene::Point::new(0.0, r.y() as f32)))
            {
                let a = sc.vadjustment();
                let y = p.y() as f64 + a.value() * 0.0;
                if y < a.value() || y > a.value() + a.page_size() - 40.0 {
                    a.set_value(y - a.page_size() / 3.0);
                }
            }
        }
    }

    // ---- keys ----------------------------------------------------------------------

    fn keys(self: &Rc<Self>) {
        let k = gtk::EventControllerKey::new();
        k.set_propagation_phase(gtk::PropagationPhase::Capture);
        let me = Rc::downgrade(self);
        k.connect_key_pressed(move |_, key, code, mods| {
            let Some(e) = me.upgrade() else {
                return glib::Propagation::Proceed;
            };
            if key == gdk::Key::Escape {
                if e.find.is_search_mode() {
                    e.find.set_search_mode(false);
                } else {
                    e.close();
                }
                return glib::Propagation::Stop;
            }
            if !mods.contains(gdk::ModifierType::CONTROL_MASK) {
                return glib::Propagation::Proceed;
            }
            let shift = mods.contains(gdk::ModifierType::SHIFT_MASK);
            // Key 8 whatever the keyboard writes with Shift: * in the US, ( in Germany.
            if shift && (matches!(key, gdk::Key::_8 | gdk::Key::asterisk) || code == 17) {
                let _ = e.paper.activate_action("note.list", None);
                return glib::Propagation::Stop;
            }
            match key.to_lower() {
                gdk::Key::z => e.go_back(shift),
                gdk::Key::y => e.go_back(true),
                gdk::Key::b => e.format("b"),
                gdk::Key::i => e.format("i"),
                gdk::Key::u => e.format("u"),
                gdk::Key::f => {
                    e.find.set_search_mode(true);
                    e.find_text.grab_focus();
                }
                gdk::Key::w => e.close(),
                _ => return glib::Propagation::Proceed,
            }
            glib::Propagation::Stop
        });
        self.paper.add_controller(k);
    }
}
