// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dennis Walter Godowsky
//! ~/.config/phosphor-notes/settings.json. Notes themselves are never here.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// The re-lock slider's stops, in minutes. 0 = until Notes quits.
pub const RELOCK: [u32; 7] = [1, 2, 5, 10, 30, 60, 0];

pub fn relock_name(m: u32) -> String {
    match m {
        0 => "Never re-lock (until Notes quits)".into(),
        1 => "1 minute".into(),
        60 => "1 hour".into(),
        m => format!("{m} minutes"),
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Settings {
    pub look: String,
    pub grid: bool,
    pub sort: String,
    pub new_items_top: bool,
    pub done_apart: bool,
    /// "" = ask the first time, then "trash" or "shred".
    pub delete: String,
    pub relock_minutes: u32,
    pub welcomed: bool,
    pub width: i32,
    pub height: i32,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            look: "modern".into(),
            grid: true,
            sort: "own".into(),
            new_items_top: false,
            done_apart: true,
            delete: String::new(),
            relock_minutes: 5,
            welcomed: false,
            width: 1060,
            height: 740,
        }
    }
}

fn path() -> PathBuf {
    gtk::glib::user_config_dir().join("phosphor-notes/settings.json")
}

impl Settings {
    pub fn load() -> Settings {
        std::fs::read(path())
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) {
        let p = path();
        let _ = p.parent().map(std::fs::create_dir_all);
        if let Err(e) =
            crate::store::write_file(&p, &serde_json::to_vec_pretty(self).unwrap_or_default())
        {
            eprintln!("phosphor-notes: settings weren't saved: {e}");
        }
    }
}
