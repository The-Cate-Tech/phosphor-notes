// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dennis Walter Godowsky
//! Offers a note's reminder to Phosphor Date (DECISIONS D43). It goes over Date's
//! socket file on this computer; Date opens its own editor, filled in, and only
//! the person saves it there. Only the title and time are sent, never the note.

use crate::remind::{Reminder, Repeat};
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::time::Duration;

#[derive(Debug, PartialEq, Eq)]
pub enum Answer {
    Saved,
    Cancelled,
    /// Date isn't open, or its switch is off.
    NoAnswer,
    Refused(String),
}

fn sockets() -> Vec<PathBuf> {
    let Some(run) = std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from) else {
        return vec![];
    };
    vec![
        run.join("phosphor-date.sock"),
        run.join("app/io.github.the_cate_tech.PhosphorDate/phosphor-date.sock"),
    ]
}

pub fn available() -> bool {
    sockets().iter().any(|s| UnixStream::connect(s).is_ok())
}

pub fn request(title: &str, r: &Reminder) -> Value {
    let (date, time) = r.at.split_once('T').unwrap_or((&r.at, ""));
    let repeat = if r.repeat == Repeat::Once {
        "none"
    } else {
        r.repeat.id()
    };
    json!({"id": 1, "tool": "propose_event", "args": {
        "title": title, "date": date, "time": time, "repeat": repeat, "alarm_minutes": 0,
        "source": "Phosphor Notes", "reason": "a reminder on a note"}})
}

/// Waits until the person answers in Date, so call it off the window's thread.
pub fn propose(title: &str, r: &Reminder) -> Answer {
    let Some(mut s) = sockets().iter().find_map(|p| UnixStream::connect(p).ok()) else {
        return Answer::NoAnswer;
    };
    let _ = s.set_read_timeout(Some(Duration::from_secs(1800)));
    if writeln!(s, "{}", request(title, r)).is_err() {
        return Answer::NoAnswer;
    }
    let mut line = String::new();
    if BufReader::new(s).read_line(&mut line).unwrap_or(0) == 0 {
        return Answer::NoAnswer;
    }
    match serde_json::from_str::<Value>(&line) {
        Ok(v) if v["ok"] == true && v["result"]["saved"] == true => Answer::Saved,
        Ok(v) if v["ok"] == true => Answer::Cancelled,
        Ok(v) => Answer::Refused(v["error"].as_str().unwrap_or("no reason given").into()),
        Err(_) => Answer::NoAnswer,
    }
}
