# Phosphor Notes: Licensing

## This project

GPL-3.0-or-later. Copyright (C) 2026 Dennis Walter Godowsky. The names "Phosphor" and "Phosphor Notes" and the icon are trademarks; see [TRADEMARKS.md](TRADEMARKS.md).

## Rules every Phosphor app follows

- Third-party tools are called as separate programs where possible, never linked unless their licence is compatible and recorded here.
- GPL-2.0-only tools are only ever called as separate programs.
- Nothing proprietary is bundled or redistributed.
- Model weights are never bundled unless their licence allows it and it's recorded here (open question 7 for the speech model). Chat models are always the user's own GGUFs.
- Artwork (icon, note backgrounds) is original and GPL-3.0-or-later; nothing copied from other note apps (D30).

## Planned dependencies (verify each before use)

| Part | Licence (at planning time) | Used for |
|---|---|---|
| GTK4, libadwaita | LGPL-2.1-or-later | Window, from the system |
| GStreamer | LGPL-2.1-or-later | Recording and playing voice memos, from the system |
| `age` crate | MIT or Apache-2.0 | Encrypting locked notes (D15) |
| llama.cpp | MIT | Running the user's GGUF (0.2) |
| whisper.cpp / Moonshine via sherpa-onnx | MIT / MIT / Apache-2.0 | Voice memo transcripts (0.2); model weight licences to be checked |
| A Markdown parser crate | to choose: must be GPL-compatible | Reading and writing notes |
| Inter font | OFL-1.1 | The suite font |

## To verify before code

- [ ] Every row above checked against its current upstream licence file, with the date checked.
- [ ] Every Rust crate added gets a row: name, licence, how it's used.
- [ ] The speech model's weights licence, if it's bundled or downloaded.
