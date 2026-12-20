# Phosphor Notes: Licensing

## This project

GPL-3.0-or-later. Copyright (C) 2026 Dennis Walter Godowsky. The names "Phosphor" and "Phosphor Notes" and the icon are trademarks; see [TRADEMARKS.md](TRADEMARKS.md).

## Rules every Phosphor app follows

- Third-party tools are called as separate programs where possible, never linked unless their licence is compatible and recorded here.
- GPL-2.0-only tools are only ever called as separate programs.
- Nothing proprietary is bundled or redistributed. Where a proprietary component is needed, the app points to the vendor or distro source and shows its licence before install.
- Model weights are never bundled; users load their own.

## Dependencies and notes (from planning; verify each before use)

- whisper.cpp and llama.cpp are MIT. Whisper model weights: record their licence (MIT at last check; verify).
- Syncthing (MPL-2.0) isn't bundled. Notes just detects it and explains it.
- The Markdown parser: pick a GPL-compatible crate and record it.

## To verify before code

- [ ] Every item above checked against its current upstream licence file, with the date checked.
- [ ] Every Rust crate or Python package added gets a row here: name, licence, how it's used.
- [ ] Bundled fonts: Inter (OFL) and any others, with their licence files.
