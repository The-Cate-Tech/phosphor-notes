# Phosphor Notes: Features

The full feature list for the new direction (decision D12), area by area. Each
feature is tagged with when it comes:

- **0.1**: the first release. Everything a casual user needs to replace a
  notepad and sticky notes, with no model and no network.
- **0.2**: local model and voice features, added only once 0.1 runs well for
  casual users.
- **0.3**: working with Phosphor (the suite's local assistant).
- **Roadmap**: wanted, not scheduled. Each one gets its own decision before work starts.

The split was confirmed by Dennis on 2026-12-21 (D32). Items still marked
*(proposed)* are placement suggestions within it.

## What it is

A notepad and sticky-note replacement for Rocky Linux / RHEL 10+, opening in
the Phosphor Modern look (dark theme, Inter, phosphor green). Zero telemetry, no
account, no cloud. Every note is a file in `~/Documents/Phosphor Notes/`, so
your notes outlive the app (D13, D14).

A matching Android version comes later (Roadmap). Features below are written
so they can carry over to it.

## Locking notes with a PIN (0.1)

| | |
|---|---|
| Lock icon | Every note has a padlock at the top. Closed padlock: the note is locked. Open, turned padlock: it isn't. One click flips it. |
| Choosing the PIN | Turning the lock on asks which PIN to use: the **Phosphor Notes PIN** (one PIN shared by every note that uses it) or a **PIN just for this note**. |
| The Phosphor Notes PIN | Offered at first start (skippable) and changeable in Settings. Changing it re-locks every note that uses it, so the old PIN is needed once. |
| What locking does | The note's text, checklist, attachments, voice memos and version history are encrypted on disk (D15). The card on the board shows only its colour and "Locked note". |
| Forgotten PIN | The note can't be recovered, by anyone. The app says this before you lock anything. |
| Re-locking | An unlocked note stays readable for 5 minutes, then locks again. Settings has a slider of recommended times and "Never re-lock" (until Notes quits). The file on disk stays encrypted either way (D33). |
| PIN length | 4 digits minimum. Choosing 4 shows a short pop-up recommending 6 or more; longer PINs and passphrases are always allowed (D34). |
| Honesty | A short PIN keeps out people at your desk and anyone glancing through your Documents folder. It won't stop someone who copies the file and has time to guess (D16). |

Locked notes are left out of search results, previews, the model and Phosphor
until you unlock them.

## Board, layout and look

| Feature | When |
|---|---|
| Notes as cards on a board; switch between a one-column list and a multi-column grid | 0.1 |
| Note colours: a traditional palette (red, orange, yellow, green, teal, blue, purple, pink, brown, grey) plus the default Phosphor Modern card | 0.1 |
| Themes: Phosphor Modern (default), Light, Dark, or follow GNOME's setting | 0.1 |
| Pop a note out into its own small window, like a sticky note on the desktop | 0.1 |
| Illustrated note backgrounds (groceries, food, recipes, music, travel, places, notes, celebration), original line art in the suite style | 0.2 *(proposed)* |
| Home-screen widgets: single note, note feed, quick-capture bar | Android only. GNOME has no desktop widgets, so they're dropped on the desktop (D22) |
| Desktop stand-ins for widgets: a "new note" keyboard shortcut, and notes searchable from GNOME's Activities search | 0.1 shortcut, 0.2 Activities search *(proposed)* |

## Checklists

| Feature | When |
|---|---|
| Start a checklist, or turn any text note into checkboxes and back | 0.1 |
| Nested items: drag an item right to put it under the one above, left to take it back out | Roadmap (D37) |
| Reorder items by dragging the grip handle | 0.1 |
| Setting: new items go at the top or the bottom | 0.1 |
| Setting: ticked items drop into a collapsible "Checked items" section, or stay where they are | 0.1 |
| "Uncheck all" to reuse a list; "Delete checked items" to clear it | 0.1 |

## Organising

| Feature | When |
|---|---|
| Pin notes to a "Pinned" section at the top, in your own order | 0.1 |
| Sort by your own order (remembered), date created or date changed | 0.1 |
| Labels: up to 50, several per note | 0.1 |
| Archive: off the board, still searchable | 0.1 |
| Trash: deleted notes wait 7 days, then go. **Shred** deletes at once, for good (D18) | 0.1 |
| Make a copy of any note, to use as a template | 0.1 |

The first time you delete a note, Notes asks whether you want the 7-day Trash
or Shred by default, and says plainly that Shred can't be undone.

## Writing and editing

| Feature | When |
|---|---|
| Formatting: Heading 1, Heading 2, bold, italic, underline, clear formatting | 0.1 |
| Undo and redo | 0.1 |
| Find in note | 0.1 |
| Version history: earlier saves of a note, restore one, or save one as HTML | 0.1 |
| Link previews: a card for a pasted web link. **Off by default**, because fetching one tells that site your IP address (D23) | 0.2 |
| "Open as a document": save a note that has grown as an `.odt` and open it in Phosphor Doc-Docs; other formats through Phosphor Convert (D24, D40) | 0.1 |

## Voice, photos and drawing

| Feature | When |
|---|---|
| Attach photos (receipts, labels, reminders) | 0.1 |
| Voice memos: record and play back inside a note | 0.2 (D38) |
| Voice memo transcripts: a small speech model on the CPU writes an editable transcript next to the recording (D25) | 0.2 |
| "Intelligence slider": choose a lighter or heavier speech and text model, depending on your PC | Roadmap |
| Pull text out of a photo or screenshot, with Phosphor running (D28) | Roadmap |
| Drawing: pen, marker, highlighter, colours and sizes, square/dot/ruled grids, zoom, lasso to move, resize and rotate, drawing on photos. Mouse first, then USB/Bluetooth drawing tablets (D29) | Roadmap |
| Search handwriting in drawings | Roadmap, after drawing |

## Search and reminders

| Feature | When |
|---|---|
| Search everything, typo-tolerant (the suite's shared matcher, also used by Files) | 0.1 |
| One-click filters: reminders, lists, images, links, labels, colours (voice memos from 0.2) | 0.1 |
| Filters for drawings | With drawing |
| Automatic categories (food, places, travel, music...) | 0.2, with a model loaded |
| Smarter search with a model loaded: ask in plain words, get the notes that answer it | 0.2 |
| Reminders on a note: date and time, once or repeating. They arrive as GNOME notifications with the system sound (D21) | 0.1 |
| Also add a reminder to Phosphor Date or GNOME Calendar | 0.2 *(open question 4)* |

## Keyboard (when not typing in a note)

| Key | Does |
|---|---|
| `c` | New note |
| `l` | New list |
| `/` | Search |
| `f` | Pin or unpin |
| `e` | Archive |
| `j` / `k` | Next / previous note |
| `Ctrl+Shift+8` | Turn checkboxes on or off |

Standard keys (Ctrl+Z, Ctrl+F, Ctrl+B...) work as usual while typing.

## Local model: "Load model" (0.2)

A small **Load model** button opens a list of the GGUF models in a folder you
choose (by default the suite's shared `~/Phosphor/models/`). First run offers,
unticked, to download one small recommended model that runs on a CPU (D42). An **Eject** button at the top unloads it. Without Phosphor running and
without any download (D26):

- **Help me make a list**: describe it ("weekend packing list"), review the
  draft, change it, ask again, then insert it.
- **Title suggestions** for untitled notes.
- **Smarter search** and **automatic categories** (above).

Whatever the model drafts is shown first and inserted only when you say so
(suite rule D6). With no model loaded, these buttons are hidden and nothing
runs. The model never sees locked notes.

## With Phosphor (0.3)

- From Phosphor's chat: start a list, add items to one, tick items off, or find
  a note by name. Every change comes back with a link to the note and an Undo.
- Save a chat answer (a recipe, a plan, a trip checklist) straight into a note.
  If you ask for a document instead, it goes to Phosphor Doc-Docs.
- Phosphor can create and add, never delete or overwrite (D27).
- **Phosphor Listen** (Roadmap): talk to make several notes at once, add to a
  list, tick items off, or say a goal ("I want to make pesto pasta") and get the
  ingredient list.

## Not planned

- Importing from other note apps or connecting to other companies' services (D39).
- A built-in sync service. The notes folder is plain files, so whatever already
  syncs or backs up Documents carries them (D41).

- Sharing or collaborating on notes through a server. There's no account and no
  cloud. "Share" will mean handing a note on to Phosphor Doc-Docs or Phosphor;
  how is on the Roadmap (D36).
