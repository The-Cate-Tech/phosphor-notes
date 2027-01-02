// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dennis Walter Godowsky
//! The board: notes as cards in a grid or a list, the sidebar, search and filters.

use crate::app::{App, Shared};
use crate::dialogs;
use adw::prelude::*;
use gtk::{gdk, gio, glib};
use phosphor_notes::find::Filter;
use phosphor_notes::note::{Block, Note, COLORS};
use phosphor_notes::rich;
use phosphor_notes::store::{Entry, Place};
use phosphor_notes::APP_ID;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

#[derive(Clone, PartialEq)]
enum View {
    Notes,
    Reminders,
    Label(String),
    Archive,
    Trash,
}

pub struct Board {
    app: std::rc::Weak<App>,
    pub win: adw::ApplicationWindow,
    pub nav: adw::NavigationView,
    pub toasts: adw::ToastOverlay,
    side: gtk::ListBox,
    views: RefCell<Vec<View>>,
    view: RefCell<View>,
    title: adw::WindowTitle,
    content: gtk::Box,
    scroll: gtk::ScrolledWindow,
    search: gtk::SearchEntry,
    filter: RefCell<Filter>,
    filters: gtk::Box,
    quick: gtk::Box,
    write: gtk::Button,
    columns: Cell<usize>,
    cards: RefCell<Vec<(String, gtk::Button)>>,
    busy: Cell<bool>,
}

pub fn button(icon: &str, tip: &str) -> gtk::Button {
    let b = gtk::Button::from_icon_name(icon);
    b.set_tooltip_text(Some(tip));
    b.add_css_class("flat");
    b
}

pub fn text(s: &str, class: &str) -> gtk::Label {
    let l = gtk::Label::new(Some(s));
    l.set_xalign(0.0);
    if !class.is_empty() {
        l.add_css_class(class);
    }
    l
}

