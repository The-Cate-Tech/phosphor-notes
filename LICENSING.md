# Phosphor Notes: Licensing

## This project

GPL-3.0-or-later. Copyright (C) 2026 Dennis Walter Godowsky. The names "Phosphor" and "Phosphor Notes" and the icon are trademarks; see [TRADEMARKS.md](TRADEMARKS.md).

## Rules every Phosphor app follows

- Third-party tools are called as separate programs where possible, never linked unless their licence is compatible and recorded here.
- GPL-2.0-only tools are only ever called as separate programs.
- Nothing proprietary is bundled or redistributed.
- Model weights are never bundled unless their licence allows it and it's recorded here . Chat models are always the user's own GGUFs.
- Artwork (icon, note backgrounds) is original and GPL-3.0-or-later; nothing copied from other note apps (D30).

## What it uses

| Part | Licence | How |
|---|---|---|
| GTK 4, libadwaita | LGPL-2.1-or-later | from the system, linked dynamically |
| `age` crate 0.11 | MIT OR Apache-2.0 | encrypts locked notes (D15); compiled in |
| gtk4-rs, libadwaita-rs | MIT | compiled in |
| serde, serde_json | MIT OR Apache-2.0 | settings and index; compiled in |
| Inter | OFL-1.1 | outlines of five letters in the icon |

Every crate with its version and licence: [THIRD-PARTY.md](THIRD-PARTY.md), made and checked by
`build-aux/gen-third-party.sh`. Checked 2026-12-27: all can be combined with GPL-3.0-or-later.

For 0.2, still to check: llama.cpp (MIT), whisper.cpp or Moonshine, GStreamer, and the licences of
any model that is offered.
