# Phosphor Notes

A notepad and sticky-note replacement for Linux: notes as cards on a board,
checklists, colours, labels, reminders, voice memos and PIN-locked notes. Every
note is a file in `~/Documents/Phosphor Notes/`. Zero telemetry, no account,
no cloud.

> **Status: planning, new direction.** No code yet. On 2026-12-21 the plan
> changed from a Markdown editor over a folder to an everyday notepad for
> everyone (see [What changed](#what-changed)). Building starts after the open
> questions are answered. Part of the
> [Phosphor suite](https://github.com/The-Cate-Tech/phosphor-suite) by Cate-Tech.

## What it will do

- **Notes as cards**: a list or a grid, with colours, pinned notes on top,
  labels (up to 50, several per note), archive, and a 7-day trash or instant
  **Shred**.
- **Checklists**: nested items you drag in and out, drag to reorder, ticked
  items drop to the bottom, "Uncheck all" for lists you reuse.
- **Lock a note with a PIN**: click the padlock at the top of the note. Use the
  shared Phosphor Notes PIN or one just for that note. Locked notes are
  encrypted on disk, not just hidden.
- **Formatting**: headings, bold, italic, underline; undo, redo, find in note,
  version history.
- **Reminders** as GNOME notifications, **photos** and **voice memos** in a note.
- **Later, with a local model** (your own GGUF, loaded with one button and
  ejected with another): "Help me make a list", title suggestions, voice memo
  transcripts and smarter search. Nothing is downloaded or sent anywhere.
- **Later, with Phosphor**: make and update notes from Phosphor's chat.

The full list, with what comes when: [docs/FEATURES.md](docs/FEATURES.md).

## What changed

The first plan (2026-12-19, kept in [docs/HANDOFF.md](docs/HANDOFF.md)) was a
Markdown editor for people who like plain files. Dennis's mission for Notes is
broader: a replacement for the notepads and sticky notes people actually use,
that anyone can pick up, with privacy built in. The good parts of the first plan
stay: notes are still plain files you own, readable without the app, and the
model features are still local only. What's new: the board, checklists, colours,
PIN locks, reminders, voice and photos, and a "Load model" button so Notes
doesn't need Phosphor running. No release was ever made from the old plan, so
there's no old version to replace. Reasons, one by one:
[DECISIONS.md](DECISIONS.md), D12 onward.

## Releases

| Version | What |
|---|---|
| 0.1 | Everything above except the model, Phosphor and drawing features. No network at all. |
| 0.2 | Local model, voice memo transcripts, opt-in link previews |
| 0.3 | Phosphor |
| Roadmap | Drawing, text from photos, Phosphor Listen, Android |

Details: [ROADMAP.md](ROADMAP.md). The split is proposed and waiting on
Dennis's OK ([OPEN-QUESTIONS.md](OPEN-QUESTIONS.md)).

## How it fits the suite

Group: **Everyday utilities**.

- **Phosphor Doc-Docs**: "Open as a document" when a note grows up
- **Phosphor Files**: the shared typo-tolerant search; where exported notes show up
- **Phosphor Date**: reminders, optionally
- **Rewind**: backs up `~/Documents`, so notes come along
- **Phosphor**: create and update notes from chat (0.3)

Every Phosphor app follows the same rules: zero telemetry, works fully without
AI, a local model may only propose and a person approves, GPL-3.0-or-later,
RHEL/Rocky 10+ first.

## Where things will live

| What | Where |
|---|---|
| Notes (one file each) | `~/Documents/Phosphor Notes/` |
| Archive, Trash | `~/Documents/Phosphor Notes/Archive/`, `.../Trash/` |
| Photos and voice memos | `~/Documents/Phosphor Notes/attachments/` |
| Board order, search cache, version history | `~/Documents/Phosphor Notes/.phosphor-notes/` |
| Settings | `~/.config/phosphor-notes/` |
| Phosphor bus socket (off by default) | `$XDG_RUNTIME_DIR/phosphor-notes.sock` (mode 0600) |

## Identity

- Name: Phosphor Notes
- Command: `phosphor-notes`
- App ID: `io.github.the_cate_tech.PhosphorNotes`
- Repo: `The-Cate-Tech/phosphor-notes`
- Icon: a black spiral notepad with white rings and a tick box, "Notes" in green ([docs/ICON.md](docs/ICON.md))

## Docs

| File | What's in it |
|---|---|
| [docs/FEATURES.md](docs/FEATURES.md) | Every feature, and which release it's in |
| [ROADMAP.md](ROADMAP.md) | Releases, and what must happen before code |
| [DECISIONS.md](DECISIONS.md) | Every decision, numbered, with the reason |
| [OPEN-QUESTIONS.md](OPEN-QUESTIONS.md) | What Dennis still needs to decide |
| [ARCHITECTURE.md](ARCHITECTURE.md) | Stack, parts, file format, how models and Phosphor connect |
| [PRIVACY.md](PRIVACY.md) | Exactly what touches the network, and what a PIN does and doesn't protect |
| [LICENSING.md](LICENSING.md) | Licence, every dependency and how it's used |
| [TESTING.md](TESTING.md) | The test plan |
| [docs/HANDOFF.md](docs/HANDOFF.md) | The first plan, superseded, kept as history |
| [CHANGELOG.md](CHANGELOG.md), [TRADEMARKS.md](TRADEMARKS.md) | History, name and icon rules |

## Licence

GPL-3.0-or-later. Copyright (C) 2026 Dennis Walter Godowsky. See [LICENSE](LICENSE) and [LICENSING.md](LICENSING.md).