impl Board {
    pub fn new(app: &Shared) -> Rc<Board> {
        let set = app.settings.borrow().clone();
        let win = adw::ApplicationWindow::builder()
            .application(&app.gapp)
            .title("Phosphor Notes")
            .icon_name(APP_ID)
            .default_width(set.width)
            .default_height(set.height)
            .width_request(360)
            .height_request(300)
            .build();

        let side = gtk::ListBox::new();
        side.add_css_class("navigation-sidebar");
        let side_bar = adw::ToolbarView::new();
        let head = adw::HeaderBar::new();
        head.set_title_widget(Some(&adw::WindowTitle::new("Phosphor Notes", "")));
        side_bar.add_top_bar(&head);
        side_bar.set_content(Some(
            &gtk::ScrolledWindow::builder()
                .child(&side)
                .hscrollbar_policy(gtk::PolicyType::Never)
                .vexpand(true)
                .build(),
        ));

        let by = text(
            &format!(
                "Phosphor Notes {}\nBy Dennis Godowsky, a.k.a. Cate-Tech",
                phosphor_notes::VERSION
            ),
            "by-line",
        );
        by.set_margin_start(14);
        by.set_margin_bottom(10);
        by.set_margin_top(6);
        side_bar.add_bottom_bar(&by);

        let title = adw::WindowTitle::new("Notes", "");
        let head = adw::HeaderBar::new();
        head.set_title_widget(Some(&title));
        let show_side = gtk::ToggleButton::builder()
            .icon_name("sidebar-show-symbolic")
            .tooltip_text("Show the sidebar")
            .active(true)
            .build();
        head.pack_start(&show_side);
        let menu = gio::Menu::new();
        let sort = gio::Menu::new();
        for (id, name) in [
            ("own", "Your own order"),
            ("created", "Date created"),
            ("changed", "Date changed"),
        ] {
            sort.append(Some(name), Some(&format!("win.sort::{id}")));
        }
        menu.append_section(Some("Sort"), &sort);
        let more = gio::Menu::new();
        more.append(Some("Settings"), Some("win.settings"));
        more.append(Some("Keyboard shortcuts"), Some("win.keys"));
        more.append(Some("About Phosphor Notes"), Some("win.about"));
        menu.append_section(None, &more);
        head.pack_end(
            &gtk::MenuButton::builder()
                .icon_name("open-menu-symbolic")
                .menu_model(&menu)
                .tooltip_text("Menu")
                .primary(true)
                .build(),
        );
        let layout = button(
            if set.grid {
                "view-list-symbolic"
            } else {
                "view-grid-symbolic"
            },
            "Switch between grid and list",
        );
        head.pack_end(&layout);

        let search = gtk::SearchEntry::builder()
            .placeholder_text("Search your notes")
            .hexpand(true)
            .build();
        let filters = gtk::Box::new(gtk::Orientation::Horizontal, 6);
        let strip = gtk::ScrolledWindow::builder()
            .child(&filters)
            .vscrollbar_policy(gtk::PolicyType::Never)
            .hscrollbar_policy(gtk::PolicyType::External)
            .build();
        let top = gtk::Box::new(gtk::Orientation::Vertical, 10);
        top.append(&search);
        top.append(&strip);

        let quick = gtk::Box::new(gtk::Orientation::Horizontal, 4);
        quick.add_css_class("quick");
        let write = gtk::Button::builder()
            .label("Write a note…")
            .hexpand(true)
            .build();
        write
            .child()
            .and_downcast::<gtk::Label>()
            .unwrap()
            .set_xalign(0.0);
        write.add_css_class("flat");
        let list = button("checkbox-checked-symbolic", "New list (L)");
        let pic = button("camera-photo-symbolic", "New note with a photo");
        quick.append(&write);
        quick.append(&list);
        quick.append(&pic);

        let content = gtk::Box::new(gtk::Orientation::Vertical, 12);
        let page = gtk::Box::new(gtk::Orientation::Vertical, 16);
        for (w, side) in [(&page, 18)] {
            w.set_margin_start(side);
            w.set_margin_end(side);
            w.set_margin_top(6);
            w.set_margin_bottom(24);
        }
        page.append(&top);
        page.append(&quick);
        page.append(&content);
        let scroll = gtk::ScrolledWindow::builder()
            .child(&page)
            .hscrollbar_policy(gtk::PolicyType::Never)
            .vexpand(true)
            .build();
        let main = adw::ToolbarView::new();
        main.add_top_bar(&head);
        main.set_content(Some(&scroll));

        let split = adw::OverlaySplitView::builder()
            .sidebar(&side_bar)
            .content(&main)
            .max_sidebar_width(230.0)
            .min_sidebar_width(200.0)
            .build();
        split
            .bind_property("show-sidebar", &show_side, "active")
            .bidirectional()
            .sync_create()
            .build();
        let nav = adw::NavigationView::new();
        nav.add(
            &adw::NavigationPage::builder()
                .child(&split)
                .title("Notes")
                .tag("board")
                .build(),
        );
        let toasts = adw::ToastOverlay::new();
        toasts.set_child(Some(&nav));
        win.set_content(Some(&toasts));
        let narrow =
            adw::Breakpoint::new(adw::BreakpointCondition::parse("max-width: 720sp").unwrap());
        narrow.add_setter(&split, "collapsed", Some(&true.to_value()));
        win.add_breakpoint(narrow);

        let b = Rc::new(Board {
            app: Rc::downgrade(app),
            win: win.clone(),
            nav,
            toasts,
            side: side.clone(),
            views: RefCell::default(),
            view: RefCell::new(View::Notes),
            title,
            content,
            scroll: scroll.clone(),
            search: search.clone(),
            filter: RefCell::default(),
            filters,
            quick,
            write: write.clone(),
            columns: Cell::new(0),
            cards: RefCell::default(),
            busy: Cell::new(false),
        });
        b.fill_filters();

        let me = Rc::downgrade(&b);
        side.connect_row_activated(move |_, r| {
            let Some(b) = me.upgrade() else { return };
            let v = b.views.borrow().get(r.index() as usize).cloned();
            if let Some(v) = v {
                *b.view.borrow_mut() = v;
                b.refresh();
                b.scroll.vadjustment().set_value(0.0);
            }
        });
        let me = Rc::downgrade(&b);
        search.connect_search_changed(move |s| {
            let Some(b) = me.upgrade() else { return };
            b.filter.borrow_mut().text = s.text().into();
            b.fill();
        });
        let me = Rc::downgrade(&b);
        search.connect_stop_search(move |s| {
            s.set_text("");
            if let Some(b) = me.upgrade() {
                b.focus_card(0);
            }
        });
        let a = app.clone();
        let me = Rc::downgrade(&b);
        layout.connect_clicked(move |l| {
            a.set(|s| s.grid = !s.grid);
            l.set_icon_name(if a.settings.borrow().grid {
                "view-list-symbolic"
            } else {
                "view-grid-symbolic"
            });
            if let Some(b) = me.upgrade() {
                b.columns.set(0);
                b.fill();
            }
        });
        // The number of columns follows the width.
        let me = Rc::downgrade(&b);
        scroll.hadjustment().connect_page_size_notify(move |_| {
            let me = me.clone();
            glib::idle_add_local_once(move || {
                if let Some(b) = me
                    .upgrade()
                    .filter(|b| b.count_columns() != b.columns.get())
                {
                    b.fill();
                }
            });
        });
        let a = app.clone();
        write.connect_clicked(move |_| a.new_note(Note::new()));
        let a = app.clone();
        list.connect_clicked(move |_| a.new_note(Note::new_list()));
        let a = app.clone();
        pic.connect_clicked(move |_| {
            let a2 = a.clone();
            dialogs::pick_photos(&a, move |paths| {
                let made = a2.store.borrow_mut().create(Note::new());
                let Some(f) = a2.ok(made) else { return };
                a2.open(&f, false);
                let ed = a2.editors.borrow().get(&f).cloned();
                if let Some(e) = ed {
                    e.add_photos(&paths);
                }
            });
        });
        b.keys(app);
        b.actions(app, &set.sort);

        let a = app.clone();
        win.connect_close_request(move |w| {
            let open: Vec<_> = a
                .editors
                .borrow()
                .values()
                .filter(|e| !e.own_window())
                .cloned()
                .collect();
            open.iter().for_each(|e| e.close());
            let (w, h) = (w.default_width(), w.default_height());
            a.set(|s| (s.width, s.height) = (w, h));
            *a.board.borrow_mut() = None;
            glib::Propagation::Proceed
        });
        if !set.welcomed {
            let a = app.clone();
            glib::idle_add_local_once(move || dialogs::welcome(&a));
        }
        b
    }

