// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dennis Walter Godowsky
//! When a reminder rings. Times are the clock on the wall where you are: a
//! 9:00 reminder is at 9:00 after a trip or a clock change too.

use gtk::glib::{DateTime, TimeZone};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Repeat {
    #[default]
    Once,
    Daily,
    Weekly,
    Monthly,
    Yearly,
}

impl Repeat {
    pub const ALL: [Repeat; 5] = [
        Repeat::Once,
        Repeat::Daily,
        Repeat::Weekly,
        Repeat::Monthly,
        Repeat::Yearly,
    ];

    pub fn id(self) -> &'static str {
        ["", "daily", "weekly", "monthly", "yearly"][self as usize]
    }
    pub fn name(self) -> &'static str {
        [
            "Once",
            "Every day",
            "Every week",
            "Every month",
            "Every year",
        ][self as usize]
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reminder {
    /// YYYY-MM-DDTHH:MM
    pub at: String,
    pub repeat: Repeat,
}

impl Reminder {
    pub fn read(s: &str) -> Option<Reminder> {
        let mut w = s.split_whitespace();
        let at = w.next()?.to_string();
        let id = w.next().unwrap_or("");
        let r = Reminder {
            at,
            repeat: Repeat::ALL.into_iter().find(|r| r.id() == id)?,
        };
        (r.at.len() == 16 && r.start().is_some()).then_some(r)
    }

    pub fn write(&self) -> String {
        format!("{} {}", self.at, self.repeat.id())
            .trim()
            .to_string()
    }

    pub fn start(&self) -> Option<DateTime> {
        DateTime::from_iso8601(&format!("{}:00", self.at), Some(&TimeZone::local())).ok()
    }

    fn occurrence(&self, start: &DateTime, n: i32) -> Option<DateTime> {
        match self.repeat {
            Repeat::Once => (n == 0).then(|| start.clone()),
            Repeat::Daily => start.add_days(n).ok(),
            Repeat::Weekly => start.add_weeks(n).ok(),
            Repeat::Monthly => start.add_months(n).ok(),
            Repeat::Yearly => start.add_years(n).ok(),
        }
    }

    /// The first time it rings after `t`.
    pub fn next(&self, t: &DateTime) -> Option<DateTime> {
        let start = self.start()?;
        (0..40_000)
            .map_while(|n| self.occurrence(&start, n))
            .find(|o| o > t)
    }

    /// The latest time it should have rung by `now` and hasn't, given when it last did.
    pub fn due(&self, now: &DateTime, rang: Option<&DateTime>) -> Option<DateTime> {
        let start = self.start()?;
        let last = (0..40_000)
            .map_while(|n| self.occurrence(&start, n))
            .take_while(|o| o <= now)
            .last()?;
        let new = rang.is_none_or(|r| last > *r);
        // Something from weeks ago (a folder copied from another computer) isn't news.
        let fresh = now.difference(&last).as_days() < 7;
        (new && fresh).then_some(last)
    }

    /// "Today 18:00", "Sat, Dec 26, 09:00 · Every week"
    pub fn label(&self) -> String {
        let Some(now) = DateTime::now_local().ok() else {
            return self.at.clone();
        };
        let when = self.next(&now).or_else(|| self.start());
        let text = when.map(|w| say(&w)).unwrap_or_else(|| self.at.clone());
        match self.repeat {
            Repeat::Once => text,
            r => format!("{text} · {}", r.name()),
        }
    }

    pub fn over(&self) -> bool {
        DateTime::now_local().is_ok_and(|n| self.next(&n).is_none())
    }
}

/// Clock as GNOME shows it: 9:00 PM or 21:00.
pub static TWELVE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn clock() -> &'static str {
    if TWELVE.load(std::sync::atomic::Ordering::Relaxed) {
        "%-I:%M %p"
    } else {
        "%H:%M"
    }
}

