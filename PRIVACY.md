# Phosphor Notes: Privacy

- **Telemetry:** none. No analytics, no crash reporter, no update pings, no account.
- **Network:** none in 0.1. From 0.2, exactly one optional feature uses it:
  link previews, off by default. Turning it on explains that each preview tells
  the linked site your IP address (D23). Also from 0.2, first run offers
  (unticked) to download a starter model and the speech model, each once,
  checked by SHA-256 (D42).
- **Other services:** none. No imports from other note apps, no third-party
  back ends, no built-in sync (D39, D41).
- **Your notes:** plain files in `~/Documents/Phosphor Notes/`. Delete that
  folder and `~/.config/phosphor-notes/` and everything the app stored is gone.
- **AI:** off until you press Load model. The model runs on this PC. It never
  sees locked notes. Its output is labelled and only inserted when you approve.
- **Phosphor Date:** only when you switch it on for a reminder, its title and time go to
  Phosphor Date on this PC (D43).
- **Checking for updates:** only when you press the button; your package manager asks the
  Phosphor repository.
- **Phosphor:** the bus is off by default. With it on, Phosphor can create and
  add, never delete or read locked notes.

## Privacy that grows with you (D35)

Notes starts easy: a 4-digit PIN works, and notes re-lock after 5 minutes. It
then nudges you toward stronger settings (a 6-digit PIN, a passphrase, a
shorter re-lock time) and says why, without forcing them. Privacy and no
telemetry wherever possible is always the goal, and the code stays open source.

## What a PIN protects (D16)

Locked notes are encrypted on disk with age (scrypt), not just hidden. That
stops anyone at your unlocked desk, anyone browsing your Documents folder, and
any app or sync tool that copies the folder from reading them.

A short PIN can still be guessed by someone who copies the file and has time,
because a 4-digit PIN has only 10,000 options. For notes that must survive a
stolen laptop: use a long PIN or a passphrase, and keep full-disk encryption on.
Forget the PIN and the note is gone: there is no reset and no back door.

Still readable about a locked note: its color, whether it's pinned, its reminder's time and
its dates (D48). "Open as a document" makes an ordinary, unlocked document, and says so first.
Before a note was locked it was an ordinary file; Notes overwrites and deletes that file, with
the same limit on SSDs as Shred below.

## Shred (D18)

Shred deletes a note at once instead of waiting in Trash. For a plain note,
SSDs and snapshots may keep old copies of the blocks for a while; Notes can't
reach those. A locked note that is shredded stays unreadable, because its
leftovers are encrypted.

## Proof

CI runs `phosphor-notes --selftest` and the main flows inside `unshare -rn`
(no network at all), so the offline claim is tested, not just stated.