    fn actions(self: &Rc<Self>, app: &Shared, sort: &str) {
        let add = |name: &str, f: Box<dyn Fn(&Shared)>| {
            let act = gio::SimpleAction::new(name, None);
            let a = app.clone();
            act.connect_activate(move |_, _| f(&a));
            self.win.add_action(&act);
        };
        add("settings", Box::new(dialogs::settings));
        add("keys", Box::new(dialogs::keys));
        add("about", Box::new(dialogs::about));
        let act = gio::SimpleAction::new_stateful(
            "sort",
            Some(glib::VariantTy::STRING),
            &sort.to_variant(),
        );
        let (a, me) = (app.clone(), Rc::downgrade(self));
        act.connect_activate(move |act, v| {
            let Some(v) = v else { return };
            act.set_state(v);
            a.set(|s| s.sort = v.get().unwrap_or_default());
            if let Some(b) = me.upgrade() {
                b.fill();
            }
        });
        self.win.add_action(&act);
        app.gapp
            .set_accels_for_action("win.settings", &["<Ctrl>comma"]);
        app.gapp
            .set_accels_for_action("win.keys", &["<Ctrl>question"]);
    }

    /// Single keys, only while nothing is being typed.
    fn keys(self: &Rc<Self>, app: &Shared) {
        let k = gtk::EventControllerKey::new();
        k.set_propagation_phase(gtk::PropagationPhase::Capture);
        let (a, me) = (app.clone(), Rc::downgrade(self));
        k.connect_key_pressed(move |_, key, _, mods| {
            let Some(b) = me.upgrade() else {
                return glib::Propagation::Proceed;
            };
            let ctrl = mods.contains(gdk::ModifierType::CONTROL_MASK);
            if !b.at_board() {
                return glib::Propagation::Proceed;
            }
            if ctrl && key == gdk::Key::f {
                b.search.grab_focus();
                return glib::Propagation::Stop;
            }
            if ctrl && key == gdk::Key::n {
                a.new_note(Note::new());
                return glib::Propagation::Stop;
            }
            let typing = gtk::prelude::GtkWindowExt::focus(&b.win)
                .is_some_and(|f| f.is::<gtk::Text>() || f.is::<gtk::TextView>());
            if typing
                || ctrl
                || mods.contains(gdk::ModifierType::ALT_MASK)
                || mods.contains(gdk::ModifierType::SUPER_MASK)
            {
                return glib::Propagation::Proceed;
            }
            let at = b.focused();
            let file = at.and_then(|i| b.cards.borrow().get(i).map(|c| c.0.clone()));
            match key {
                gdk::Key::c => a.new_note(Note::new()),
                gdk::Key::l => a.new_note(Note::new_list()),
                gdk::Key::slash => {
                    b.search.grab_focus();
                }
                gdk::Key::j => b.focus_card(at.map_or(0, |i| i + 1)),
                gdk::Key::k => b.focus_card(at.map_or(0, |i| i.saturating_sub(1))),
                gdk::Key::f => {
                    let Some(f) = file else {
                        return glib::Propagation::Proceed;
                    };
                    a.change(&f, |n| n.pinned = !n.pinned);
                    b.focus_file(&f);
                }
                gdk::Key::e | gdk::Key::Delete => {
                    let Some(e) = file.and_then(|f| a.entry(&f)) else {
                        return glib::Propagation::Proceed;
                    };
                    if key == gdk::Key::Delete {
                        a.delete(&e.file);
                    } else {
                        a.to(
                            &e.file,
                            if e.place == Place::Board {
                                Place::Archive
                            } else {
                                Place::Board
                            },
                        );
                    }
                    b.focus_card(at.unwrap_or(0));
                }
                _ => return glib::Propagation::Proceed,
            }
            glib::Propagation::Stop
        });
        self.win.add_controller(k);
    }

    fn at_board(&self) -> bool {
        self.nav.visible_page().and_then(|p| p.tag()).as_deref() == Some("board")
            && self.win.visible_dialog().is_none()
    }

    /// Where the focus waits when nobody put it anywhere.
    pub fn rest(&self) {
        if self.quick.is_visible() {
            self.write.grab_focus();
        } else {
            self.side.grab_focus();
        }
    }

