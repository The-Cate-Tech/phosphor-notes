# Phosphor Notes: Decisions

Numbered, never renumbered. A changed decision gets a new entry that says which one it replaces and why. D1–D9 are suite-wide and identical in every Phosphor repo.

### D1. Licence: GPL-3.0-or-later

Copyright held by Dennis Walter Godowsky personally, not the LLC. Names and icons are trademarks (see TRADEMARKS.md); forks rename. Matches every Phosphor app.

### D2. Docs before code

This repo starts as plans only, so the goals, paths and decisions are written down before development and don't get lost.

### D3. Zero telemetry, offline by default

No crash reporters, no analytics, no network code unless a feature needs it. Network features are off by default and announced first. CI proves it with `--selftest` under `unshare -rn`.

### D4. Main target: RHEL/Rocky 10+

It must work first and best there. Fedora, Debian and Arch are tested too.

### D5. Packages

AppImage, RPM (el10, `rpmbuild -ta` on clean Rocky, the reference build), .deb (Debian stable), Arch PKGBUILD, Flatpak (Flathub-shaped, not submitted yet), source tarball with vendored deps, SHA256SUMS.

### D6. Propose, preview, apply, journal, undo

Phosphor and local models only ever propose. A person approves every change in a preview. Applied changes are journaled and undoable where the job allows. There is no auto-apply switch.

### D7. Facts from code, words from the model

A deterministic engine computes, reads and checks. A model only explains, names, summarises and drafts, and its output is always labelled as AI. The app works fully with no model loaded.

### D8. Never run the GUI as root

Privileged steps go through a small helper with narrow polkit actions, one action per job.

### D9. Phosphor Modern look

