// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dennis Walter Godowsky
//! Looks. "Phosphor Modern" (the default) uses Phosphor Mic's tokens, copied
//! token for token. Light, Dark and "follow the desktop" use libadwaita's own
//! colors. The ten note colors are Notes' own (DECISIONS D46).

use gtk::gdk;

pub const LOOKS: [(&str, &str); 4] = [
    ("modern", "Phosphor Modern"),
    ("dark", "Dark"),
    ("light", "Light"),
    ("system", "Follow the desktop"),
];

/// name, dark card, dark edge, light card, light edge
const NOTE_COLORS: [(&str, &str, &str, &str, &str); 10] = [
    ("red", "#3d1c20", "#7d3a42", "#ffd9d6", "#e8a7a2"),
    ("orange", "#3d2716", "#80522c", "#ffe0c7", "#e9b68c"),
    ("yellow", "#38310f", "#776824", "#fff2b8", "#dfcb74"),
    ("green", "#17351f", "#357445", "#d5f2d9", "#98cfa1"),
    ("teal", "#10343a", "#2b7078", "#cdf0f0", "#8cc9c9"),
    ("blue", "#172c47", "#375f94", "#d5e6ff", "#9dbce8"),
    ("purple", "#2c2145", "#614a94", "#e6dcfb", "#bba6e6"),
    ("pink", "#3f1c33", "#863f6d", "#fcd9ec", "#e3a3c8"),
    ("brown", "#30241b", "#6c523e", "#ecdfd3", "#c9ad94"),
    ("gray", "#292d35", "#565d6b", "#e6e8ec", "#b9bec8"),
];

#[allow(dead_code)]
/// Phosphor MODERN tokens (phosphor/ui/theme.py, `_MODERN`).
mod modern {
    pub const DEFAULT_BG: &str = "#111318"; // window
    pub const DEFAULT_FG: &str = "#e3e6ec";
    pub const PANEL_BG: &str = "#0d0f13"; // header bar
    pub const PANEL_FACE: &str = "#171a21"; // cards / rows
    pub const PANEL_EDGE: &str = "#262b35";
    pub const LABEL: &str = "#c4c9d4";
    pub const DIM: &str = "#737b8a";
    pub const SELECT_BG: &str = "#24314a";
    pub const BTN: &str = "#1b1f27";
    pub const INPUT_BG: &str = "#14171d";
    pub const STATUS_BG: &str = "#0b0d10";
    pub const GREEN: &str = "#4ade80";
    pub const AMBER: &str = "#f2b25c";
    pub const RED: &str = "#f26b6b";
    pub const FONT: &str = r#""Inter", "Noto Sans", "Cantarell", "DejaVu Sans", sans-serif"#;
}

fn base_css(look: &str, dark: bool) -> String {
    let (green, line) = match look {
        "modern" => (modern::GREEN, "rgba(255,255,255,0.20)"),
        _ => ("@accent_color", "alpha(currentColor,0.18)"),
    };
    let mut css = format!(
        r#"
.note-card {{ border: 1px solid {line}; border-radius: 14px; padding: 0; background-image: none; background-color: @card_bg_color; box-shadow: none; font-weight: normal; }}
.note-card:hover {{ border-color: alpha(currentColor,0.45); }}
.note-card:focus-visible {{ outline: 2px solid {green}; outline-offset: 1px; }}
.note-inner {{ padding: 13px 15px; }}
.note-card-title {{ font-weight: 700; font-size: 1.06em; }}
.note-card picture, .note-card .thumb {{ border-radius: 13px 13px 0 0; }}
.chip {{ border: 1px solid alpha(currentColor,0.22); border-radius: 99px; padding: 1px 9px; font-size: 0.83em; }}
flowboxchild {{ padding: 0; }}
.chip.over {{ text-decoration: line-through; opacity: 0.6; }}
.by-line {{ font-size: 0.72em; opacity: 0.5; }}
.section {{ font-weight: 700; font-size: 0.82em; letter-spacing: 1px; opacity: 0.65; }}
.tick {{ border: 1.5px solid alpha(currentColor,0.55); border-radius: 4px; min-width: 11px; min-height: 11px; }}
.tick.done {{ background-color: alpha(currentColor,0.45); }}
.done-text {{ text-decoration: line-through; opacity: 0.55; }}
.note-title {{ font-size: 1.55em; font-weight: 800; background: none; border: none; box-shadow: none; outline: none; padding: 4px 2px; min-height: 0; }}
.note-body textview, .note-body textview text {{ background: none; }}
.note-body {{ font-size: 1.05em; }}
.item-row {{ border-radius: 8px; padding: 1px 2px; }}
.item-row:hover {{ background-color: alpha(currentColor,0.05); }}
.item-row .grip, .item-row .remove {{ opacity: 0.25; }}
.item-row:hover .grip, .item-row:hover .remove {{ opacity: 0.8; }}
.drop-here {{ box-shadow: inset 0 2px 0 0 {green}; }}
.drop-card {{ outline: 2px solid {green}; outline-offset: 2px; }}
.filter, menubutton.filter > button {{ border-radius: 99px; padding: 2px 13px; min-height: 26px; }}
menubutton.filter {{ padding: 0; }}
.filter:checked {{ color: {green}; }}
.swatch {{ min-width: 26px; min-height: 26px; padding: 0; border-radius: 99px; border: 2px solid alpha(currentColor,0.25); }}
.swatch:checked {{ border-color: {green}; }}
.swatch.none {{ background-color: @card_bg_color; }}
.lock-face {{ -gtk-icon-size: 34px; opacity: 0.75; }}
.on {{ color: {green}; }}
.quick {{ border: 1px solid {line}; border-radius: 14px; padding: 4px 6px 4px 16px; background-color: @card_bg_color; }}
"#
    );
    for (name, dbg, dedge, lbg, ledge) in NOTE_COLORS {
        let (bg, edge) = if dark { (dbg, dedge) } else { (lbg, ledge) };
        css.push_str(&format!(
            ".note-card.c-{name} {{ background-color: {bg}; border-color: {edge}; }}\n.swatch.c-{name} {{ background-color: {bg}; }}\n.paper.c-{name}, .paper.c-{name} headerbar, .paper.c-{name} .toolbar {{ background-color: {bg}; }}\n.paper.c-{name} toolbarview > .top-bar, .paper.c-{name} toolbarview > .bottom-bar {{ background-color: {bg}; }}\n"
        ));
    }
    css
}