    fn focused(&self) -> Option<usize> {
        self.cards.borrow().iter().position(|c| c.1.has_focus())
    }

    fn focus_card(&self, i: usize) {
        let c = self.cards.borrow();
        if let Some((_, w)) = c.get(i.min(c.len().saturating_sub(1))) {
            w.grab_focus();
        }
    }

    fn focus_file(&self, file: &str) {
        let i = self.cards.borrow().iter().position(|c| c.0 == file);
        if let Some(i) = i {
            self.focus_card(i);
        }
    }

    fn fill_filters(self: &Rc<Self>) {
        let add = |name: &str, set: fn(&mut Filter, bool)| {
            let t = gtk::ToggleButton::with_label(name);
            t.add_css_class("filter");
            let me = Rc::downgrade(self);
            t.connect_toggled(move |t| {
                let Some(b) = me.upgrade() else { return };
                set(&mut b.filter.borrow_mut(), t.is_active());
                b.fill();
            });
            self.filters.append(&t);
        };
        add("Reminders", |f, on| f.reminders = on);
        add("Lists", |f, on| f.lists = on);
        add("Photos", |f, on| f.photos = on);
        add("Links", |f, on| f.links = on);
        let m = gtk::MenuButton::builder().label("Color").build();
        m.add_css_class("filter");
        let me = Rc::downgrade(self);
        let pop = gtk::Popover::new();
        pop.set_child(Some(&swatches("", true, move |c| {
            let Some(b) = me.upgrade() else { return };
            b.filter.borrow_mut().color = c.into();
            b.fill();
        })));
        m.set_popover(Some(&pop));
        self.filters.append(&m);
    }

    pub fn refresh(self: &Rc<Self>) {
        let Some(app) = self.app.upgrade() else {
            return;
        };
        // The sidebar
        let labels = app.store.borrow().labels();
        let mut views = vec![View::Notes, View::Reminders];
        views.extend(labels.iter().cloned().map(View::Label));
        views.extend([View::Archive, View::Trash]);
        if !views.contains(&self.view.borrow()) {
            *self.view.borrow_mut() = View::Notes;
        }
        if views != *self.views.borrow() {
            self.side.remove_all();
            for v in &views {
                let (icon, name) = match v {
                    View::Notes => ("document-edit-symbolic", "Notes"),
                    View::Reminders => ("alarm-symbolic", "Reminders"),
                    View::Label(l) => ("starred-symbolic", l.as_str()),
                    View::Archive => ("folder-documents-symbolic", "Archive"),
                    View::Trash => ("user-trash-symbolic", "Trash"),
                };
                let row = gtk::Box::new(gtk::Orientation::Horizontal, 12);
                row.append(&gtk::Image::from_icon_name(icon));
                let l = text(name, "");
                l.set_ellipsize(gtk::pango::EllipsizeMode::End);
                row.append(&l);
                self.side.append(&row);
            }
            *self.views.borrow_mut() = views.clone();
        }
        let at = views
            .iter()
            .position(|v| *v == *self.view.borrow())
            .unwrap_or(0);
        self.side
            .select_row(self.side.row_at_index(at as i32).as_ref());
        self.fill();
    }

    fn count_columns(&self) -> usize {
        let grid = self.app.upgrade().is_some_and(|a| a.settings.borrow().grid);
        if grid {
            ((self.scroll.hadjustment().page_size() as usize).saturating_sub(24) / 235).clamp(1, 8)
        } else {
            1
        }
    }