Dark theme, thin white structure lines, phosphor green for meaning. Tokens copied from Phosphor Mic. Word icon per the suite design guide (https://github.com/The-Cate-Tech/phosphor-suite/blob/main/DESIGN-GUIDE.md).

### D10. Stack

Rust + GTK4/libadwaita (GtkSourceView for editing).

### D11. A command-line front end

`phosphor-notes` has a plain-text CLI on the same engine as the window, for scripting, SSH and headless use.

---

## The new direction (Dennis, 2026-12-21)

The plan above D12 (a Markdown editor with live preview over a folder of files)
was the first sketch. Dennis's mission for Notes replaces it with an everyday
notepad and sticky-note replacement: cards on a board, colours, checklists,
PIN-locked notes, reminders, voice memos, and later a local model. The full
list is [docs/FEATURES.md](docs/FEATURES.md); the reasons are below.

### D12. New direction: a notepad and sticky-note replacement for everyone

Replaces the v0.1 scope in the old ROADMAP and HANDOFF. The target is the
casual user who today keeps notes in a text file, a sticky-note app or their
phone. Power-user ideas from the first sketch (plain files, local search, "ask
my notes") stay, but behind a simple board. No release was ever built from the
old plan, so there is nothing to withdraw: the old plan stays only in
[docs/HANDOFF.md](docs/HANDOFF.md) as history.

### D13. Notes folder: `~/Documents/Phosphor Notes/`

Answers open question 1. Dennis: every note is saved there automatically, in a
folder that holds only this app's notes. Inside Documents because that's where
people look for their own files and where backups (Rewind) already look.

### D14. One file per note, readable without the app

Each note is a Markdown file (`.md`) with a short header for its colour,
labels, pin, reminder and checklist settings. Underline uses `<u>`, which most
Markdown readers show. Archive and Trash are subfolders. Attachments and voice
memos sit in an `attachments/` subfolder next to the notes. A small hidden index
(`.phosphor-notes/`) remembers board order and caches search; deleting it loses
nothing but order, and it's rebuilt. Reason: Notes must never trap someone's
notes. If the app is gone, the notes still open in any text editor, Pt or
Phosphor Doc-Docs.

### D15. Locked notes are encrypted with age

A locked note is stored as `<id>.md.age`, encrypted with the age format's
passphrase mode (scrypt). Its attachments, voice memos and saved versions are
encrypted the same way. The file name is a random id, so it doesn't give away
the title. Reasons: hiding a note behind a PIN screen while it sits in plain
text in Documents would be fake security. age is a small, audited, open format
with independent tools (`age`, `rage`), so a locked note can still be opened
without Phosphor Notes, with the PIN. The Rust crate is MIT/Apache-2.0.

### D16. Say plainly what a PIN protects

A 4-digit PIN has 10,000 possibilities. Scrypt makes each guess slow, but
someone who copies the file can still try them all. So the app says: a PIN
keeps out people at your desk or browsing your files; for anything that must
survive a stolen laptop, use a longer PIN or a passphrase, and keep full-disk
encryption on. Settings allows 4 to 12 digits or a passphrase. The minimum is
open question 3.

### D17. Phosphor Notes PIN and per-note PINs

Dennis's design: turning a note's lock on asks for the shared Phosphor Notes
PIN (set at first start, skippable, changeable in Settings) or a PIN for that
note only. Changing the shared PIN re-encrypts every note that uses it, which
needs the old PIN once. Forgotten PINs can't be reset: there is no back door,
on purpose, and the app says so before the first lock.

### D18. Trash for 7 days, or Shred

Deleted notes go to Trash and are removed after 7 days. Shred skips Trash and
deletes at once. The first delete asks which you want as the default, and says
Shred can't be undone. Honest limit, written in the app's help: on SSDs, Btrfs
and LVM snapshots, deleting a plain file can't guarantee the old blocks are
gone. A *locked* note shredded is effectively gone for good, because without the
PIN its leftover blocks can't be read.

### D19. Rich-text editor that writes Markdown (replaces D10's GtkSourceView)

People expect bold to look bold, not `**bold**`. The editor is a GtkTextView
with formatting tags (H1, H2, bold, italic, underline, checklists, nested
items) that reads and writes the Markdown of D14. GtkSourceView isn't needed.
Stack otherwise unchanged: Rust + GTK4/libadwaita.

### D20. Version history on every save

Each save keeps a snapshot in the note's hidden history (encrypted if the note
is locked). History is trimmed by age and count (numbers set during building).
A snapshot can be restored or saved as HTML.

### D21. Reminders are Notes' own GNOME notifications

A reminder rings as a GNOME notification with the system sound, through a small
background service started by the background portal, the same way Phosphor
Date rings alarms. Reason: GNOME has no shared alarm service apps can hand a
reminder to. Also sending it to Phosphor Date or GNOME Calendar is open
question 4.

### D22. No desktop widgets; Android gets them

GNOME has no home-screen widgets an app can add. As Dennis said, they're
dropped on the desktop and kept in the plan for Android. Desktop stand-ins: a
"new note" keyboard shortcut set up from Settings (Rocky 10's GNOME lacks the
global-shortcuts portal, so it's a GNOME custom shortcut running
`phosphor-notes --new`), pop-out sticky windows, and later notes in GNOME's
Activities search.

### D23. Link previews are off by default

Making a preview card means fetching the page, which tells that site your IP
address and that you saved the link. That breaks "nothing leaves the PC", so
previews are off until you turn them on, with that explanation first. This is
Notes' only network feature.

### D24. "Open as a document" goes to Phosphor Doc-Docs

When a note outgrows Notes, one click makes a Phosphor Doc-Docs document in
Documents (outside the Phosphor Notes folder, which holds only notes) and opens
it. The note stays, with a link to the document. Until Doc-Docs ships, the
button saves the note as a document file and shows it in Phosphor Files. The
file type is open question 5.

### D25. Voice memos in 0.1, transcripts in 0.2

Recording and playback (Opus, through GStreamer) are simple and come first.
Transcripts need a speech model: a small one that runs well on the CPU
(Moonshine, or Whisper tiny/base through whisper.cpp), the same family
Phosphor U uses. Their code is MIT; each model's licence is checked and
recorded in LICENSING.md before one is chosen.
Whether it's bundled or downloaded on first use is open question 7.

### D26. "Load model" and "Eject" instead of requiring Phosphor

Dennis: Notes shouldn't need the flagship running. A small Load model button
picks any GGUF from a folder you choose; Eject at the top unloads it. While a
model is loaded, it can use Notes' tools (draft a list, suggest a title, search,
categorise), always as a proposal you approve (D6). Ejected, all model features
are off and hidden. llama.cpp (MIT) runs it, CPU by default. Locked notes are
never given to a model.

### D27. Phosphor connects through the bus, with a fence

Phosphor's chat can create notes, add or tick list items, find notes and save
chat answers into notes, each returned with a link and Undo. It can never
delete, overwrite or read locked notes. Notes asked for as a "doc" go to
Phosphor Doc-Docs. The bus is off until turned on.

### D28. Text from photos is a Roadmap feature, with Phosphor

Pulling text out of photos and screenshots needs OCR and, to be good, a vision
model. It's deliberately not at launch: Notes must first work reliably for
casual users with no model at all. Why it's worth doing later: phones made
"photograph it, search it later" normal, and PCs never caught up. With Phosphor
running, a receipt, a whiteboard or a screenshot dropped into a note becomes
searchable, copyable text, so the PC becomes as handy as the phone for this,
without sending pictures to anyone's cloud.

