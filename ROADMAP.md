# Phosphor Notes: Roadmap

## End goal

Notes and to-dos live as plain Markdown files you own, with fast search, local voice capture and "ask my notes", and nothing ever leaves the PC or locks you in.

## Milestones

| Version | Meaning |
|---|---|
| 0.0 (now) | Planning repo. Docs only. Open questions answered here first. |
| 0.1 | First usable release: the scope below, all packages, tested on Rocky 10 first. |
| 0.2+ | The "Later" list, one item at a time, each with its own decision entry. |
| 1.0 | Feature-complete for the end goal, tested on Petra and clean installs, docs current. |

## v0.1 scope

- Folder-based notes, Markdown editor with live preview, tags, fast fuzzy search (share Fi's matcher), checklists, pin.
- Quick capture window (global shortcut through the portal).

## Later

- Voice notes, ask my notes, Date reminders.
- Notes → Show ("make slides from this note").
- Phone access through Link.
- Google Keep export import (Takeout).

## Before code starts

1. Answer [OPEN-QUESTIONS.md](OPEN-QUESTIONS.md) and move each answer into [DECISIONS.md](DECISIONS.md).
2. Verify and record every licence listed in [LICENSING.md](LICENSING.md).
3. Make the icon with `tools/make-icon.py` per [docs/ICON.md](docs/ICON.md).
4. Copy the design tokens from Phosphor Mic.