    /// Put the cards of the current view on the board.
    pub fn fill(self: &Rc<Self>) {
        let Some(app) = self.app.upgrade() else {
            return;
        };
        if self.busy.replace(true) {
            return;
        }
        let had = self
            .focused()
            .and_then(|i| self.cards.borrow().get(i).map(|c| c.0.clone()));
        let at = self.scroll.vadjustment().value();
        while let Some(c) = self.content.first_child() {
            self.content.remove(&c);
        }
        self.cards.borrow_mut().clear();
        let view = self.view.borrow().clone();
        let mut f = self.filter.borrow().clone();
        if let View::Label(l) = &view {
            f.label = l.clone();
        }
        let sort = app.settings.borrow().sort.clone();
        let searching = f.active() && self.filter.borrow().active();
        let mut show: Vec<(u32, Entry)> = vec![];
        {
            let s = app.store.borrow();
            let places: &[Place] = match view {
                View::Archive => &[Place::Archive],
                View::Trash => &[Place::Trash],
                View::Notes if !searching => &[Place::Board],
                _ => &[Place::Board, Place::Archive],
            };
            for p in places {
                for e in s.sorted(*p, &sort) {
                    if let Some(score) = f
                        .score(e)
                        .filter(|_| view != View::Reminders || e.reminder().is_some())
                    {
                        show.push((score, e.clone()));
                    }
                }
            }
        }
        if !f.text.is_empty() {
            show.sort_by_key(|x| x.0);
        }
        if view == View::Reminders {
            let key = |e: &Entry| {
                e.reminder().map(|r| {
                    (
                        r.over(),
                        glib::DateTime::now_local()
                            .ok()
                            .and_then(|n| r.next(&n))
                            .map_or(i64::MAX, |d| d.to_unix()),
                    )
                })
            };
            show.sort_by_key(|x| key(&x.1));
        }
        self.title.set_title(&match &view {
            View::Notes => "Notes".into(),
            View::Reminders => "Reminders".into(),
            View::Label(l) => l.clone(),
            View::Archive => "Archive".into(),
            View::Trash => "Trash".to_string(),
        });
        self.title.set_subtitle(if view == View::Trash {
            "Notes here are removed after 7 days"
        } else {
            ""
        });
        self.quick
            .set_visible(!matches!(view, View::Archive | View::Trash) && !searching);
        self.columns.set(self.count_columns());

        let drag = sort == "own" && f.text.is_empty() && view != View::Reminders;
        if show.is_empty() {
            let (icon, t, d) = match (&view, searching) {
                (_, true) => (
                    "system-search-symbolic",
                    "Nothing found",
                    "Locked notes aren't searched until you unlock them.",
                ),
                (View::Reminders, _) => (
                    "alarm-symbolic",
                    "No reminders",
                    "Open a note and press the bell to be reminded of it.",
                ),
                (View::Archive, _) => (
                    "folder-documents-symbolic",
                    "Nothing archived",
                    "Press E on a note to take it off the board without deleting it.",
                ),
                (View::Trash, _) => ("user-trash-symbolic", "Trash is empty", ""),
                _ => (
                    "document-edit-symbolic",
                    "No notes yet",
                    "Press C for a note, L for a list.",
                ),
            };
            let p = adw::StatusPage::builder()
                .icon_name(icon)
                .title(t)
                .description(d)
                .vexpand(true)
                .build();
            self.content.append(&p);
        } else if searching || view == View::Reminders || view == View::Trash {
            self.columns_of(&app, &show, false);
        } else {
            let (pinned, rest): (Vec<_>, Vec<_>) = show.into_iter().partition(|x| x.1.pinned());
            if !pinned.is_empty() {
                self.content.append(&text("PINNED", "section"));
                self.columns_of(&app, &pinned, drag);
                if !rest.is_empty() {
                    self.content.append(&text("OTHERS", "section"));
                }
            }
            self.columns_of(&app, &rest, drag);
        }
        self.busy.set(false);
        if let Some(h) = had {
            self.focus_file(&h);
        }
        // Never the search field by itself: the single keys (C, L, J, K…) wouldn't work.
        let me = Rc::downgrade(self);
        glib::idle_add_local_once(move || {
            if let Some(b) = me
                .upgrade()
                .filter(|b| b.at_board() && gtk::prelude::GtkWindowExt::focus(&b.win).is_none())
            {
                b.rest();
            }
        });
        let adj = self.scroll.vadjustment();
        glib::idle_add_local_once(move || adj.set_value(at));
    }

    /// Each card goes under the shortest column, so cards of any height fit together.
    fn columns_of(self: &Rc<Self>, app: &Shared, show: &[(u32, Entry)], drag: bool) {
        if show.is_empty() {
            return;
        }
        let n = self.columns.get().max(1);
        let row = gtk::Box::new(gtk::Orientation::Horizontal, 12);
        row.set_homogeneous(true);
        let cols: Vec<gtk::Box> = (0..n)
            .map(|_| gtk::Box::new(gtk::Orientation::Vertical, 12))
            .collect();
        cols.iter().for_each(|c| row.append(c));
        let mut tall = vec![0; n];
        for (_, e) in show {
            let (w, open) = card(app, e, drag);
            // A small lead for the left keeps the reading order when heights are close.
            let i = (0..n)
                .min_by_key(|i| tall[*i] + *i as i32 * 24)
                .unwrap_or(0);
            cols[i].append(&w);
            tall[i] += w.measure(gtk::Orientation::Vertical, 235).1 + 12;
            self.cards.borrow_mut().push((e.file.clone(), open));
        }
        self.content.append(&row);
    }
}

/// The ten note colors, and "no color".
pub fn swatches(now: &str, any: bool, pick: impl Fn(&str) + 'static) -> gtk::Grid {
    let g = gtk::Grid::builder()
        .row_spacing(8)
        .column_spacing(8)
        .margin_top(6)
        .margin_bottom(6)
        .margin_start(6)
        .margin_end(6)
        .build();
    let pick = Rc::new(pick);
    let mut first: Option<gtk::ToggleButton> = None;
    for (i, c) in std::iter::once("").chain(COLORS).enumerate() {
        let b = gtk::ToggleButton::new();
        b.add_css_class("swatch");
        b.add_css_class(&if c.is_empty() {
            "none".to_string()
        } else {
            format!("c-{c}")
        });
        let name = if !c.is_empty() {
            format!("{}{}", c[..1].to_uppercase(), &c[1..])
        } else if any {
            "Any color".into()
        } else {
            "No color".into()
        };
        b.set_tooltip_text(Some(&name));
        b.update_property(&[gtk::accessible::Property::Label(&name)]);
        b.set_group(first.as_ref());
        first.get_or_insert(b.clone());
        b.set_active(c == now);
        let pick = pick.clone();
        b.connect_clicked(move |_| pick(c));
        g.attach(&b, i as i32 % 6, i as i32 / 6, 1, 1);
    }
    g
}