/// Phosphor Modern as libadwaita colors. libadwaita 1.6+ reads CSS variables,
/// 1.5 reads `@define-color`. 1.5 never gets the variables, which it would warn about.
fn modern_css() -> String {
    use modern::*;
    let pairs: [(&str, &str); 29] = [
        ("window_bg_color", DEFAULT_BG),
        ("window_fg_color", DEFAULT_FG),
        ("view_bg_color", DEFAULT_BG),
        ("view_fg_color", DEFAULT_FG),
        ("headerbar_bg_color", PANEL_BG),
        ("headerbar_fg_color", DEFAULT_FG),
        ("headerbar_border_color", PANEL_EDGE),
        ("headerbar_backdrop_color", PANEL_BG),
        ("headerbar_shade_color", "rgba(0,0,0,0.6)"),
        ("sidebar_bg_color", PANEL_BG),
        ("sidebar_fg_color", DEFAULT_FG),
        ("sidebar_backdrop_color", PANEL_BG),
        ("card_bg_color", PANEL_FACE),
        ("card_fg_color", DEFAULT_FG),
        ("card_shade_color", "rgba(0,0,0,0.5)"),
        ("popover_bg_color", PANEL_FACE),
        ("popover_fg_color", DEFAULT_FG),
        ("dialog_bg_color", PANEL_FACE),
        ("dialog_fg_color", DEFAULT_FG),
        ("accent_bg_color", "#1f6b3d"),
        ("accent_fg_color", "#ffffff"),
        ("accent_color", GREEN),
        ("success_color", GREEN),
        ("success_bg_color", "#1f6b3d"),
        ("warning_color", AMBER),
        ("warning_bg_color", "#7a5520"),
        ("error_color", RED),
        ("destructive_bg_color", "#a63a3a"),
        ("borders", PANEL_EDGE),
    ];
    let new_syntax = adw::major_version() > 1 || adw::minor_version() >= 6;
    let mut css = String::new();
    if new_syntax {
        css.push_str(":root {\n");
        for (k, v) in pairs {
            css.push_str(&format!("  --{}: {v};\n", k.replace('_', "-")));
        }
        css.push_str("}\n");
    }
    // Our own rules above use the @names, which newer versions still understand.
    for (k, v) in pairs {
        css.push_str(&format!("@define-color {k} {v};\n"));
    }
    css.push_str(&format!(
        r#"
window, .background {{ font-family: {FONT}; }}
.dim-label, row .subtitle, preferencesgroup .description {{ color: {DIM}; opacity: 1; }}
row .title {{ color: {LABEL}; }}
.boxed-list, list.boxed-list {{ box-shadow: 0 0 0 1px {PANEL_EDGE}; }}
button.flat:hover, menubutton > button:hover {{ background-color: {BTN}; }}
dropdown > button {{ background-color: {INPUT_BG}; }}
scale trough {{ background-color: {PANEL_EDGE}; }}
scale highlight {{ background-color: {GREEN}; }}
switch:checked, check:checked {{ background-color: #1f6b3d; }}
button.suggested-action {{ background-color: #1f6b3d; color: #ffffff; }}
.navigation-sidebar row:selected {{ background-color: {SELECT_BG}; }}
.navigation-sidebar row:selected label {{ color: {GREEN}; }}
"#
    ));
    css
}

/// Keeps the providers so looks can be switched live.
pub struct Themer {
    base: gtk::CssProvider,
    look: gtk::CssProvider,
}

impl Themer {
    pub fn install() -> Themer {
        let t = Themer {
            base: gtk::CssProvider::new(),
            look: gtk::CssProvider::new(),
        };
        if let Some(display) = gdk::Display::default() {
            gtk::style_context_add_provider_for_display(
                &display,
                &t.look,
                gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
            );
            gtk::style_context_add_provider_for_display(
                &display,
                &t.base,
                gtk::STYLE_PROVIDER_PRIORITY_APPLICATION + 1,
            );
        }
        t
    }

    pub fn apply(&self, look: &str) {
        let sm = adw::StyleManager::default();
        sm.set_color_scheme(match look {
            "light" => adw::ColorScheme::ForceLight,
            "system" => adw::ColorScheme::Default,
            _ => adw::ColorScheme::ForceDark,
        });
        self.look.load_from_string(&if look == "modern" {
            modern_css()
        } else {
            String::new()
        });
        self.base.load_from_string(&base_css(look, sm.is_dark()));
    }
}