/// "9", "9:30", "21:15", "9pm", "9:30 p.m." as 24-hour HH:MM.
pub fn read_time(s: &str) -> Option<String> {
    let s: String = s
        .to_lowercase()
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '.')
        .collect();
    let (num, half) = match (s.strip_suffix("am"), s.strip_suffix("pm")) {
        (Some(n), _) => (n, Some(0)),
        (_, Some(n)) => (n, Some(12)),
        _ => (s.as_str(), None),
    };
    let (h, m) = num.split_once(':').unwrap_or((num, "0"));
    if h.is_empty() || h.len() > 2 || m.is_empty() || m.len() > 2 {
        return None;
    }
    let (mut h, m): (u32, u32) = (h.parse().ok()?, m.parse().ok()?);
    if let Some(add) = half {
        if !(1..=12).contains(&h) {
            return None;
        }
        h = h % 12 + add;
    }
    (h < 24 && m < 60).then(|| format!("{h:02}:{m:02}"))
}

pub fn say(w: &DateTime) -> String {
    let day = |d: &DateTime| d.format("%F").map(String::from).unwrap_or_default();
    let now = DateTime::now_local().ok();
    let days = |n: i32| {
        now.as_ref()
            .and_then(|t| t.add_days(n).ok())
            .map(|t| day(&t))
    };
    let f = if Some(day(w)) == days(0) {
        "Today @"
    } else if Some(day(w)) == days(1) {
        "Tomorrow @"
    } else if now.as_ref().is_some_and(|n| n.year() == w.year()) {
        "%a, %b %-d, @"
    } else {
        "%b %-d, %Y, @"
    };
    w.format(&f.replace('@', clock()))
        .map(String::from)
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t(s: &str) -> DateTime {
        DateTime::from_iso8601(&format!("{s}:00"), Some(&TimeZone::local())).unwrap()
    }
    fn at(d: Option<DateTime>) -> String {
        d.map(|d| d.format("%FT%H:%M").unwrap().into())
            .unwrap_or_default()
    }

    #[test]
    fn rings_once_or_again_and_again() {
        let once = Reminder::read("2026-12-26T09:00").unwrap();
        assert_eq!(at(once.due(&t("2026-12-26T08:59"), None)), "");
        assert_eq!(
            at(once.due(&t("2026-12-26T09:00"), None)),
            "2026-12-26T09:00"
        );
        assert_eq!(
            at(once.due(&t("2026-12-26T09:01"), Some(&t("2026-12-26T09:00")))),
            ""
        );
        assert_eq!(at(once.due(&t("2027-02-01T09:01"), None)), "", "weeks old");
        assert_eq!(at(once.next(&t("2026-12-26T09:00"))), "");
        let week = Reminder::read("2026-12-26T09:00 weekly").unwrap();
        assert_eq!(at(week.next(&t("2026-12-26T09:00"))), "2027-01-02T09:00");
        // The PC was off for two weeks: it rings once, not twice.
        assert_eq!(
            at(week.due(&t("2027-01-10T12:00"), Some(&t("2026-12-26T09:00")))),
            "2027-01-09T09:00"
        );
        let month = Reminder::read("2027-01-31T08:00 monthly").unwrap();
        assert_eq!(at(month.next(&t("2027-02-01T00:00"))), "2027-02-28T08:00");
        assert_eq!(at(month.next(&t("2027-03-01T00:00"))), "2027-03-31T08:00");
    }

    #[test]
    fn reads_the_time_people_type() {
        for (s, t) in [
            ("9", "09:00"),
            ("9:30", "09:30"),
            ("9pm", "21:00"),
            ("12 AM", "00:00"),
            ("12:05 p.m.", "12:05"),
            ("21:15", "21:15"),
        ] {
            assert_eq!(read_time(s).as_deref(), Some(t), "{s}");
        }
        for s in ["", "25", "13pm", "9:75", "soon", ":30"] {
            assert_eq!(read_time(s), None, "{s}");
        }
    }

    #[test]
    fn nonsense_is_refused() {
        for s in [
            "",
            "tomorrow",
            "2026-13-01T09:00",
            "2026-12-01T09:00 hourly",
            "2026-12-01",
        ] {
            assert!(Reminder::read(s).is_none(), "{s}");
        }
        let r = "2026-12-26T09:00 yearly";
        assert_eq!(Reminder::read(r).unwrap().write(), r);
    }
}
