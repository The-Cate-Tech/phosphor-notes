# Phosphor Notes: Roadmap

## End goal

The notepad and sticky notes people actually use, rebuilt for Linux with
privacy first: notes you own as plain files, PIN locks that really encrypt,
no account and no cloud, and local AI only when you load a model yourself.

## Releases

Confirmed by Dennis on 2026-12-21 (D32).

| Version | What | Network |
|---|---|---|
| 0.0 (now) | Planning repo. Docs only. | none |
| **0.1** | Board (list and grid), colours, themes, pop-out sticky windows; checklists (tick, reorder, convert, uncheck all, delete checked); pin, sort, labels, archive, Trash and Shred, copies; formatting, undo/redo, find, version history; PIN locks; photos; reminders; search with filters; keyboard shortcuts; "new note" shortcut; "Open as a document" (.odt) | none |
| **0.2** | Voice memos with transcripts; Load model / Eject with an opt-in starter model; Help me make a list; title suggestions; smarter search and automatic categories;  illustrated backgrounds; link previews (opt-in); notes in GNOME's Activities search | link previews only, when turned on |
| **0.3** | Phosphor bus: create, add, tick, find and save notes from Phosphor's chat | none |
| Roadmap | Nested checklist items (D37); Android, and how phone and PC share notes (D41); drawing and photo markup (mouse, then tablets); handwriting search; text from photos with Phosphor; Phosphor Listen; intelligence slider; sharing to Doc-Docs or Phosphor (D36) with home-screen widgets on Android | |
| 1.0 | 0.1–0.3 complete, tested on Petra and clean installs, docs current | |

Why the order: Notes has to work well for someone who never loads a model
before anything AI is added (D28). Building will be labour-intensive, so each
release is something usable on its own.

## Before code starts

1. Answer [OPEN-QUESTIONS.md](OPEN-QUESTIONS.md).
2. Verify and record every licence in [LICENSING.md](LICENSING.md).
3. Make the icon with `tools/make-icon.py` per [docs/ICON.md](docs/ICON.md).
4. Copy the design tokens from Phosphor Mic.
5. Write the note file format (D14) as a short spec with examples, including a
   locked note, before writing the editor.
