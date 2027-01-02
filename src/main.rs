// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dennis Walter Godowsky
//! Phosphor Notes: the window, and a few commands for the terminal (D11).

mod app;
mod board;
mod dialogs;
mod editor;
mod theme;
mod update_check;

use adw::prelude::*;
use gtk::{gio, glib};
use phosphor_notes::find::Filter;
use phosphor_notes::note::{Block, Item, Note};
use phosphor_notes::store::{default_dir, Place, Store};
use phosphor_notes::{remind, selftest, APP_ID, VERSION};
use std::cell::RefCell;
use std::process::ExitCode;
use std::rc::Rc;

const HELP: &str = "Phosphor Notes: notes, checklists and sticky notes as plain files

  phosphor-notes                    open the board
  phosphor-notes --new              open a new note in its own small window
  phosphor-notes --background       only ring reminders (starts with your session)

In the terminal, without a window:
  phosphor-notes list               the notes on your board
  phosphor-notes find WORDS         search, typing mistakes allowed
  phosphor-notes show TITLE         print a note
  phosphor-notes add TEXT           make a note
  phosphor-notes todo TITLE ITEM…   make a checklist
  phosphor-notes --selftest         check that everything works here
  phosphor-notes --version

Notes are files in Documents/Phosphor Notes. Set PHOSPHOR_NOTES_DIR to use another folder.";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("--help" | "-h" | "help") => {
            println!("{HELP}");
            ExitCode::SUCCESS
        }
        Some("--version" | "-V") => {
            println!("phosphor-notes {VERSION}");
            ExitCode::SUCCESS
        }
        Some("--selftest") => ExitCode::from(selftest::run() as u8),
        Some("list" | "find" | "show" | "add" | "todo") => match terminal(&args) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("phosphor-notes: {e}");
                ExitCode::FAILURE
            }
        },
        None | Some("--new" | "--background") => window(),
        Some(x) => {
            eprintln!("phosphor-notes: no such command: {x}\n\n{HELP}");
            ExitCode::from(2)
        }
    }
}

fn terminal(args: &[String]) -> Result<(), String> {
    let rest = &args[1..];
    let mut s = Store::open(&default_dir())?;
    let line = |e: &phosphor_notes::store::Entry| {
        let mut l = e.heading();
        if e.pinned() {
            l = format!("* {l}");
        }
        if let Some(r) = e.reminder().filter(|r| !r.over()) {
            l.push_str(&format!("  [{}]", r.label()));
        }
        if let Some(n) = e.note.as_ref().filter(|n| !n.labels.is_empty()) {
            l.push_str(&format!("  ({})", n.labels.join(", ")));
        }
        println!("{l}");
    };
    if args[0] != "list" && rest.is_empty() {
        return Err(format!("{} needs some words after it", args[0]));
    }
    match args[0].as_str() {
        "list" => s.sorted(Place::Board, "own").into_iter().for_each(line),
        "find" => {
            let f = Filter {
                text: rest.join(" "),
                ..Default::default()
            };
            let mut hits: Vec<_> = s
                .notes
                .iter()
                .filter(|e| e.place != Place::Trash)
                .filter_map(|e| f.score(e).map(|n| (n, e)))
                .collect();
            hits.sort_by_key(|h| h.0);
            if hits.is_empty() {
                return Err("nothing found (locked notes aren't searched)".into());
            }
            hits.into_iter().for_each(|h| line(h.1));
        }
        "show" => {
            let want = rest.join(" ").to_lowercase();
            let e = s
                .notes
                .iter()
                .find(|e| {
                    e.place != Place::Trash
                        && e.note.is_some()
                        && e.heading().to_lowercase() == want
                })
                .ok_or("no unlocked note with that title")?;
            let n = e.note.as_ref().unwrap();
            for b in &n.blocks {
                match b {
                    Block::Text(t) => println!("{}", phosphor_notes::rich::plain(t)),
                    Block::List(l) => l
                        .iter()
                        .for_each(|i| println!("[{}] {}", if i.done { 'x' } else { ' ' }, i.text)),
                }
            }
        }
        "add" => {
            let t = rest.join(" ").replace("\r\n", "\n");
            let lines: Vec<_> = t
                .split('\n')
                .map(|l| {
                    let mut line = phosphor_notes::rich::Line::default();
                    l.chars().for_each(|c| line.push(c, Default::default()));
                    line
                })
                .collect();
            println!(
                "{}",
                s.create(Note {
                    blocks: vec![Block::Text(phosphor_notes::rich::write(&lines))],
                    ..Note::new()
                })?
            );
        }
        _ => {
            let items: Vec<Item> = rest[1..]
                .iter()
                .map(|t| Item {
                    text: t.replace('\n', " "),
                    done: false,
                })
                .collect();
            if items.is_empty() {
                return Err("todo needs a title and at least one item".into());
            }
            println!(
                "{}",
                s.create(Note {
                    title: rest[0].clone(),
                    blocks: vec![Block::List(items)],
                    ..Note::new()
                })?
            );
        }
    }
    Ok(())
}

fn window() -> ExitCode {
    // Window class = app ID, so the window, launcher and icon match.
    glib::set_prgname(Some(APP_ID));
    glib::set_application_name("Phosphor Notes");
    let gapp = adw::Application::builder()
        .application_id(APP_ID)
        .flags(gio::ApplicationFlags::HANDLES_COMMAND_LINE)
        .build();
    let state: Rc<RefCell<Option<app::Shared>>> = Rc::default();
    let s = state.clone();
    gapp.connect_startup(move |g| {
        let schema = gio::SettingsSchemaSource::default()
            .and_then(|s| s.lookup("org.gnome.desktop.interface", true));
        if schema.is_some_and(|s| s.has_key("clock-format")) {
            let twelve =
                gio::Settings::new("org.gnome.desktop.interface").string("clock-format") == "12h";
            remind::TWELVE.store(twelve, std::sync::atomic::Ordering::Relaxed);
        }
        gtk::Window::set_default_icon_name(APP_ID);
        match app::App::new(g) {
            Ok(a) => *s.borrow_mut() = Some(a),
            Err(e) => eprintln!("phosphor-notes: {e}"),
        }
    });
    let s = state.clone();
    gapp.connect_command_line(move |g, c| {
        let args: Vec<String> = c
            .arguments()
            .iter()
            .skip(1)
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        let Some(a) = s.borrow().clone() else {
            // The notes folder can't be used: say so where it's seen.
            let w = adw::ApplicationWindow::builder()
                .application(g)
                .default_width(460)
                .default_height(320)
                .build();
            let why = Store::open(&default_dir()).err().unwrap_or_default();
            w.set_content(Some(
                &adw::StatusPage::builder()
                    .icon_name("dialog-warning-symbolic")
                    .title("Notes can't use its folder")
                    .description(glib::markup_escape_text(&why))
                    .build(),
            ));
            w.present();
            return glib::ExitCode::FAILURE;
        };
        match args.first().map(String::as_str) {
            Some("--background") => {}
            Some("--new") => {
                let made = a.store.borrow_mut().create(Note::new());
                if let Some(f) = a.ok(made) {
                    a.open(&f, true);
                }
            }
            _ => {
                a.show_board();
            }
        }
        glib::ExitCode::SUCCESS
    });
    let s = state.clone();
    gapp.connect_shutdown(move |_| {
        if let Some(a) = s.borrow().as_ref() {
            a.flush();
        }
    });
    ExitCode::from(gapp.run().get())
}
