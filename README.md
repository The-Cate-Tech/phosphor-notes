# Phosphor Notes

A notepad and sticky notes for Linux: notes and checklists as cards on a board, colors, labels,
photos, reminders, and PIN locks that really encrypt. Every note is a plain file in
`~/Documents/Phosphor Notes/`. No account, no cloud, no telemetry.

![The board](docs/screenshots/board.png)

Part of the [Phosphor suite](https://github.com/The-Cate-Tech/phosphor-suite) by Cate-Tech, made
for Rocky Linux and RHEL 10 first.

## Install

Rocky, AlmaLinux or RHEL 10, and Fedora. Once per computer, add the Phosphor repository:

```
sudo dnf install https://the-cate-tech.github.io/phosphor-packages/phosphor-repo.rpm
```

Then find **Phosphor Notes** in GNOME Software, or:

```
sudo dnf install phosphor-notes
```

Updates come with your other updates.

## What it does

- **Board:** a grid or a list, pinned notes on top, your own order by dragging, ten colors, up to
  50 labels, archive, and a 7-day Trash or instant **Shred**.
- **Checklists:** tick, drag to move, ticked items drop to the bottom, "Untick all" for lists you
  reuse. Any note turns into a list and back.
- **Locks:** press the padlock on a note. Use one Phosphor Notes PIN, or one just for that note.
  The text and photos are encrypted with [age](https://age-encryption.org), and the note locks
  itself again after 5 minutes, or the time you choose. **A forgotten PIN can't be reset.**
- **Reminders:** once or repeating, with a sound, also with the window closed. If you like, also in
  Phosphor Date.
- **Sticky notes:** open any note in its own small window.
- **Search** that forgives typing mistakes, with filters.
- **Open as a document:** an `.odt` for Phosphor Doc-Docs or LibreOffice.
- **In the terminal:** `phosphor-notes --help`.

What comes when: [docs/FEATURES.md](docs/FEATURES.md) and [ROADMAP.md](ROADMAP.md). Next is 0.2: version
history, voice memos, and help from a local model you load yourself.

## Build it

Rust 1.92, GTK 4.14 and libadwaita 1.5 or newer.

```
sudo dnf install rust cargo gcc make gtk4-devel libadwaita-devel
make
make install PREFIX=~/.local
```

A copy built this way hides the RPM's and never updates; `make uninstall PREFIX=~/.local` removes it.

## How it fits the suite

Group: **Everyday utilities**.

- **Phosphor Doc-Docs**: "Open as a document" when a note grows up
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
| Photos | `~/Documents/Phosphor Notes/attachments/` |
| Board order | `~/Documents/Phosphor Notes/.phosphor-notes/` |
| Settings | `~/.config/phosphor-notes/` |

## Identity

- Name: Phosphor Notes
- Command: `phosphor-notes`
- App ID: `io.github.the_cate_tech.PhosphorNotes`
- Repo: `The-Cate-Tech/phosphor-notes`
- Icon: a black spiral notepad with light rings and a tick box, "Notes" in green ([docs/ICON.md](docs/ICON.md))

## Docs

| File | What's in it |
|---|---|
| [docs/FEATURES.md](docs/FEATURES.md) | Every feature, and which release it's in |
| [ROADMAP.md](ROADMAP.md) | Releases |
| [docs/FORMAT.md](docs/FORMAT.md) | The note file, and opening a locked one without Notes |
| [DECISIONS.md](DECISIONS.md) | Every decision, numbered, with the reason |
| [OPEN-QUESTIONS.md](OPEN-QUESTIONS.md) | What Dennis still needs to decide |
| [ARCHITECTURE.md](ARCHITECTURE.md) | Stack, parts, file format, how models and Phosphor connect |
| [PRIVACY.md](PRIVACY.md) | Exactly what touches the network, and what a PIN does and doesn't protect |
| [LICENSING.md](LICENSING.md) | Licence, every dependency and how it's used |
| [TESTING.md](TESTING.md) | The test plan |
| [docs/HANDOFF.md](docs/HANDOFF.md) | The first plan, superseded, kept as history |
| [CHANGELOG.md](CHANGELOG.md), [TRADEMARKS.md](TRADEMARKS.md) | History, name and icon rules |

## AI assistance

Written with AI assistance (Claude, by Anthropic). Dennis Godowsky decides what it does and answers for it. Details: [AI-POLICY.md](AI-POLICY.md).

## Licence

GPL-3.0-or-later. Copyright (C) 2026 Dennis Walter Godowsky. See [LICENSE](LICENSE) and [LICENSING.md](LICENSING.md).