pub fn chip(icon: &str, s: &str) -> gtk::Box {
    let b = gtk::Box::new(gtk::Orientation::Horizontal, 5);
    b.add_css_class("chip");
    b.set_halign(gtk::Align::Start);
    if !icon.is_empty() {
        let i = gtk::Image::from_icon_name(icon);
        i.set_pixel_size(12);
        b.append(&i);
    }
    let l = gtk::Label::new(Some(s));
    l.set_ellipsize(gtk::pango::EllipsizeMode::End);
    l.set_max_width_chars(34);
    b.append(&l);
    b
}

/// Formatted text for a label.
fn markup(t: &str, lines: usize) -> String {
    let all = rich::parse(t);
    let mut out: Vec<String> = vec![];
    for l in all
        .iter()
        .skip_while(|l| l.plain().trim().is_empty())
        .take(lines)
    {
        let mut s = String::new();
        for (r, st) in &l.runs {
            let mut r = glib::markup_escape_text(r).to_string();
            for (on, tag) in [
                (st.bold || l.heading > 0, "b"),
                (st.italic, "i"),
                (st.under, "u"),
            ] {
                if on {
                    r = format!("<{tag}>{r}</{tag}>");
                }
            }
            s.push_str(&r);
        }
        out.push(s);
    }
    while out.last().is_some_and(|l| l.trim().is_empty()) {
        out.pop();
    }
    out.join("\n")
}

