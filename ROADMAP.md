# Phosphor Notes: Roadmap

## End goal

The notepad and sticky notes people actually use, rebuilt for Linux with
privacy first: notes you own as plain files, PIN locks that really encrypt,
no account and no cloud, and local AI only when you load a model yourself.

## Releases

Confirmed by Dennis on 2026-12-21 (D32).

| Version | What | Network |
|---|---|---|
| 0.0 | Planning repo. Docs only. | none |
| **0.1 (now)** | Board (list and grid), colours, themes, pop-out sticky windows; checklists (tick, reorder, convert, uncheck all, delete checked); pin, sort, labels, archive, Trash and Shred, copies; formatting, undo/redo, find; PIN locks; photos; reminders, also to Phosphor Date; search with filters; keyboard shortcuts; "new note" shortcut; "Open as a document" (.odt) | none |
| **0.2** | Version history (D44); voice memos with transcripts; Load model / Eject with an opt-in starter model; Help me make a list; title suggestions; smarter search and automatic categories; illustrated backgrounds; link previews (opt-in); notes in GNOME's Activities search | link previews only, when turned on |
| **0.3** | Phosphor bus: create, add, tick, find and save notes from Phosphor's chat | none |
| Roadmap | Formatting inside list items; a link from a note to the document made from it (D24); clickable web links; nested checklist items (D37); Android, and how phone and PC share notes (D41); drawing and photo markup (mouse, then tablets); handwriting search; text from photos with Phosphor; Phosphor Listen; intelligence slider; sharing to Doc-Docs or Phosphor (D36); home-screen widgets on Android | |
| 1.0 | 0.1–0.3 complete, tested on a real PC and clean installs, docs current | |

Why the order: Notes has to work well for someone who never loads a model
before anything AI is added (D28). Building will be labour-intensive, so each
release is something usable on its own.
