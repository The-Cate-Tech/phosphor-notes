# Changelog

## 0.1.1 (2027-01-01)

- **Check for updates gives a real answer.** It could say "the newest" when nobody had been able to look: `dnf`, run by an ordinary account, leaves the signed Phosphor repository out and still ends as if all were well. It now asks the system's package service first (PackageKit, the one behind GNOME Software and KDE Discover) and `dnf` only where that can't be asked. It reads what they say, not only how they end, and says "couldn't check" when a software source couldn't be read. With an update waiting it opens Discover on KDE and GNOME Software elsewhere.

## 0.1.0 (2026-12-27)

First release, as an RPM for Rocky, AlmaLinux and RHEL 10 and Fedora.

- The board: cards in a grid or list, pinned notes, your own order, ten colors, labels, archive,
  Trash for 7 days or Shred.
- Checklists, headings, bold, italic, underline, undo and redo, find in a note, photos.
- PIN locks that encrypt the note and its photos, with one PIN for all or one per note.
- Reminders with a sound, once or repeating, optionally also in Phosphor Date.
- Notes in their own windows, a shortcut for a new note, search with filters, documents as .odt.
- Phosphor Modern, dark and light looks. A few commands for the terminal.
- No network code.

## 0.0.1 (2026-12-21)

- New direction (D12): an everyday notepad and sticky-note replacement, from
  Dennis's mission. New [docs/FEATURES.md](docs/FEATURES.md); decisions D12–D31;
  roadmap, architecture, privacy, licensing and test plan rewritten; open
  questions replaced. The notes folder is decided: `~/Documents/Phosphor Notes/` (D13).
- Dennis's answers: release split confirmed (D32), 5-minute re-lock with a
  slider and "Never re-lock" (D33), 4-digit minimum PIN with a nudge to 6
  (D34), privacy without friction for newcomers (D35), sharing on the Roadmap (D36).
- Nested checklist items to the Roadmap (D37), voice memos to 0.2 (D38), no
  imports or third-party services (D39), "Open as a document" makes an ODT
  with Convert for other formats (D40), sync left to the folder (D41), starter
  model proposal (D42).
- The first plan is kept in docs/HANDOFF.md as history. Nothing was built from it.

## 0.0.0 (2026-12-20)

- Planning repo created: end goal, roadmap, decisions, architecture, licensing, privacy, test plan and the original handoff. No code yet.