fn card(app: &Shared, e: &Entry, drag: bool) -> (gtk::Widget, gtk::Button) {
    let inner = gtk::Box::new(gtk::Orientation::Vertical, 7);
    inner.add_css_class("note-inner");
    let all = gtk::Box::new(gtk::Orientation::Vertical, 0);
    if let Some(n) = &e.note {
        if let Some(p) = n.photos.first() {
            let pic = gtk::Picture::builder()
                .content_fit(gtk::ContentFit::Cover)
                .height_request(130)
                .can_shrink(true)
                .build();
            pic.set_overflow(gtk::Overflow::Hidden);
            pic.add_css_class("thumb");
            app.thumb(&e.file, p, 480, &pic);
            all.append(&pic);
        }
        if !n.title.is_empty() {
            let l = text(&n.title, "note-card-title");
            l.set_wrap(true);
            l.set_wrap_mode(gtk::pango::WrapMode::WordChar);
            l.set_lines(3);
            l.set_ellipsize(gtk::pango::EllipsizeMode::End);
            l.set_margin_end(20);
            inner.append(&l);
        }
        let mut room = 9usize;
        let mut done = 0;
        for b in &n.blocks {
            match b {
                Block::Text(t) if room > 0 => {
                    let m = markup(t, room);
                    if m.is_empty() {
                        continue;
                    }
                    room = room.saturating_sub(m.lines().count());
                    let l = text("", "");
                    l.set_markup(&m);
                    l.set_wrap(true);
                    l.set_wrap_mode(gtk::pango::WrapMode::WordChar);
                    l.set_lines(9);
                    l.set_ellipsize(gtk::pango::EllipsizeMode::End);
                    inner.append(&l);
                }
                Block::List(items) => {
                    let apart = app.settings.borrow().done_apart;
                    for i in items {
                        if apart && i.done {
                            done += 1;
                            continue;
                        }
                        if room == 0 || i.text.trim().is_empty() {
                            continue;
                        }
                        room -= 1;
                        let r = gtk::Box::new(gtk::Orientation::Horizontal, 8);
                        let t = gtk::Box::new(gtk::Orientation::Horizontal, 0);
                        t.add_css_class("tick");
                        t.set_valign(gtk::Align::Center);
                        r.append(&t);
                        let l = text(&i.text, if i.done { "done-text" } else { "" });
                        if i.done {
                            t.add_css_class("done");
                        }
                        l.set_ellipsize(gtk::pango::EllipsizeMode::End);
                        r.append(&l);
                        inner.append(&r);
                    }
                }
                _ => {}
            }
        }
        if done > 0 {
            inner.append(&text(&format!("+ {done} ticked"), "dim-label"));
        }
        if inner.first_child().is_none() && n.photos.is_empty() {
            inner.append(&text("Empty note", "dim-label"));
        }
    } else {
        let i = gtk::Image::from_icon_name("changes-prevent-symbolic");
        i.add_css_class("lock-face");
        i.set_margin_top(10);
        inner.append(&i);
        let l = gtk::Label::new(Some("Locked note"));
        l.set_margin_bottom(8);
        inner.append(&l);
    }
    let chips = adw_wrap();
    if e.locked && e.note.is_some() {
        chips.append(&chip("changes-allow-symbolic", "Unlocked for now"));
    }
    if let Some(r) = e.reminder() {
        let c = chip("alarm-symbolic", &r.label());
        if r.over() {
            c.add_css_class("over");
        }
        chips.append(&c);
    }
    if let Some(n) = &e.note {
        for l in &n.labels {
            chips.append(&chip("", l));
        }
        if n.photos.len() > 1 {
            chips.append(&chip("camera-photo-symbolic", &n.photos.len().to_string()));
        }
    }
    if chips.first_child().is_some() {
        inner.append(&chips);
    }
    if inner.first_child().is_some() {
        all.append(&inner);
    }

    let open = gtk::Button::builder().child(&all).build();
    open.add_css_class("note-card");
    if !e.color().is_empty() {
        open.add_css_class(&format!("c-{}", e.color()));
    }
    open.update_property(&[gtk::accessible::Property::Label(&e.heading())]);
    let (a, f) = (app.clone(), e.file.clone());
    open.connect_clicked(move |_| a.open(&f, false));

    let over = gtk::Overlay::new();
    over.set_child(Some(&open));
    let corner = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    corner.set_halign(gtk::Align::End);
    corner.set_valign(gtk::Align::Start);
    corner.set_margin_top(6);
    corner.set_margin_end(6);
    if e.pinned() {
        let p = gtk::Image::from_icon_name("view-pin-symbolic");
        p.add_css_class("on");
        p.set_margin_end(8);
        corner.append(&p);
    }
    over.add_overlay(&corner);
    note_actions(app, &over, &e.file);
    // The menu is made when it's asked for; a board of hundreds of notes opens faster.
    let right = gtk::GestureClick::builder().button(3).build();
    let (a, f, o) = (app.clone(), e.file.clone(), over.downgrade());
    let menu = Rc::new(move |x: f64, y: f64| {
        let (Some(o), Some(e)) = (o.upgrade(), a.entry(&f)) else {
            return;
        };
        let m = gtk::PopoverMenu::from_model(Some(&note_menu(&e, false)));
        m.set_parent(&o);
        m.set_has_arrow(false);
        m.set_halign(gtk::Align::Start);
        m.set_pointing_to(Some(&gdk::Rectangle::new(x as i32, y as i32, 1, 1)));
        m.connect_closed(|m| {
            // Later: the chosen action runs after this, and needs the menu still in place.
            let m = m.clone();
            glib::timeout_add_local_once(std::time::Duration::from_millis(400), move || {
                m.unparent()
            });
        });
        m.popup();
    });
    let m = menu.clone();
    right.connect_pressed(move |g, _, x, y| {
        g.set_state(gtk::EventSequenceState::Claimed);
        m(x, y);
    });
    over.add_controller(right);
    let keys = gtk::EventControllerKey::new();
    keys.connect_key_pressed(move |_, k, _, mods| {
        if k == gdk::Key::Menu
            || (k == gdk::Key::F10 && mods.contains(gdk::ModifierType::SHIFT_MASK))
        {
            menu(20.0, 20.0);
            return glib::Propagation::Stop;
        }
        glib::Propagation::Proceed
    });
    over.add_controller(keys);

    if drag {
        let d = gtk::DragSource::builder()
            .actions(gdk::DragAction::MOVE)
            .build();
        let (f, o) = (e.file.clone(), open.downgrade());
        d.connect_prepare(move |d, x, y| {
            let o = o.upgrade()?;
            d.set_icon(
                Some(&gtk::WidgetPaintable::new(Some(&o))),
                x as i32,
                y as i32,
            );
            Some(gdk::ContentProvider::for_value(
                &format!("phosphor-note:{f}").to_value(),
            ))
        });
        open.add_controller(d);
        let t = gtk::DropTarget::new(glib::Type::STRING, gdk::DragAction::MOVE);
        let o = open.clone();
        t.connect_enter(move |_, _, _| {
            o.add_css_class("drop-card");
            gdk::DragAction::MOVE
        });
        let o = open.clone();
        t.connect_leave(move |_| o.remove_css_class("drop-card"));
        let (a, f) = (app.clone(), e.file.clone());
        t.connect_drop(move |_, v, _, _| {
            let Some(from) = v
                .get::<String>()
                .ok()
                .and_then(|s| s.strip_prefix("phosphor-note:").map(String::from))
            else {
                return false;
            };
            if from != f {
                // Dropped on a later card: after it. On an earlier one: before it.
                let next = {
                    let s = a.store.borrow();
                    let v: Vec<&str> = s
                        .sorted(Place::Board, "own")
                        .iter()
                        .map(|e| e.file.as_str())
                        .collect();
                    let (x, y) = (
                        v.iter().position(|n| *n == from),
                        v.iter().position(|n| *n == f),
                    );
                    match (x, y) {
                        (Some(x), Some(y)) if x < y => v.get(y + 1).map(|s| s.to_string()),
                        _ => Some(f.clone()),
                    }
                };
                a.store.borrow_mut().move_before(&from, next.as_deref());
                let a = a.clone();
                glib::idle_add_local_once(move || a.refresh());
            }
            true
        });
        open.add_controller(t);
    }
    (over.upcast(), open)
}

