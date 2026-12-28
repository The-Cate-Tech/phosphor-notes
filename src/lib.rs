// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dennis Walter Godowsky
//! Phosphor Notes' engine: everything the app does to a note happens here, so
//! the window, the command line and the tests all run the same code.

pub mod date;
pub mod find;
pub mod lock;
pub mod note;
pub mod odt;
pub mod remind;
pub mod rich;
pub mod selftest;
pub mod settings;
pub mod store;

pub const APP_ID: &str = "io.github.the_cate_tech.PhosphorNotes";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