### D29. Drawing is a Roadmap feature, mouse first

Drawing and photo markup (pens, highlighter, grids, zoom, lasso) are a large
piece of work on their own. On the desktop they start with the mouse
(hold the button and draw), then USB and Bluetooth drawing tablets. Searching
handwriting comes after drawing. On Android, touch and stylus come natively.

### D30. Our own words and names

Notes covers what people expect from popular note apps, but in its own words
and art: no other product's names, labels, artwork or icons. Feature names in
the app are Phosphor's ("Help me make a list", "Shred", "Phosphor Notes PIN").

### D31. Release tiers

0.1 is everything a casual user needs with no model and no network. 0.2 adds
the local model and voice transcripts. 0.3 adds Phosphor. Everything else is
Roadmap. Proposed 2026-12-21; open question 1 until Dennis confirms.

## Answers from Dennis (2026-12-21, evening)

### D32. Release split confirmed

D31's split stands: 0.1 with no model and no network, 0.2 local model and
voice, 0.3 Phosphor, the rest Roadmap. Answers open question 1.

### D33. An unlocked note re-locks after 5 minutes, adjustable

Answers open question 2. People open their notes app many times a day, so
asking for the PIN every time would drive them away. Default: a note you
unlock stays readable for 5 minutes. Settings has a slider of recommended times
and a **Never re-lock** choice (stays readable until Notes quits). Re-locking
only drops the readable copy from memory: the file on disk is always encrypted,
whatever the setting.

### D34. Shortest PIN is 4 digits, with a nudge toward 6

Answers open question 3. 4 digits are allowed. Choosing 4 shows a short,
friendly pop-up recommending 6 or more and saying why in one sentence; it
doesn't block. Longer PINs and passphrases are always available.

### D35. Privacy without friction for newcomers

Dennis's principle for Notes and the suite: newcomers to privacy get little
friction, and Notes helps them raise their privacy step by step as they gain
confidence (nudges like D34, never walls). Privacy and no telemetry wherever
possible is always the goal, and the app stays open source. Every privacy
feature should work at its easiest setting first and explain the stronger one.

### D36. Sharing means handing a note on, not a cloud: Roadmap

Answers open question 6. "Share" will mean passing a note on to Phosphor
Doc-Docs or to Phosphor, not a sharing server. How exactly is undecided, so it
is on the Roadmap. "Open as a document" (D24) stays as planned.

## More answers from Dennis (2026-12-21, night)

### D37. Nested checklist items move to the Roadmap

Dragging items right and left to nest them is the hardest piece of the
editor, so it moves to the Roadmap. Everything else about checklists stays in
0.1 and is critical: start a list, turn a note into a list and back, tick,
reorder by dragging, new items top or bottom, the "Checked items" section,
Uncheck all, Delete checked.

### D38. Voice memos move to 0.2, with transcripts

Recording, playback and transcripts ship together in 0.2. Dennis is fine with
larger features coming later as long as they're on the Roadmap, so they get
built and pushed when their time comes.

### D39. No imports from, and no links to, other companies' services

Replaces open question "Google Keep import": no. Notes reads and writes its own
files and talks only to suite software (Doc-Docs, Convert, Files, Date,
Phosphor) and the few trusted pieces already in use (GNOME, the system). No
Google anything, no import from other note apps, no third-party back ends.
Notes looks familiar because good notepads work this way, not because it
copies one (D30).

### D40. "Open as a document" makes an ODT

Answers the open question on D24. The default file is OpenDocument Text
(`.odt`), an open standard Doc-Docs and LibreOffice both open. If another
format is wanted, Notes offers Phosphor Convert (a button that opens it with
the file, or the command to run it).

### D41. Sync: the folder is the sync point; no service is built in

Notes lives in `~/Documents/Phosphor Notes/` as plain files, so whatever the
person already uses to sync or back up Documents carries their notes too.
Notes builds in no sync service. Dennis floated Proton Drive for the phone and
PC (it has a good record), but a company's direction can change, so nothing is
tied to one provider. How the Android version and the PC share notes is
decided when Android starts (Roadmap).

### D42. A recommended starter model (proposed)

Load model stays for people who know GGUFs. For everyone else (to confirm with
Dennis):

- A package can't show a checkbox during `dnf install`, so the offer comes on
  Notes' first run: "Download the starter model so Help me make a list works?
  (about 1 GB, from Hugging Face)". Unticked by default, one network request,
  checked by SHA-256, the same way Phosphor U downloads its starter model.
- One models folder for the whole suite (`~/Phosphor/models/`), so a model
  downloaded once is found by Notes, Phosphor and the other apps. If Phosphor
  already put models there, Notes lists them and nothing is downloaded.