fn adw_wrap() -> gtk::FlowBox {
    let f = gtk::FlowBox::builder()
        .selection_mode(gtk::SelectionMode::None)
        .column_spacing(5)
        .row_spacing(5)
        .max_children_per_line(12)
        .homogeneous(false)
        .build();
    f.set_can_target(false);
    f.set_can_focus(false);
    f.set_halign(gtk::Align::Start);
    f
}

/// What can be done to a note, the same on its card and in its editor.
pub fn note_menu(e: &Entry, editor: bool) -> gio::Menu {
    let m = gio::Menu::new();
    let one = gio::Menu::new();
    if e.place == Place::Trash {
        one.append(Some("Put back on the board"), Some("note.unarchive"));
        one.append(Some("Shred now…"), Some("note.shred"));
        m.append_section(None, &one);
        return m;
    }
    let readable = e.note.is_some();
    if !editor {
        one.append(Some("Open in its own window"), Some("note.window"));
        if readable {
            one.append(
                Some(if e.pinned() { "Unpin" } else { "Pin" }),
                Some("note.pin"),
            );
            one.append(Some("Color…"), Some("note.color"));
            one.append(Some("Labels…"), Some("note.labels"));
            one.append(Some("Reminder…"), Some("note.reminder"));
        }
    } else {
        one.append(
            Some(if e.note.as_ref().is_some_and(Note::has_list) {
                "Turn into plain text"
            } else {
                "Turn into a checklist"
            }),
            Some("note.list"),
        );
        if e.note.as_ref().is_some_and(Note::has_list) {
            one.append(Some("Untick all"), Some("note.untick"));
            one.append(Some("Delete ticked items"), Some("note.clear-ticked"));
        }
        one.append(Some("Find in this note"), Some("note.find"));
        one.append(Some("Open in its own window"), Some("note.window"));
    }
    m.append_section(None, &one);
    let two = gio::Menu::new();
    if readable {
        two.append(Some("Make a copy"), Some("note.copy"));
        two.append(Some("Open as a document"), Some("note.document"));
    }
    if !e.locked {
        two.append(Some("Lock with a PIN…"), Some("note.lock"));
    } else if readable {
        two.append(Some("Lock again now"), Some("note.lock"));
        two.append(Some("Remove the lock…"), Some("note.unlock-for-good"));
    }
    m.append_section(None, &two);
    let three = gio::Menu::new();
    three.append(
        Some(if e.place == Place::Archive {
            "Put back on the board"
        } else {
            "Archive"
        }),
        Some(if e.place == Place::Archive {
            "note.unarchive"
        } else {
            "note.archive"
        }),
    );
    three.append(Some("Delete…"), Some("note.delete"));
    m.append_section(None, &three);
    m
}

/// The actions behind `note_menu`, for the note that is `file` when one is used.
pub fn note_actions(
    app: &Shared,
    on: &impl IsA<gtk::Widget>,
    file: &str,
) -> gio::SimpleActionGroup {
    let g = gio::SimpleActionGroup::new();
    let add = |name: &str, f: fn(&Shared, &str)| {
        let act = gio::SimpleAction::new(name, None);
        let (a, file) = (app.clone(), file.to_string());
        act.connect_activate(move |_, _| f(&a, &file));
        g.add_action(&act);
    };
    add("window", |a, f| a.open(f, true));
    add("pin", |a, f| a.change(f, |n| n.pinned = !n.pinned));
    add("color", dialogs::color);
    add("labels", dialogs::labels);
    add("reminder", dialogs::reminder);
    add("copy", |a, f| {
        let a2 = a.clone();
        a.closed_then(f, move |f| {
            let made = a2.store.borrow_mut().copy(f);
            if let Some(new) = a2.ok(made) {
                a2.refresh();
                a2.open(&new, false);
            }
        });
    });
    add("document", dialogs::document);
    add("lock", |a, f| match a.entry(f) {
        Some(e) if e.locked => a.relock_now(f),
        _ => dialogs::lock(a, f),
    });
    add("unlock-for-good", dialogs::remove_lock);
    add("archive", |a, f| a.to(f, Place::Archive));
    add("unarchive", |a, f| a.to(f, Place::Board));
    add("delete", |a, f| a.delete(f));
    add("shred", |a, f| {
        let (a2, f2) = (a.clone(), f.to_string());
        dialogs::confirm_shred(a, f, move || a2.shred(&f2));
    });
    on.insert_action_group("note", Some(&g));
    g
}
