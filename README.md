# Phosphor Notes

Quick notes and to-dos as plain Markdown files in a folder. No database, no lock-in, no cloud.

> **Status: planning.** No code yet. This repo holds the goals, decisions and plans so the idea is fully written down before development starts. Part of the [Phosphor suite](https://github.com/The-Cate-Tech/phosphor-suite) by Cate-Tech.

## End goal

Notes and to-dos live as plain Markdown files you own, with fast search, local voice capture and "ask my notes", and nothing ever leaves the PC or locks you in.

## What it will do

- Plain files: every note is a .md file in a notes folder. Edit them in Pt, sync them with Syncthing, back them up with Rewind. Notes is just a nice window over a folder.
- Voice notes: hold a key, talk, and it's transcribed locally with Whisper (the same models Phosphor already ships). The audio is kept only if you choose.
- Ask my notes: local search with embeddings. "What did I decide about the NAS drives?" returns the notes, with links.
- Reminders: a `- [ ] call the bank @2026-12-22 10:00` line creates a Phosphor Date alarm (proposed, then one click).

## First release (v0.1)

- Folder-based notes, Markdown editor with live preview, tags, fast fuzzy search (share Fi's matcher), checklists, pin.
- Quick capture window (global shortcut through the portal).

See [ROADMAP.md](ROADMAP.md) for what comes after.

## How it fits the suite

Group: **Everyday utilities**.

- Date (reminders)
- Show (slides from a note)
- Fi (fuzzy matcher)
- Pt (edit notes in the terminal)
- Rewind (backups)
- Phosphor (voice "remember to…")

Every Phosphor app follows the same rules: zero telemetry, works fully without AI, a local model may only propose and a person approves, GPL-3.0-or-later, RHEL/Rocky 10+ first.

## Where things will live

| What | Where |
|---|---|
| Settings | `~/.config/phosphor-notes/` |
| App data and the change journal | `~/.local/share/phosphor-notes/journal.jsonl` |
| Cache (safe to delete) | `~/.cache/phosphor-notes/` |
| Phosphor bus socket (off by default) | `$XDG_RUNTIME_DIR/phosphor-notes.sock` (mode 0600) |
| Notes folder | `~/Notes/` or `~/Documents/Notes/` (open question) |
| Search index cache (deletable) | `<notes folder>/.phosphor-notes/` |

## Identity

- Command: `phosphor-notes`
- App ID: `io.github.the_cate_tech.PhosphorNotes`
- Repo: `The-Cate-Tech/phosphor-notes`

## Docs

| File | What's in it |
|---|---|
| [ROADMAP.md](ROADMAP.md) | v0.1 scope, what comes later, milestones |
| [DECISIONS.md](DECISIONS.md) | Every decision so far, numbered, with the reason |
| [ARCHITECTURE.md](ARCHITECTURE.md) | Stack, parts, paths, how Phosphor connects |
| [OPEN-QUESTIONS.md](OPEN-QUESTIONS.md) | What must be decided before code |
| [LICENSING.md](LICENSING.md) | Licence, every dependency and how it's used |
| [PRIVACY.md](PRIVACY.md) | Exactly what touches the network, and what never does |
| [TESTING.md](TESTING.md) | The manual and CI test plan |
| [docs/HANDOFF.md](docs/HANDOFF.md) | The original planning brief, kept as written |
| [docs/ICON.md](docs/ICON.md) | Icon spec |
| [CHANGELOG.md](CHANGELOG.md), [TRADEMARKS.md](TRADEMARKS.md) | History, name and icon rules |

## Licence

GPL-3.0-or-later. Copyright (C) 2026 Dennis Walter Godowsky. See [LICENSE](LICENSE) and [LICENSING.md](LICENSING.md).