- The starter is a small model that runs well on a CPU (around 1–2B parameters,
  4-bit), with an Apache-2.0 or MIT licence. A "better" choice (around 4B) is
  offered for PCs with a GPU or a strong CPU. The intelligence slider (Roadmap)
  later picks between them.
- Same first-run screen, second checkbox: the speech model for voice memo
  transcripts (0.2).

## Answers before building (Dennis, 2026-12-27)

### D43. Reminders can also go to Phosphor Date

Answers open question 2. Every reminder rings from Notes itself (D21). A switch in
the reminder dialog also offers it to Phosphor Date, over Date's own bus
(`propose_event`): Date opens its editor filled in, and Dennis saves it there.
Only the title and time are sent. Not offered for locked notes, because Date
would show the title. Needs Date's switch Settings → Phosphor → Allow suggestions.

### D44. Version history moves to 0.2

Answers open question 3 and changes D20's timing. Undo inside an open note stays in 0.1.

### D45. No PIN for the whole app

Answers open question 4. It would only hide the window: notes that aren't
locked are plain files anyone at the PC can open. Locking single notes protects them.

## Made while building 0.1.0 (2026-12-27)

### D46. Ten note colors of its own

The suite's guide says not to invent colors in an app. A palette of note colors
can't be made from Mic's tokens, so Notes defines ten, each with a dark and a
light version. Everything else uses the tokens.

### D47. Photos in a locked note have their own key

PINs are slow to check on purpose. With ten photos that would be ten seconds, so the
encrypted note carries a random age key and its photos are encrypted to that.
Anyone with the PIN can still open them with `age` alone (docs/FORMAT.md).

### D48. What stays readable about a locked note

Its color, whether it's pinned, its reminder's time and when it was created and
changed are in the index, because the board shows them and reminders must ring
without the PIN. Title, labels, text and photos are not. A locked note's
reminder says only "Locked note".

### D49. A failed lock says so in a window

Someone who believes a note is locked must not find out later that it isn't, so
that message is never just a passing one.

### D50. Both copies are kept

When a note was changed by a sync or another program while it was open here,
Notes keeps the other one beside it as "TITLE (other copy)".

### D51. One process

The board, every open note and the reminders are one program, so two windows
can't overwrite each other. While a reminder is waiting it stays in the
background and starts with the session (`~/.config/autostart`); with none
waiting it does neither. The background portal of D21 isn't needed outside Flatpak.

### D52. Lists are plain text in 0.1

Bold and the like work in text, not in list items.

### D53. The search is its own

Files' matcher ranks file names. Notes searches whole texts, where every word
has to be found, so it has a small matcher with the same tolerance for typos.

### D54. 0.1.0 ships as an RPM in the Phosphor repository

Suite rule of 2026-12-23, repeated by Dennis on 2026-12-27: every build that
isn't for Android goes there, with its icon showing in GNOME Software. The other
formats of D5 come after.

### D55. Checking for updates

Only when asked, in Settings: it runs `dnf check-update` on the Phosphor
repository. dnf uses the network then; Notes has no network code.

### D56. Check for updates asks PackageKit first (2026-12-30)

The suite's rule since 2026-12-30; the evidence and the options that were turned down are in SOFTWARE-MANAGERS.md in The-Cate-Tech/phosphor-packages. Found with Phosphor Mic on Rocky 10.3: `dnf check-update` run by an ordinary account skips a signed repository (the key isn't in that account's dnf cache and `--assumeno` declines it) and still exits with 0, so the button said "the newest" with an update waiting. PackageKit, the service behind GNOME Software and KDE Discover, holds the key and answers correctly for any account, whichever repository the package came from. So: `pkcon -p get-updates` first; dnf only where that can't be asked, and a repository dnf skipped is reported as "couldn't check". Never `-y`, never a key accepted, nothing installed, no forced refresh (it can ask for a password). The answer is as fresh as PackageKit's cache. To install, the button opens Discover on KDE and GNOME Software elsewhere. Known gap: Fedora Workstation 44 and later, where GNOME Software no longer uses PackageKit; nothing was tested on Fedora.

### D57. Check for updates reads the words, not the exit code (2027-01-01)

The suite's rule as first written believed PackageKit's exit code. Phosphor Local AI 0.21.0 measured both programs on Rocky 10.3 and Fedora 45: `pkcon` ends with 0 when its service is gone, and with 5 both for "no updates" and for a repository it couldn't read; `dnf -q` doesn't print "Ignoring repositories"; dnf 5 marks trouble with `>>>` and names no repository. So the words are read too, `-q` is gone, and anything that isn't a clear answer is "couldn't check". The recorded answers are in the tests.
