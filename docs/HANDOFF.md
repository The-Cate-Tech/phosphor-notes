> **Superseded on 2026-12-21** by the new direction (DECISIONS D12, [FEATURES.md](FEATURES.md)).
> Kept as written when the repo was created, as history. Nothing was ever built or released from it.

# Phosphor Notes — Handoff

Quick notes and to-dos as plain Markdown files in a folder. No database, no lock-in, no cloud.

- Repo The-Cate-Tech/phosphor-notes. App ID io.github.the_cate_tech.PhosphorNotes. Command `phosphor-notes`.
- Icon: a black spiral notepad with white rings across the top and a white tick box, "Notes" in green. This differs from Doc Doc's ruled sheet.
- Stack: Rust + GTK4/libadwaita (GtkSourceView for editing).

## What sets it apart

- Plain files: every note is a .md file in a notes folder. Edit them in Pt, sync them with Syncthing, back them up with Rewind. Notes is just a nice window over a folder.
- Voice notes: hold a key, talk, and it's transcribed locally with Whisper (the same models Phosphor already ships). The audio is kept only if you choose.
- Ask my notes: local search with embeddings. "What did I decide about the NAS drives?" returns the notes, with links.
- Reminders: a `- [ ] call the bank @2026-12-22 10:00` line creates a Phosphor Date alarm (proposed, then one click).

## v0.1 scope

- Folder-based notes, Markdown editor with live preview, tags, fast fuzzy search (share Fi's matcher), checklists, pin.
- Quick capture window (global shortcut through the portal).

## Later

- Voice notes, ask my notes, Date reminders.
- Notes → Show ("make slides from this note").
- Phone access through Link.
- Google Keep export import (Takeout).

## Phosphor and local models

- An embedding GGUF builds a local index, stored beside the notes as a cache, deletable at any time.
- A chat model answers questions only from retrieved notes, citing each one. If the notes don't contain the answer, it says so.
- Bus tools: `search`, `ask`, `create`, `append`. Phosphor can file "remember to…" voice requests as notes.
- Fence: Notes writes only inside the notes folder. Phosphor can create and append, but never delete or overwrite.

## Licensing notes

- whisper.cpp and llama.cpp are MIT. Whisper model weights: record their licence (MIT at last check; verify).
- Syncthing (MPL-2.0) isn't bundled. Notes just detects it and explains it.
- The Markdown parser: pick a GPL-compatible crate and record it.

## Open questions for Dennis

1. What's the default notes folder: ~/Notes or ~/Documents/Notes?
2. Should Notes read existing Google Keep exports in v0.1, or later?
